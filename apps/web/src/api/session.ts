import type { Schemas } from '@solaris/api-types';
import { useSyncExternalStore } from 'react';
import { ApiError, errorFromResponse, networkError } from './errors.ts';

type Me = Schemas['Me'];

/**
 * Who is using the app. `unknown` until the first refresh on startup has answered.
 * - `anonymous`: nobody is logged in. `ended` says why a session just ended without the user
 *   asking here: `other-tab` (logged out in another tab), `elsewhere` (revoked: logout on another
 *   device, password change, expiry). Log in shows it (W-AUTH-02 session states).
 * - `authenticated`: `user` is the account (`Me`: username, role, country), from the login or
 *   refresh answer. Unit tests may sign in with a token only.
 * - `suspended`: the account is suspended; the app shows the suspended screen and stops
 *   refreshing.
 */
export type Session =
  | { status: 'unknown' }
  | { status: 'anonymous'; ended?: 'other-tab' | 'elsewhere' }
  | { status: 'authenticated'; user?: Me }
  | { status: 'suspended' };

// The access token lives only in this variable (ADR 0013): never in localStorage,
// sessionStorage, a cookie or a URL. The refresh token is an HttpOnly cookie the browser handles.
let accessToken: string | null = null;
/** When the access token expires (`Date.now()` time), from the answer's `expires_in`. */
let expiresAt = 0;
let session: Session = { status: 'unknown' };
/**
 * Counts session changes (login, logout, suspension; not a changed `Me`). A refresh whose answer
 * arrives after the session changed drops it, so it cannot undo a login or a logout.
 */
let generation = 0;
const listeners = new Set<() => void>();

function update(next: Session, token: string | null, expiresInSeconds = 0) {
  accessToken = token;
  expiresAt = token ? Date.now() + expiresInSeconds * 1000 : 0;
  session = next;
  generation += 1;
  notify();
}

function notify() {
  for (const listener of listeners) listener();
}

export const getAccessToken = () => accessToken;
export const getSession = () => session;

/**
 * Starts a session with the access token from a login or a refresh, and the account.
 * `expiresInSeconds` is the answer's `expires_in` (15 minutes when not given).
 */
export function signIn(token: string, user?: Me, expiresInSeconds = 900) {
  update(
    user ? { status: 'authenticated', user } : { status: 'authenticated' },
    token,
    expiresInSeconds,
  );
  listenToOtherTabs();
}

/** Starts a session from a `TokenResponse` (login, refresh, hand-off redeem). */
export function startSessionWith(answer: TokenResponse) {
  signIn(answer.access_token, answer.user, answer.expires_in);
}

/**
 * True when the access token expires within a minute: refresh before a call that must not be
 * sent twice (password change).
 */
export function accessTokenExpiresSoon(): boolean {
  return accessToken !== null && expiresAt - Date.now() < 60_000;
}

/** Replaces the account after a change (`PATCH /api/users/me/...` answers `Me`). */
export function setUser(user: Me) {
  if (session.status !== 'authenticated') return;
  session = { status: 'authenticated', user };
  notify();
}

/** Forgets the access token in this tab only (see `logOut` and `endSession`). */
export function signOutLocally() {
  update({ status: 'anonymous' }, null);
}

/** Shows the suspended screen: the server said the account is suspended (FR-04.7). */
export function markSuspended() {
  update({ status: 'suspended' }, null);
}

/**
 * Ends the session in this tab and in every other open tab, after the server already ended it
 * (log out of all devices, account deletion).
 */
export function endSession() {
  signOutLocally();
  listenToOtherTabs()?.postMessage({ type: 'logged-out' } satisfies TabMessage);
}

/**
 * Logs out: the server revokes this browser's session (the refresh cookie) and clears the cookie,
 * then the session ends here and in the other tabs. A server that cannot be reached still logs
 * the user out of this browser.
 */
export async function logOut(): Promise<void> {
  try {
    await fetch('/api/auth/logout', { method: 'POST', credentials: 'same-origin' });
  } catch {
    // Offline: the cookie stays until it expires, but this browser forgets the session.
  }
  endSession();
}

