import type { Schemas } from '@solaris/api-types';
import { useSyncExternalStore } from 'react';
import { ApiError, errorFromResponse, networkError } from './errors.ts';

/**
 * Who is using the app. `unknown` until the first refresh on startup has answered.
 * `suspended`: the account is suspended; the app shows the suspended screen and stops
 * refreshing.
 */
export type Session =
  | { status: 'unknown' }
  | { status: 'anonymous' }
  | { status: 'authenticated' }
  | { status: 'suspended' };

// The access token lives only in this variable (ADR 0013): never in localStorage,
// sessionStorage or a cookie. The refresh token is an HttpOnly cookie the browser handles.
let accessToken: string | null = null;
let session: Session = { status: 'unknown' };
const listeners = new Set<() => void>();

function update(next: Session, token: string | null) {
  accessToken = token;
  session = next;
  for (const listener of listeners) listener();
}

export const getAccessToken = () => accessToken;
export const getSession = () => session;

/** Starts a session with the access token from a login or a refresh. */
export function signIn(token: string) {
  update({ status: 'authenticated' }, token);
}

/** Forgets the access token in this tab (the server-side logout is `POST /api/auth/logout`). */
export function signOutLocally() {
  update({ status: 'anonymous' }, null);
}

/** Shows the suspended screen: the server said the account is suspended (FR-04.7). */
export function markSuspended() {
  update({ status: 'suspended' }, null);
}

/** Calls `listener` after every session change; returns the function that stops it. */
export function onSessionChange(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

const subscribe = onSessionChange;

/** The current session in a component; it re-renders when the session changes. */
export function useSession(): Session {
  return useSyncExternalStore(subscribe, getSession);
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
  let response: Response;
  try {
    response = await fetch('/api/auth/refresh', { method: 'POST', credentials: 'same-origin' });
  } catch {
    return keepSessionAfter(networkError());
  }
  if (response.ok) {
    const answer = (await response.json()) as TokenResponse;
    signIn(answer.access_token);
    return null;
  }
  const error = await errorFromResponse(response);
  if (error.code === 'account_suspended') {
    markSuspended();
  } else if (error.status === 429) {
    return keepSessionAfter(error);
  } else {
    // 401: no valid refresh cookie.
    signOutLocally();
  }
  return error;
}

/** A temporary failure (offline, rate limited) keeps a known session as it is. */
function keepSessionAfter(error: ApiError): ApiError {
  if (session.status === 'unknown') signOutLocally();
  return error;
}

/** Called once when the app starts: a valid refresh cookie signs the user back in. */
export async function startSession(): Promise<void> {
  await refreshSession();
}
