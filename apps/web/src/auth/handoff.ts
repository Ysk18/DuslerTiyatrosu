import type { Schemas } from '@solaris/api-types';
import { api } from '../api/client.ts';
import { ApiError } from '../api/errors.ts';
import {
  accessTokenExpiresSoon,
  getSession,
  refreshSession,
  startSessionWith,
} from '../api/session.ts';

export type HandoffResult = 'signed-in' | 'expired' | 'suspended' | 'failed';

/**
 * Exchanges a hand-off code from the app (FR-01.20, identity spec section 8.6) for a web session:
 * `POST /api/auth/web-handoff/redeem`, then the session starts as after a login (the server sets
 * the refresh cookie). The code is single use and valid for 60 seconds; never log it.
 *
 * Read the code with `useFragmentValue('code')`, which also removes it from the address. Results:
 * `expired` (unknown, used or expired, or another user's: ask to log in), `suspended` (the
 * suspended screen is already showing), `failed` (no connection, or the browser's own session
 * could not be checked yet: the same code may be tried again).
 *
 * A browser that is already logged in keeps its session (SR-09, ADR 0036): the redeem carries its
 * access token, and the server refuses a code of another user (`401`, `expired` here: a link
 * from someone else's app can neither log this browser out nor plant that account in it); for
 * the same user's code it starts no second session and answers a new access token for this one.
 */
export async function redeemHandoffCode(code: string): Promise<HandoffResult> {
  // A startup refresh still in flight must not end after the redeem and replace its session.
  if (getSession().status === 'unknown') await refreshSession();
  // Still unknown: the refresh failed only for now (429, 5xx, no connection), and this browser may
  // hold a session. Sent without its bearer, the code would replace it (SR-09): try again later.
  if (getSession().status === 'unknown') return 'failed';
  // The access token goes with the redeem, so it must still be valid: a stale one would be a
  // `401` and look like an expired code.
  if (getSession().status === 'authenticated' && accessTokenExpiresSoon()) await refreshSession();
  try {
    // Already logged in as the code's user: a new access token for the same session (no cookie).
    const answer = await api<Schemas['TokenResponse']>('/api/auth/web-handoff/redeem', {
      method: 'POST',
      body: { code },
    });
    startSessionWith(answer);
    return 'signed-in';
  } catch (error) {
    if (!(error instanceof ApiError)) return 'failed';
    if (error.code === 'account_suspended') return 'suspended';
    if (error.status === 401) return 'expired';
    return 'failed';
  }
}