/** Calls `listener` after every session change; returns the function that stops it. */
export function onSessionChange(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** The current session in a component; it re-renders when the session changes. */
export function useSession(): Session {
  return useSyncExternalStore(onSessionChange, getSession);
}

/** The logged-in account, or `null` for guests and while the session is unknown. */
export function useCurrentUser(): Me | null {
  const current = useSession();
  return current.status === 'authenticated' ? (current.user ?? null) : null;
}

/** What tabs tell each other on the `solaris-session` channel. Never a token. */
type TabMessage = { type: 'logged-out' };

let tabs: BroadcastChannel | null | undefined;

/**
 * Opens the channel between this app's tabs once. A logout in another tab ends the session here
 * too (W-AUTH-02.logged-out-in-another-tab); the refresh cookie is already gone.
 */
function listenToOtherTabs(): BroadcastChannel | null {
  if (tabs !== undefined) return tabs;
  if (typeof BroadcastChannel === 'undefined') return (tabs = null);
  tabs = new BroadcastChannel('solaris-session');
  // Node (unit tests) keeps the process alive while a channel listens; browsers have no unref.
  (tabs as { unref?: () => void }).unref?.();
  tabs.onmessage = (event: MessageEvent) => {
    const message = event.data as Partial<TabMessage> | null;
    if (message?.type === 'logged-out' && session.status !== 'anonymous') {
      update({ status: 'anonymous', ended: 'other-tab' }, null);
    }
  };
  return tabs;
}

/** The answer of `POST /api/auth/refresh` (the web gets no `refresh_token`: it is the cookie). */
type TokenResponse = Schemas['TokenResponse'];

let refreshInFlight: Promise<ApiError | null> | null = null;

/**
 * Gets a new access token with the refresh cookie. Resolves to `null` when it worked, or to the
 * reason it did not.
 *
 * Refresh tokens rotate strictly: two refreshes with the same cookie end the session (identity
 * auth spec, section 20). So callers in this tab share one refresh, and tabs take turns through
 * the `solaris-refresh` Web Lock; a tab that waited then refreshes with the cookie the other tab
 * received.
 */
export function refreshSession(): Promise<ApiError | null> {
  refreshInFlight ??= withRefreshLock(refreshOnce).finally(() => {
    refreshInFlight = null;
  });
  return refreshInFlight;
}

function withRefreshLock<T>(refresh: () => Promise<T>): Promise<T> {
  const locks = typeof navigator === 'undefined' ? undefined : navigator.locks;
  return locks ? locks.request('solaris-refresh', refresh) : refresh();
}

async function refreshOnce(): Promise<ApiError | null> {
  const startedAt = generation;
  let response: Response;
  try {
    response = await fetch('/api/auth/refresh', { method: 'POST', credentials: 'same-origin' });
  } catch {
    return keepSessionAfter(networkError());
  }
  // The session changed meanwhile (a login, a logout): this answer is about the old one.
  if (generation !== startedAt) return null;
  if (response.ok) {
    const answer = (await response.json()) as TokenResponse;
    if (generation === startedAt) startSessionWith(answer);
    return null;
  }
  const error = await errorFromResponse(response);
  if (generation !== startedAt) return error;
  if (error.code === 'account_suspended') {
    markSuspended();
  } else if (error.status === 429) {
    return keepSessionAfter(error);
  } else if (session.status === 'authenticated') {
    // 401 while logged in: the session was revoked or expired.
    update({ status: 'anonymous', ended: 'elsewhere' }, null);
  } else if (session.status !== 'anonymous') {
    // 401: no valid refresh cookie. An anonymous session keeps the reason it ended.
    signOutLocally();
  }
  return error;
}

/** A temporary failure (offline, rate limited) keeps a known session as it is. */
function keepSessionAfter(error: ApiError): ApiError {
  if (session.status === 'unknown') signOutLocally();
  return error;
}

/**
 * Called once when the app starts: a valid refresh cookie signs the user back in. The session is
 * `unknown` until the refresh answers, so protected pages wait instead of sending to Log in.
 */
export async function startSession(): Promise<void> {
  update({ status: 'unknown' }, null);
  listenToOtherTabs();
  await refreshSession();
}
