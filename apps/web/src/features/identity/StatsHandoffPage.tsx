import { useCallback, useEffect, useRef, useState } from 'react';
import { Navigate } from 'react-router';
import { useCurrentUser, useSession } from '../../api/session.ts';
import { redeemHandoffCode } from './handoff.ts';
import { useFragmentValue } from './hooks.ts';
import { loginPath } from './next.ts';
import { buttonStyles } from './styles.ts';

type State = 'redeeming' | 'expired' | 'failed' | 'done';

/**
 * `/stats`, the address the app opens for the yearly statistics (W-STATS-01, FR-08.9):
 * `/stats#code=…` redeems the hand-off code once and opens the user's own statistics
 * (`/u/{username}?tab=stats`, @cigdemahmet27's page). A used or expired code, or no session,
 * asks to log in first and comes back here (W-STATS-01.opened-from-the-app-log-in-first).
 */
export default function StatsHandoffPage() {
  const code = useFragmentValue('code');
  const session = useSession();
  const user = useCurrentUser();
  const [state, setState] = useState<State>(code ? 'redeeming' : 'done');
  const sent = useRef(false);

  const redeem = useCallback(async () => {
    if (!code) return;
    const result = await redeemHandoffCode(code);
    setState(result === 'expired' ? 'expired' : result === 'failed' ? 'failed' : 'done');
  }, [code]);

  useEffect(() => {
    if (!code || sent.current) return;
    sent.current = true;
    void redeem();
  }, [code, redeem]);

  if (state === 'failed') {
    return (
      <section
        data-testid="W-STATS-01.handoff"
        className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center"
      >
        <h1 className="text-3xl font-extrabold uppercase">Couldn't load this.</h1>
        <p className="text-neutral-300">Check your connection and try again.</p>
        <button
          type="button"
          onClick={() => {
            setState('redeeming');
            void redeem();
          }}
          className={buttonStyles.primary}
        >
          Try again
        </button>
      </section>
    );
  }
  // With a code, wait for its answer: the session may still be anonymous until then.
  if (state === 'expired' || (state === 'done' && session.status === 'anonymous')) {
    return <Navigate to={loginPath('/stats')} replace />;
  }
  if (state === 'done' && user) {
    return <Navigate to={`/u/${encodeURIComponent(user.username)}?tab=stats`} replace />;
  }
  return (
    <p
      data-testid="W-STATS-01.handoff"
      role="status"
      className="py-16 text-center text-neutral-400"
    >
      One moment…
    </p>
  );
}
