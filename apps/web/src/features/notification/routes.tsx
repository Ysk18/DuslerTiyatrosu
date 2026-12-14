import type { RouteObject } from 'react-router';
import NotificationsPage from './NotificationsPage.tsx';

/** Pages of the notification area (T-12, @tahacali). The bell lives in the header. */
export const notificationRoutes: RouteObject[] = [
  { path: 'notifications', element: <NotificationsPage /> },
];
