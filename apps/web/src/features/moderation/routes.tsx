import type { RouteObject } from 'react-router';
import { ContentHistoryPage, UserHistoryPage } from './HistoryPages.tsx';
import QueuePage from './QueuePage.tsx';

/** The moderation pages (WBS-15.2): web only, for Moderators and Admins (FR-15.10). */
export const moderationRoutes: RouteObject[] = [
  { path: 'moderation', element: <QueuePage /> },
  { path: 'moderation/users/:userId', element: <UserHistoryPage /> },
  { path: 'moderation/content/:kind/:contentId', element: <ContentHistoryPage /> },
];
