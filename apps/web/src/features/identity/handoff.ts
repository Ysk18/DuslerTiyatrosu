import type { Schemas } from '@solaris/api-types';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { getSession, refreshSession, startSessionWith } from '../../api/session.ts';

export type HandoffResult = 'signed-in' | 'expired' | 'suspended' | 'failed';

/**
 * Exchanges a hand-off code from the app (FR-01.20, identity spec section 8.6) for a web session:
 * `POST /api/auth/web-handoff/redeem`, then the session starts as after a login (the server sets
 * the refresh cookie). The code is single use and valid for 60 seconds; never log it.
 *
 * Read the code with `useFragmentValue('code')`, which also removes it from the address. Results:
 * `expired` (unknown, used or expired: ask to log in), `suspended` (the suspended screen is
 * already showing), `failed` (no connection: the same code may be tried again). A browser that is
 * already logged in ends that session on the server first (`POST /api/auth/logout`).
 */
export async function redeemHandoffCode(code: string): Promise<HandoffResult> {
  // A startup refresh still in flight must not end after the redeem and replace its session.
  if (getSession().status === 'unknown') await refreshSession();
  // The redeem replaces the refresh cookie, which would leave this browser's old session alive
  // on the server until it expires: end it first. The other tabs are not told; they move to the
  // new session at their next refresh. A code that turns out expired then asks to log in, as
  // it already did.
  if (getSession().status === 'authenticated') {
    try {
      await fetch('/api/auth/logout', { method: 'POST', credentials: 'same-origin' });
    } catch {
      // Offline: the redeem fails too and the same code may be tried again.
    }
  }
  try {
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
