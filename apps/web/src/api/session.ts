import type { Schemas } from '@solaris/api-types';
import { useSyncExternalStore } from 'react';
import { ApiError, errorFromResponse, networkError } from './errors.ts';

type Me = Schemas['Me'];

/**
 * Who is using the app. `unknown` until the first refresh on startup has answered; while that
 * refresh waits to try again after a rate limit, a server error or no connection, `retrying`
 * says why and when (UI-159: only a definite answer signs the user out).
 * - `anonymous`: nobody is logged in. `ended` says why a session just ended without the user
 *   asking here: `other-tab` (logged out in another tab), `elsewhere` (revoked: logout on another
 *   device, password change, expiry). Log in shows it (W-AUTH-02 session states).
 * - `authenticated`: `user` is the account (`Me`: username, role, country), from the login or
 *   refresh answer. Unit tests may sign in with a token only.
 * - `suspended`: the account is suspended; the app shows the suspended screen and stops
 *   refreshing.
 */
export type Session =
  | { status: 'unknown'; retrying?: StartupRetry }
  | { status: 'anonymous'; ended?: 'other-tab' | 'elsewhere' }
  | { status: 'authenticated'; user?: Me }
  | { status: 'suspended' };

/** Why the startup refresh waits, and until when (`Date.now()` time). */
export interface StartupRetry {
  reason: 'rate-limited' | 'offline';
  at: number;
}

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
/**
 * What proves who a suspended user is, for the suspension notice (BG-ID-04): the e-mail and
 * password a login was refused with, or the Google ID token; `null` means the refresh cookie.
 * Kept in memory only while the suspended screen shows, cleared by any other session state.
 */
let suspensionProof: Schemas['SuspensionProofRequest'] | null = null;

