import { Navigate, type RouteObject } from 'react-router';
import AccountPage from './AccountPage.tsx';
import BlockedUsersPage from './BlockedUsersPage.tsx';
import CheckInboxPage from './CheckInboxPage.tsx';
import ForgotPasswordPage from './ForgotPasswordPage.tsx';
import LoginPage from './LoginPage.tsx';
import PrivacyPage from './PrivacyPage.tsx';
import RegionPage from './RegionPage.tsx';
import RegisterPage from './RegisterPage.tsx';
import RequireLogin from './RequireLogin.tsx';
import ResetPasswordPage from './ResetPasswordPage.tsx';
import SettingsLayout from './SettingsLayout.tsx';
import StatsHandoffPage from './StatsHandoffPage.tsx';
import VerifiedAccountPage from './VerifiedAccountPage.tsx';
import VerifyEmailPage from './VerifyEmailPage.tsx';
import WelcomePage from './WelcomePage.tsx';

/**
 * Pages of the identity area (T-01). The first five paths are the ones the e-mails link to
 * (identity spec, section 13): never change them without the e-mail templates.
 */
export const identityRoutes: RouteObject[] = [
  { path: 'login', element: <LoginPage /> },
  { path: 'register', element: <RegisterPage /> },
  { path: 'verify-email', element: <VerifyEmailPage /> },
  { path: 'forgot-password', element: <ForgotPasswordPage /> },
  { path: 'reset-password', element: <ResetPasswordPage /> },
  { path: 'register/check-inbox', element: <CheckInboxPage kind="verify" /> },
  { path: 'forgot-password/sent', element: <CheckInboxPage kind="reset" /> },
  {
    // W-AUTH-06: after a first Google sign-up (Log in and Create account send the user here).
    path: 'welcome/username',
    element: (
      <RequireLogin>
        <WelcomePage />
      </RequireLogin>
    ),
  },
  // The app opens the statistics here with a hand-off code (FR-01.20, spec section 8.6).
  { path: 'stats', element: <StatsHandoffPage /> },
  {
    // Settings need a logged-in user; other areas add their sections as children here.
    path: 'settings',
    element: (
      <RequireLogin>
        <SettingsLayout />
      </RequireLogin>
    ),
    children: [
      { index: true, element: <Navigate to="account" replace /> },
      { path: 'account', element: <AccountPage /> },
      { path: 'privacy', element: <PrivacyPage /> },
      { path: 'blocked', element: <BlockedUsersPage /> },
      { path: 'region', element: <RegionPage /> },
      // The verified account (W-VERIFIED-01 to 03, T-03, @Ysk18).
      { path: 'verified', element: <VerifiedAccountPage /> },
    ],
  },
];
