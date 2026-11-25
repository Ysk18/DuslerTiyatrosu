import { errorFromResponse, networkError } from './errors.ts';
import { getAccessToken, refreshSession } from './session.ts';

export interface RequestOptions {
  method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  /** Sent as JSON. */
  body?: unknown;
  headers?: HeadersInit;
  signal?: AbortSignal;
}

/**
 * Calls the Solaris API. Every screen uses this, never `fetch` directly.
 *
 * - `path` is relative and starts with `/api/` (same origin through Caddy, no CORS).
 * - Sends the access token while signed in. On `401` it refreshes the session once and retries
 *   once; routes under `/api/auth/` are never retried.
 * - Resolves to the parsed JSON (`undefined` for `204`); rejects with an `ApiError`.
 *
 * Use the generated types for `T`, e.g. `api<Schemas['FilmDetail']>('/api/films/1')`.
 */
export async function api<T = unknown>(path: string, options: RequestOptions = {}): Promise<T> {
  if (!path.startsWith('/api/')) {
    throw new Error(`api() takes a relative path that starts with /api/, got "${path}".`);
  }
  let response = await send(path, options);
  if (response.status === 401 && !path.startsWith('/api/auth/')) {
    const refreshFailure = await refreshSession();
    if (refreshFailure === null) {
      response = await send(path, options);
    } else if (refreshFailure.code === 'account_suspended') {
      throw refreshFailure;
    }
  }
  if (!response.ok) throw await errorFromResponse(response);
  if (response.status === 204) return undefined as T;
  return (await response.json()) as T;
}

async function send(path: string, options: RequestOptions): Promise<Response> {
  const headers = new Headers(options.headers);
  if (options.body !== undefined) headers.set('Content-Type', 'application/json');
  const token = getAccessToken();
  if (token) headers.set('Authorization', `Bearer ${token}`);
  try {
    return await fetch(path, {
      method: options.method ?? 'GET',
      headers,
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
      credentials: 'same-origin',
      signal: options.signal,
    });
  } catch (error) {
    // A cancelled request stays a cancellation, so callers can ignore it.
    if (error instanceof DOMException && error.name === 'AbortError') throw error;
    throw networkError();
  }
}
