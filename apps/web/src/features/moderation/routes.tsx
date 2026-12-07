import type { RouteObject } from 'react-router';
import DomainsPage from './DomainsPage.tsx';
import { ContentHistoryPage, UserHistoryPage } from './HistoryPages.tsx';
import ModerationLayout from './ModerationLayout.tsx';
import QueuePage from './QueuePage.tsx';
import SettingsPage from './SettingsPage.tsx';
import WordListsPage from './WordListsPage.tsx';

/**
 * The moderation pages (WBS-15.2): web only, for Moderators and Admins (FR-15.10). They share
 * `ModerationLayout`: the staff navigation and flag-only mode.
 */
export const moderationRoutes: RouteObject[] = [
  {
    element: <ModerationLayout />,
    children: [
      { path: 'moderation', element: <QueuePage /> },
      { path: 'moderation/users/:userId', element: <UserHistoryPage /> },
      { path: 'moderation/content/:kind/:contentId', element: <ContentHistoryPage /> },
      { path: 'moderation/words', element: <WordListsPage /> },
      { path: 'moderation/words/:list', element: <WordListsPage /> },
      { path: 'moderation/domains', element: <DomainsPage /> },
      { path: 'moderation/settings', element: <SettingsPage /> },
    ],
  },
];
