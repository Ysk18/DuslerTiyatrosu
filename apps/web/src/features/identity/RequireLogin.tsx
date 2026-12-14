import type { ReactNode } from 'react';
import { Navigate, Outlet, useLocation } from 'react-router';
import { useSession } from '../../api/session.ts';
import { loginPath } from './next.ts';

/**
 * Guards pages that need a logged-in user. Use it as a layout route around them:
 *
 * ```tsx
 * { element: <RequireLogin />, children: [{ path: 'rooms', element: <RoomsPage /> }] }
 * ```
 *
 * or around one element: `<RequireLogin><RoomsPage /></RequireLogin>`. Guests go to
 * `/login?next=<this page>` and come back after logging in. While the session is still unknown
 * (the refresh after a reload), nothing is shown yet. The fragment is never carried over: it may
 * hold a link token.
 */
export default function RequireLogin({ children }: { children?: ReactNode }) {
  const session = useSession();
  const location = useLocation();

  if (session.status === 'unknown') {
    return (
      <p role="status" className="sr-only">
        Loading…
      </p>
    );
  }
  if (session.status !== 'authenticated') {
    return <Navigate to={loginPath(`${location.pathname}${location.search}`)} replace />;
  }
  return children ?? <Outlet />;
}
