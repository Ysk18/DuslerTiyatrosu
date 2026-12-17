import type { ReactNode } from 'react';
import { Outlet } from 'react-router';
import { useCurrentUser } from '../api/session.ts';
import { NotFound } from '../design/index.ts';
import RequireLogin from './RequireLogin.tsx';

/**
 * Guards the moderation pages (FR-15.10): guests go to Log in; anyone but a Moderator or an
 * Admin gets the ordinary not-found page, so the area does not show that it exists. The server
 * checks the role on every moderation call; a `403` from it shows the not-found page too.
 * Use it as a layout route (`element: <RequireStaff />`) or around one element.
 */
export default function RequireStaff({ children }: { children?: ReactNode }) {
  return (
    <RequireLogin>
      <StaffOnly>{children ?? <Outlet />}</StaffOnly>
    </RequireLogin>
  );
}

function StaffOnly({ children }: { children: ReactNode }) {
  const me = useCurrentUser();
  if (me?.role !== 'moderator' && me?.role !== 'admin') return <NotFound />;
  return children;
}