function update(next: Session, token: string | null, expiresInSeconds = 0) {
  if (next.status !== 'suspended') suspensionProof = null;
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
  // A login (or hand-off) replaced the refresh cookie: a logout still pending for the old one
  // has nothing left to end in this browser.
  setLogoutPending(false);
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

/**
 * Shows the suspended screen: the server said the account is suspended. `proof` is what the
 * refused request proved the account with (a login's e-mail and password, a Google ID token);
 * without it the notice is asked with the refresh cookie.
 */
export function markSuspended(proof: Schemas['SuspensionProofRequest'] | null = null) {
  suspensionProof = proof;
  update({ status: 'suspended' }, null);
}

/** The proof for `POST /api/auth/suspension` (BG-ID-04), `null` for the refresh cookie. */
export const getSuspensionProof = () => suspensionProof;

/** Requests under way with which this tab ends its own session (`endingSessionHere`). */
let endingHere = 0;

/**
 * Runs a request that ends this tab's own session (log out, log out of all devices, deletion).
 * The server closes the live connection before it answers, and that close must not end the session
 * as if it came from elsewhere: the caller ends it when the request succeeded.
 */
export async function endingSessionHere<T>(request: () => Promise<T>): Promise<T> {
  endingHere += 1;
  try {
    return await request();
  } finally {
    endingHere -= 1;
  }
}

/**
 * The live connection was closed because the session ended (`4001`): Log in says so. Nothing while
 * this tab ends the session itself. When another tab logged out, its message follows and corrects
 * the reason.
 */
export function sessionRevoked() {
  if (endingHere > 0 || session.status !== 'authenticated') return;
  update({ status: 'anonymous', ended: 'elsewhere' }, null);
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
 * then the session ends here and in the other tabs.
 *
 * Only the server can clear the `HttpOnly` cookie (SR-62). A logout it did not complete (no
 * connection, a rate limit, a server or proxy error) still ends the session in this browser, and
 * leaves the logout pending: the next refresh, at the latest on the next page load, sends the
 * logout again instead of refreshing, so the cookie cannot sign the same user back in. The flag
 * is set before the call, so closing the tab meanwhile leaves it pending too.
 */
export async function logOut(): Promise<void> {
  setLogoutPending(true);
  if (await endingSessionHere(sendLogout)) setLogoutPending(false);
  endSession();
}

/**
 * `localStorage` key of a logout the server has not completed. Holds no token or account, only
 * that the refresh cookie of this browser must be ended before it is used again.
 */
const LOGOUT_PENDING_KEY = 'solaris.logout-pending';

function logoutPending(): boolean {
  try {
    return localStorage.getItem(LOGOUT_PENDING_KEY) !== null;
  } catch {
    return false;
  }
}

function setLogoutPending(pending: boolean) {
  try {
    if (pending) localStorage.setItem(LOGOUT_PENDING_KEY, '1');
    else localStorage.removeItem(LOGOUT_PENDING_KEY);
  } catch {
    // Storage blocked (private mode settings): only the call itself can end the session.
  }
}

/**
 * `POST /api/auth/logout` with the refresh cookie. True when the server ended the session (`2xx`)
 * or there was none (`401`); any other answer, or none, leaves the cookie valid.
 */
async function sendLogout(): Promise<boolean> {
  try {
    const response = await fetch('/api/auth/logout', {
      method: 'POST',
      credentials: 'same-origin',
    });
    return response.ok || response.status === 401;
  } catch {
    return false;
  }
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
    if (message?.type !== 'logged-out') return;
    if (session.status !== 'anonymous') {
      update({ status: 'anonymous', ended: 'other-tab' }, null);
    } else if (session.ended === 'elsewhere') {
      // The live connection was closed first (`sessionRevoked`): this is the real reason.
      session = { status: 'anonymous', ended: 'other-tab' };
      notify();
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

/**
 * Resolves when a request can be sent with what the session will be: at once, unless the session
 * is still unknown and its refresh is answering (the startup refresh after a reload). A request
 * sent before that answer would go without the token and get the guest's answer (a cinema the
 * user blocked, their own cinema seen as a visitor), which the page would keep. A startup refresh
 * that only waits to try again (a rate limit, no connection: UI-159) holds nothing back.
 */
export async function untilSessionAnswered(): Promise<void> {
  if (session.status === 'unknown' && refreshInFlight) await refreshInFlight;
}

function withRefreshLock<T>(refresh: () => Promise<T>): Promise<T> {
  const locks = typeof navigator === 'undefined' ? undefined : navigator.locks;
  return locks ? locks.request('solaris-refresh', refresh) : refresh();
}

async function refreshOnce(): Promise<ApiError | null> {
  const startedAt = generation;
  if (logoutPending()) return finishPendingLogout(startedAt);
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
  } else if (isTemporary(error)) {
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

/**
 * A logout is pending (SR-62): send it instead of the refresh, which would sign the logged-out
 * user back in. Whether it completes or fails again, nobody is signed in: the refresh answers
 * `401` as if there were no cookie. A failed logout stays pending for the next refresh.
 */
async function finishPendingLogout(startedAt: number): Promise<ApiError> {
  if (await sendLogout()) setLogoutPending(false);
  if (
    generation === startedAt &&
    (session.status === 'unknown' || session.status === 'authenticated')
  ) {
    signOutLocally();
  }
  return new ApiError(401, 'unauthorized', 'Logged out.');
}

/**
 * A temporary failure (offline, rate limited, a server error) says nothing about the refresh
 * cookie: a known session stays as it is, and an unknown one stays unknown (`startSession` tries
 * again). Only a definite answer (`401`, `404` without an auth route) ends a session (UI-159).
 */
function keepSessionAfter(error: ApiError): ApiError {
  return error;
}

function isTemporary(error: ApiError): boolean {
  return error.status === 0 || error.status === 429 || error.status >= 500;
}

/**
 * Called once when the app starts: a valid refresh cookie signs the user back in. The session is
 * `unknown` until the refresh answers, so protected pages wait instead of sending to Log in. A
 * temporary failure keeps it unknown with `retrying`, and the refresh is tried again: after
 * `Retry-After` for a `429`, otherwise after 2, 4, 8 … up to 30 seconds, or at once when the
 * browser is back online.
 */
export async function startSession(): Promise<void> {
  stopStartupRetry();
  startupAttempts = 0;
  update({ status: 'unknown' }, null);
  listenToOtherTabs();
  await tryStartup();
}

let startupAttempts = 0;
let stopStartupRetry: () => void = () => {};

async function tryStartup(): Promise<void> {
  const error = await refreshSession();
  if (!error || session.status !== 'unknown' || !isTemporary(error)) return;
  startupAttempts += 1;
  const backoff = Math.min(30, 2 ** startupAttempts);
  const seconds = error.status === 429 ? (error.retryAfterSeconds ?? backoff) : backoff;
  const scheduledAt = generation;
  session = {
    status: 'unknown',
    retrying: {
      reason: error.status === 429 ? 'rate-limited' : 'offline',
      at: Date.now() + seconds * 1000,
    },
  };
  notify();

  const retry = () => {
    stopStartupRetry();
    // A login, a logout or another start meanwhile decided the session.
    if (generation === scheduledAt && session.status === 'unknown') void tryStartup();
  };
  const timer = setTimeout(retry, seconds * 1000);
  const online = typeof window === 'undefined' ? null : window;
  online?.addEventListener('online', retry);
  stopStartupRetry = () => {
    clearTimeout(timer);
    online?.removeEventListener('online', retry);
    stopStartupRetry = () => {};
  };
}
