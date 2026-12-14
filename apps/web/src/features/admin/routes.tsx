import type { RouteObject } from 'react-router';
import NotFoundPage from '../../app/NotFoundPage.tsx';
import AdminLayout from './AdminLayout.tsx';
import RequireAdmin from './RequireAdmin.tsx';
import StatisticsPage from './StatisticsPage.tsx';
import UserPage from './UserPage.tsx';
import UsersPage from './UsersPage.tsx';
import VerificationRequestsPage from './VerificationRequestsPage.tsx';

/**
 * The admin panel (T-04, WBS-4.2): web only, desktop only, for Admins (FR-04.1). Every page is
 * a child of the staff area's layout; anything else under `/admin` is not found.
 */
export const adminRoutes: RouteObject[] = [
  {
    path: 'admin',
    element: (
      <RequireAdmin>
        <AdminLayout />
      </RequireAdmin>
    ),
    children: [
      { index: true, element: <StatisticsPage /> },
      { path: 'users', element: <UsersPage /> },
      { path: 'users/:userId', element: <UserPage /> },
      { path: 'verification', element: <VerificationRequestsPage /> },
      { path: 'verification/:applicationId', element: <VerificationRequestsPage /> },
      { path: '*', element: <NotFoundPage /> },
    ],
  },
];
