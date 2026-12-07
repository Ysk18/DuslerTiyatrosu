import type { ReactNode } from 'react';
import { useCurrentUser } from '../../api/session.ts';
import NotFoundPage from '../../app/NotFoundPage.tsx';
import RequireLogin from '../identity/RequireLogin.tsx';
import DesktopGate from './DesktopGate.tsx';

/**
 * Guards the admin area (FR-04.1): guests go to Log in (`RequireLogin`); anyone but an Admin
 * gets the app's ordinary "Page not found", so the area does not show that it exists; an Admin
 * on a phone, a tablet or a narrow window gets the desktop gate (W-SYSTEM-04). This only hides
 * screens: the server checks the role on every admin call, and a `403` from it shows the
 * not-found page too.
 */
export default function RequireAdmin({ children }: { children: ReactNode }) {
  return (
    <RequireLogin>
      <AdminOnly>{children}</AdminOnly>
    </RequireLogin>
  );
}

function AdminOnly({ children }: { children: ReactNode }) {
  const me = useCurrentUser();
  if (me?.role !== 'admin') return <NotFoundPage />;
  return <DesktopGate>{children}</DesktopGate>;
}
