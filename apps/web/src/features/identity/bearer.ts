import { api, type RequestOptions } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { accessTokenExpiresSoon, refreshSession } from '../../api/session.ts';

/**
 * Calls a Bearer route under `/api/auth/` (`/me`, password change, log out of all devices, delete
 * account). `api()` never refreshes those, because there `401` can also mean "wrong current
 * password". So a token that expires within a minute is refreshed first; then, unless `retry` is
 * false, a `401` refreshes once and sends again (a second `401` is the route's own answer).
 *
 * Pass `retry: false` where a `401` is the answer to what the user typed and every attempt counts
 * against a limit (password change): sending it again would use two attempts.
 * A refresh that fails ends the session (Log in takes over) and its error is thrown.
 */
export async function callWithFreshToken<T = unknown>(
  path: string,
  options: RequestOptions = {},
  { retry = true }: { retry?: boolean } = {},
): Promise<T> {
  if (accessTokenExpiresSoon()) {
    const failure = await refreshSession();
    if (failure) throw failure;
  }
  try {
    return await api<T>(path, options);
  } catch (error) {
    if (!retry || !(error instanceof ApiError) || error.status !== 401) throw error;
    const failure = await refreshSession();
    if (failure) throw failure;
    return api<T>(path, options);
  }
}
