import { Outlet, type RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireAdmin from '../../auth/RequireAdmin.tsx';
import RequireStaff from '../../auth/RequireStaff.tsx';
import { NotFound } from '../../design/index.ts';

/**
 * Staff areas: ADMIN (T-04, @eemreyazc; Admins, desktop only) and MOD (T-15,
 * @itu-itis23-ciftcia22; Moderators and Admins). Anyone else gets the ordinary not-found page.
 */
export const routes: RouteObject[] = [
  {
    path: 'admin',
    element: (
      <RequireAdmin>
        <Outlet />
      </RequireAdmin>
    ),
    children: [
      { index: true, element: <Placeholder id="W-ADMIN-01" /> },
      { path: 'users', element: <Placeholder id="W-ADMIN-02" /> },
      { path: 'users/:userId', element: <Placeholder id="W-ADMIN-03" /> },
      { path: 'verification', element: <Placeholder id="W-ADMIN-08" /> },
      { path: 'verification/:applicationId', element: <Placeholder id="W-ADMIN-08" /> },
      { path: '*', element: <NotFound /> },
    ],
  },
  {
    element: <RequireStaff />,
    children: [
      { path: 'moderation', element: <Placeholder id="W-MOD-01" /> },
      { path: 'moderation/users/:userId', element: <Placeholder id="W-MOD-04" /> },
      { path: 'moderation/content/:kind/:contentId', element: <Placeholder id="W-MOD-05" /> },
      { path: 'moderation/words', element: <Placeholder id="W-MOD-06" /> },
      { path: 'moderation/words/:list', element: <Placeholder id="W-MOD-06" /> },
      { path: 'moderation/domains', element: <Placeholder id="W-MOD-07" /> },
      { path: 'moderation/settings', element: <Placeholder id="W-MOD-08" /> },
    ],
  },
];
