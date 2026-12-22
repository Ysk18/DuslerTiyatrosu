import type { RouteObject } from 'react-router';
import RequireAdmin from '../../auth/RequireAdmin.tsx';
import RequireStaff from '../../auth/RequireStaff.tsx';
import { NotFound } from '../../design/index.ts';
import StatisticsPage from './admin/StatisticsPage.tsx';
import UserPage from './admin/UserPage.tsx';
import UsersPage from './admin/UsersPage.tsx';
import VerificationPage from './admin/VerificationPage.tsx';
import { ContentHistoryPage, UserHistoryPage } from './moderation/HistoryPages.tsx';
import DomainsPage from './moderation/DomainsPage.tsx';
import QueuePage from './moderation/QueuePage.tsx';
import SettingsPage from './moderation/SettingsPage.tsx';
import WordListsPage from './moderation/WordListsPage.tsx';
import StaffLayout from './StaffLayout.tsx';

/**
 * Staff areas: ADMIN (T-04, @eemreyazc; Admins, desktop only) and MOD (T-15,
 * @itu-itis23-ciftcia22; Moderators and Admins). Anyone else gets the ordinary not-found page.
 * Both share the staff frame (`StaffLayout`: staff bar, sub-navigation, flag-only banner).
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
    path: 'moderation',
    element: (
      <RequireStaff>
        <StaffLayout area="moderation" />
      </RequireStaff>
    ),
    children: [
      { index: true, element: <QueuePage /> },
      { path: 'users/:userId', element: <UserHistoryPage /> },
      { path: 'content/:kind/:contentId', element: <ContentHistoryPage /> },
      { path: 'words', element: <WordListsPage /> },
      { path: 'words/:list', element: <WordListsPage /> },
      { path: 'domains', element: <DomainsPage /> },
      { path: 'settings', element: <SettingsPage /> },
      { path: '*', element: <NotFound /> },
    ],
  },
];
