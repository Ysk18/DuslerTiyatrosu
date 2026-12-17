import { ApiError } from '../api/errors.ts';

/** A page's data while it loads, after it failed, or when the server hides it (`403`/`404`). */
export type Load<T> =
  { kind: 'loading' } | { kind: 'ready'; data: T } | { kind: 'failed' } | { kind: 'not-found' };

/**
 * `not-found` for `403` (no longer allowed: an Admin demoted meanwhile) and `404`, `failed` for
 * anything else. A staff page shows `NotFound` for `not-found`, so a role the server took away
 * hides the page the same way a missing one is hidden.
 */
export function failedLoad(error: unknown): Load<never> {
  if (error instanceof ApiError && (error.status === 403 || error.status === 404)) {
    return { kind: 'not-found' };
  }
  return { kind: 'failed' };
}
