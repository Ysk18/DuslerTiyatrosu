import { Navigate, type RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireLogin from '../../auth/RequireLogin.tsx';
import StatsHandoffPage from '../../auth/StatsHandoffPage.tsx';

/**
 * Identity area (T-01, @eemreyazc): AUTH, ACCOUNT, SETTINGS, PRIVACY, SAFETY. The first paths
 * are the ones the e-mails link to (verify, reset): never change them.
 *
 * `fullScreenRoutes` are drawn without the shell (W-AUTH-02 …); `routes` sit in the shell;
 * `settingsRoutes` are the children of `/settings` (with the social area's Verified account),
 * inside `SettingsLayout`.
 */
export const fullScreenRoutes: RouteObject[] = [
  { path: 'login', element: <Placeholder id="W-AUTH-02" fullScreen /> },
  { path: 'register', element: <Placeholder id="W-AUTH-03" fullScreen /> },
  { path: 'verify-email', element: <Placeholder id="W-AUTH-07" fullScreen /> },
  { path: 'forgot-password', element: <Placeholder id="W-AUTH-05" fullScreen /> },
  { path: 'reset-password', element: <Placeholder id="W-AUTH-08" fullScreen /> },
  { path: 'register/check-inbox', element: <Placeholder id="W-AUTH-04" fullScreen /> },
  { path: 'forgot-password/sent', element: <Placeholder id="W-AUTH-04" fullScreen /> },
  {
    path: 'welcome/username',
    element: (
      <RequireLogin>
        <Placeholder id="W-AUTH-06" fullScreen />
      </RequireLogin>
    ),
  },
];

export const routes: RouteObject[] = [
  // The app's link to the yearly statistics (FR-01.20): redeems a hand-off code.
  { path: 'stats', element: <StatsHandoffPage /> },
];

export const settingsRoutes: RouteObject[] = [
  { index: true, element: <Navigate to="account" replace /> },
  { path: 'account', element: <Placeholder id="W-ACCOUNT-01" /> },
  { path: 'privacy', element: <Placeholder id="W-PRIVACY-01" /> },
  { path: 'blocked', element: <Placeholder id="W-SAFETY-01" /> },
  { path: 'region', element: <Placeholder id="W-SETTINGS-01" /> },
];
