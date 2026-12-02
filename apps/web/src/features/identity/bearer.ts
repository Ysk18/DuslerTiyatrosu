import { api, type RequestOptions } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { refreshSession } from '../../api/session.ts';

/**
 * Calls a Bearer route under `/api/auth/` (password change, log out of all devices, delete
 * account). `api()` never refreshes those, because there `401` can also mean "wrong current
 * password". So: on `401`, refresh once and send again; a second `401` is the route's own answer.
 * A refresh that fails ends the session (Log in takes over) and its error is thrown.
 */
export async function callWithFreshToken<T = unknown>(
  path: string,
  options: RequestOptions,
): Promise<T> {
  try {
    return await api<T>(path, options);
  } catch (error) {
    if (!(error instanceof ApiError) || error.status !== 401) throw error;
    const failure = await refreshSession();
    if (failure) throw failure;
    return api<T>(path, options);
  }
}
