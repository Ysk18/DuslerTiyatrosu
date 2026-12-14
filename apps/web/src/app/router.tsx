import type { RouteObject } from 'react-router';
import { adminRoutes } from '../features/admin/routes.tsx';
import { catalogRoutes } from '../features/catalog/routes.tsx';
import { chatRoutes } from '../features/chat/routes.tsx';
import HomeOrLanding from '../features/identity/HomeOrLanding.tsx';
import { identityRoutes } from '../features/identity/routes.tsx';
import SuspendedGate from '../features/identity/SuspendedGate.tsx';
import { moderationRoutes } from '../features/moderation/routes.tsx';
import { notificationRoutes } from '../features/notification/routes.tsx';
import { profileRoutes } from '../features/profile/routes.tsx';
import { recommenderRoutes } from '../features/recommender/routes.tsx';
import ErrorPage from './ErrorPage.tsx';
import HomePage from './HomePage.tsx';
import Layout from './Layout.tsx';
import NotFoundPage from './NotFoundPage.tsx';
import { screeningsRoutes } from '../features/screenings/routes.tsx';

/**
 * Pages of each feature, owned by that feature's owner (see `src/features/README.md`). Add an
 * area's routes here, e.g. `...profileRoutes` from `../features/profile/routes.tsx`.
 */
const featureRoutes: RouteObject[] = [
  ...catalogRoutes,
  ...profileRoutes,
  ...identityRoutes,
  ...screeningsRoutes,
  ...moderationRoutes,
  ...recommenderRoutes,
  ...adminRoutes,
  ...chatRoutes,
  ...notificationRoutes,
];

/**
 * Every page of the web app. `main.tsx` serves them with a browser router; tests use a memory
 * router on the same routes.
 */
export const appRoutes: RouteObject[] = [
  {
    path: '/',
    // A suspended account sees only the suspended screen (W-AUTH-09), without the layout.
    element: (
      <SuspendedGate>
        <Layout />
      </SuspendedGate>
    ),
    // Last resort when even the layout fails.
    errorElement: <ErrorPage />,
    children: [
      {
        // A page that fails shows the error page inside the layout, so navigation still works.
        errorElement: <ErrorPage />,
        children: [
          // Home for a logged-in user, the landing page (W-AUTH-01) for guests.
          { index: true, element: <HomeOrLanding home={<HomePage />} /> },
          ...featureRoutes,
          { path: '*', element: <NotFoundPage /> },
        ],
      },
    ],
  },
];
