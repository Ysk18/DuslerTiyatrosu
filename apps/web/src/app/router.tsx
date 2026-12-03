import type { RouteObject } from 'react-router';
import { catalogRoutes } from '../features/catalog/routes.tsx';
import { notificationRoutes } from '../features/notification/routes.tsx';
import { profileRoutes } from '../features/profile/routes.tsx';
import ErrorPage from './ErrorPage.tsx';
import HomePage from './HomePage.tsx';
import Layout from './Layout.tsx';
import NotFoundPage from './NotFoundPage.tsx';

/**
 * Pages of each feature, owned by that feature's owner (see `src/features/README.md`). Add an
 * area's routes here, e.g. `...profileRoutes` from `../features/profile/routes.tsx`.
 */
const featureRoutes: RouteObject[] = [...catalogRoutes, ...profileRoutes, ...notificationRoutes];

/**
 * Every page of the web app. `main.tsx` serves them with a browser router; tests use a memory
 * router on the same routes.
 */
export const appRoutes: RouteObject[] = [
  {
    path: '/',
    element: <Layout />,
    // Last resort when even the layout fails.
    errorElement: <ErrorPage />,
    children: [
      {
        // A page that fails shows the error page inside the layout, so navigation still works.
        errorElement: <ErrorPage />,
        children: [
          { index: true, element: <HomePage /> },
          ...featureRoutes,
          { path: '*', element: <NotFoundPage /> },
        ],
      },
    ],
  },
];
