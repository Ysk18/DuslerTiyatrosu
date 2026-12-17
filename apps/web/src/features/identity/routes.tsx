import { Navigate, type RouteObject } from 'react-router';
import RequireLogin from '../../auth/RequireLogin.tsx';
import StatsHandoffPage from '../../auth/StatsHandoffPage.tsx';
import AccountScreen from './AccountScreen.tsx';
import BlockedUsersScreen from './BlockedUsersScreen.tsx';
import CheckInboxScreen from './CheckInboxScreen.tsx';
import ChooseUsernameScreen from './ChooseUsernameScreen.tsx';
import ForgotPasswordScreen from './ForgotPasswordScreen.tsx';
import LoginScreen from './LoginScreen.tsx';
import PrivacyScreen from './PrivacyScreen.tsx';
import RegionScreen from './RegionScreen.tsx';
import RegisterScreen from './RegisterScreen.tsx';
import ResetPasswordScreen from './ResetPasswordScreen.tsx';
import VerifyEmailScreen from './VerifyEmailScreen.tsx';

/**
 * Identity area (T-01, @eemreyazc): AUTH, ACCOUNT, SETTINGS, PRIVACY, SAFETY. The first paths
 * are the ones the e-mails link to (verify, reset): never change them.
 *
 * `fullScreenRoutes` are drawn without the shell (W-AUTH-02 …); `routes` sit in the shell;
 * `settingsRoutes` are the children of `/settings` (with the social area's Verified account),
 * inside `SettingsLayout`.
 */
export const fullScreenRoutes: RouteObject[] = [
  { path: 'login', element: <LoginScreen /> },
  { path: 'register', element: <RegisterScreen /> },
  { path: 'verify-email', element: <VerifyEmailScreen /> },
  { path: 'forgot-password', element: <ForgotPasswordScreen /> },
  { path: 'reset-password', element: <ResetPasswordScreen /> },
  { path: 'register/check-inbox', element: <CheckInboxScreen variant="signup" /> },
  { path: 'forgot-password/sent', element: <CheckInboxScreen variant="reset" /> },
  {
    path: 'welcome/username',
    element: (
      <RequireLogin>
        <ChooseUsernameScreen />
      </RequireLogin>
    ),
  },
];

export const routes: RouteObject[] = [
  // The app's link to the yearly statistics (FR-01.20): redeems a hand-off code.
  { path: 'stats', element: <StatsHandoffPage /> },
];

export const settingsRoutes: RouteObject[] = [
  // From 768 px Settings opens Account; on phones `/settings` is the list (SettingsLayout).
  { index: true, element: <Navigate to="account" replace /> },
  { path: 'account', element: <AccountScreen /> },
  { path: 'privacy', element: <PrivacyScreen /> },
  { path: 'blocked', element: <BlockedUsersScreen /> },
  { path: 'region', element: <RegionScreen /> },
];
