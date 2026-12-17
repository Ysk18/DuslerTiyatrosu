import type { RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireLogin from '../../auth/RequireLogin.tsx';

/**
 * Social area (recommender T-09/T-10 @Ysk18, notifications T-12 @tahacali): TWINS, VERIFIED,
 * NOTIF. The bell's dropdown (W-NOTIF-01) is in the shell (`src/app/ShellBell.tsx`, data in
 * `src/notifications`). `settingsRoutes` join `/settings`.
 */
export const routes: RouteObject[] = [
  {
    element: <RequireLogin />,
    children: [
      { path: 'twins', element: <Placeholder id="W-TWINS-02" /> },
      { path: 'twins/:userId', element: <Placeholder id="W-TWINS-02" /> },
      { path: 'notifications', element: <Placeholder id="W-NOTIF-02" /> },
    ],
  },
];

export const settingsRoutes: RouteObject[] = [
  { path: 'verified', element: <Placeholder id="W-VERIFIED-01" /> },
];
