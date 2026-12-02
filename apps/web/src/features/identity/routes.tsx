import type { RouteObject } from 'react-router';
import CheckInboxPage from './CheckInboxPage.tsx';
import ForgotPasswordPage from './ForgotPasswordPage.tsx';
import LoginPage from './LoginPage.tsx';
import RegisterPage from './RegisterPage.tsx';
import ResetPasswordPage from './ResetPasswordPage.tsx';
import VerifyEmailPage from './VerifyEmailPage.tsx';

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
];
