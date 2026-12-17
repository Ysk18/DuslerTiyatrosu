import type { RouteObject } from 'react-router';
import RequireLogin from '../../auth/RequireLogin.tsx';
import NotificationsScreen from './notifications/NotificationsScreen.tsx';
import MessageRoute from './twins/MessageRoute.tsx';
import TwinsScreen from './twins/TwinsScreen.tsx';
import VerifiedScreen from './verified/VerifiedScreen.tsx';

/**
 * Social area (recommender T-09/T-10 @Ysk18, notifications T-12 @tahacali): TWINS, VERIFIED,
 * NOTIF. The bell's dropdown (W-NOTIF-01) is in the shell (`src/app/ShellBell.tsx`, data in
 * `src/notifications`). `settingsRoutes` join `/settings`.
 */
export const routes: RouteObject[] = [
  {
    element: <RequireLogin />,
    children: [
      { path: 'twins', element: <TwinsScreen /> },
      { path: 'twins/:userId', element: <TwinsScreen /> },
      { path: 'twins/:userId/message', element: <MessageRoute /> },
      { path: 'notifications', element: <NotificationsScreen /> },
    ],
  },
];

export const settingsRoutes: RouteObject[] = [
  { path: 'verified', element: <VerifiedScreen key="status" mode="status" /> },
  { path: 'verified/apply', element: <VerifiedScreen key="apply" mode="apply" /> },
];
