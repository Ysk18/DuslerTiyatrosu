import type { RouteObject } from 'react-router';
import VerifiedAccountPage from './VerifiedAccountPage.tsx';

/** Pages of the identity area: the verified account (T-03, @Ysk18). */
export const identityRoutes: RouteObject[] = [
  { path: 'settings/verified', element: <VerifiedAccountPage /> },
];
