import type { Schemas } from '@solaris/api-types';
import { errorFromResponse, networkError } from './errors.ts';
import { getAccessToken, markSuspended, refreshSession, untilSessionAnswered } from './session.ts';

export interface RequestOptions {
  method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  /** Sent as JSON. */
  body?: unknown;
  /** Sent as it is (an image upload), instead of `body`; its `type` is the `Content-Type`. */
  file?: Blob;
  /** `blob` resolves to the answer's bytes (an image) instead of parsed JSON. */
  answer?: 'json' | 'blob';
  headers?: HeadersInit;
  signal?: AbortSignal;
  /** The request outlives the page (sent while the tab is being hidden or closed). */
  keepalive?: boolean;
}

/**
 * Calls the Solaris API. Every screen uses this, never `fetch` directly.
 *
 * - `path` is relative and starts with `/api/` (same origin through Caddy, no CORS).
 * - Sends the access token while signed in. While the startup refresh is answering, waits for it
 *   first. On `401` it refreshes the session once and retries once; routes under `/api/auth/`
 *   neither wait nor are retried.
 * - Resolves to the parsed JSON (`undefined` for `204` and other answers without a body), or a `Blob` with `answer: 'blob'`;
 *   rejects with an `ApiError`.
 *
 * Use the generated types for `T`, e.g. `api<Schemas['FilmDetail']>('/api/films/1')`.
 */
export async function api<T = unknown>(path: string, options: RequestOptions = {}): Promise<T> {
  if (!path.startsWith('/api/')) {
    throw new Error(`api() takes a relative path that starts with /api/, got "${path}".`);
  }
  const auth = path.startsWith('/api/auth/');
  // Auth routes decide the session themselves; the rest go with the session the refresh brings.
  if (!auth) await untilSessionAnswered();
  let response = await send(path, options);
  if (response.status === 401 && !auth) {
    const refreshFailure = await refreshSession();
    if (refreshFailure === null) {
      response = await send(path, options);
    } else if (refreshFailure.code === 'account_suspended') {
      throw refreshFailure;
    }
  }
  if (!response.ok) {
    const error = await errorFromResponse(response);
    // Suspended while using the app, or at login: the suspended screen replaces the app.
    if (error.code === 'account_suspended') markSuspended(suspensionProofOf(path, options.body));
    throw error;
  }
  if (response.status === 204) return undefined as T;
  if (options.answer === 'blob') return (await response.blob()) as T;
  // `202 Accepted` (register, resend, forgot) has no body.
  const text = await response.text();
  return (text ? JSON.parse(text) : undefined) as T;
}

async function send(path: string, options: RequestOptions): Promise<Response> {
  const headers = new Headers(options.headers);
  if (options.file !== undefined) {
    headers.set('Content-Type', options.file.type || 'application/octet-stream');
  } else if (options.body !== undefined) {
    headers.set('Content-Type', 'application/json');
  }
  const token = getAccessToken();
  if (token) headers.set('Authorization', `Bearer ${token}`);
  try {
    return await fetch(path, {
      method: options.method ?? 'GET',
      headers,
      body: options.file ?? (options.body === undefined ? undefined : JSON.stringify(options.body)),
      credentials: 'same-origin',
      signal: options.signal,
      keepalive: options.keepalive,
    });
  } catch (error) {
    // A cancelled request stays a cancellation, so callers can ignore it.
    if (error instanceof DOMException && error.name === 'AbortError') throw error;
    throw networkError();
  }
}

/**
 * What a request refused with `account_suspended` proved the account with, for the suspension
 * notice (BG-ID-04): a login's e-mail and password, a Google sign-in's ID token; `null` for the
 * rest (the refresh cookie proves it).
 */
function suspensionProofOf(path: string, body: unknown): Schemas['SuspensionProofRequest'] | null {
  if (typeof body !== 'object' || body === null) return null;
  const sent = body as Record<string, unknown>;
  if (path === '/api/auth/login' && typeof sent.email === 'string') {
    return { email: sent.email, password: typeof sent.password === 'string' ? sent.password : '' };
  }
  if (path === '/api/auth/google' && typeof sent.id_token === 'string') {
    return { google_id_token: sent.id_token };
  }
  return null;
}
