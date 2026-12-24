import { useCallback, useEffect, useRef, useState } from 'react';
import { Navigate } from 'react-router';
import { useCurrentUser, useSession } from '../api/session.ts';
import { paths } from '../app/paths.ts';
import { ErrorState } from '../design/index.ts';
import { redeemHandoffCode } from './handoff.ts';
import { useFragmentValue } from './hooks.ts';
import { loginPath } from './next.ts';

type State = 'redeeming' | 'expired' | 'failed' | 'done';

/**
 * `/stats`, the address the app opens for the yearly statistics (W-STATS-01, FR-08.9):
 * `/stats#code=…` redeems the hand-off code once and opens the user's own statistics
 * (`/u/{username}?tab=stats`, @cigdemahmet27's page). A used or expired code, or no session,
 * asks to log in first and comes back here (W-STATS-01.opened-from-the-app-log-in-first). A
 * browser that is already logged in stays logged in as itself, also when the code was another
 * user's (SR-09), and opens its own statistics.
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
      <ErrorState
        variant="page"
        testId="W-STATS-01.handoff"
        onRetry={() => {
          setState('redeeming');
          void redeem();
        }}
      />
    );
  }
  if (state === 'done' || state === 'expired') {
    if (user) return <Navigate to={paths.cinema(user.username, 'stats')} replace />;
    if (state === 'expired' || session.status === 'anonymous') {
      return <Navigate to={loginPath('/stats')} replace />;
    }
  }
  return (
    <p
      data-testid="W-STATS-01.handoff"
      role="status"
      className="py-16 text-center type-body-l text-text-secondary"
    >
      One moment…
    </p>
  );
}
