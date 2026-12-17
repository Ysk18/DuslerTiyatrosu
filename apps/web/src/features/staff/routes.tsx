import type { RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireAdmin from '../../auth/RequireAdmin.tsx';
import RequireStaff from '../../auth/RequireStaff.tsx';
import { NotFound } from '../../design/index.ts';
import StatisticsPage from './admin/StatisticsPage.tsx';
import UserPage from './admin/UserPage.tsx';
import UsersPage from './admin/UsersPage.tsx';
import VerificationPage from './admin/VerificationPage.tsx';
import StaffLayout from './StaffLayout.tsx';

/**
 * Staff areas: ADMIN (T-04, @eemreyazc; Admins, desktop only) and MOD (T-15,
 * @itu-itis23-ciftcia22; Moderators and Admins). Anyone else gets the ordinary not-found page.
 * ADMIN sits in the staff frame (`StaffLayout`); MOD keeps its placeholders until its part lands.
 */
export const routes: RouteObject[] = [
  {
    path: 'admin',
    element: (
      <RequireAdmin>
        <StaffLayout area="admin" />
      </RequireAdmin>
    ),
    children: [
      { index: true, element: <StatisticsPage /> },
      { path: 'users', element: <UsersPage /> },
      { path: 'users/:userId', element: <UserPage /> },
      { path: 'verification', element: <VerificationPage /> },
      { path: 'verification/:applicationId', element: <VerificationPage /> },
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
