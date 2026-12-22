import { lazy, Suspense } from 'react';
import type { RouteObject } from 'react-router';
import SuspendedGate from '../auth/SuspendedGate.tsx';
import { NotFound, ToastProvider } from '../design/index.ts';
import { routes as chatRoutes } from '../features/chat/routes.tsx';
import HomeScreen from '../features/discovery/HomeScreen.tsx';
import { routes as discoveryRoutes } from '../features/discovery/routes.tsx';
import LandingScreen from '../features/identity/LandingScreen.tsx';
import {
  fullScreenRoutes as identityFullScreenRoutes,
  routes as identityRoutes,
  settingsRoutes as identitySettingsRoutes,
} from '../features/identity/routes.tsx';
import SettingsLayout from '../features/identity/SettingsLayout.tsx';
import { routes as profileRoutes } from '../features/profile/routes.tsx';
import { routes as screeningsRoutes } from '../features/screenings/routes.tsx';
import {
  routes as socialRoutes,
  settingsRoutes as socialSettingsRoutes,
} from '../features/social/routes.tsx';
import { routes as staffRoutes } from '../features/staff/routes.tsx';
import ErrorPage from './ErrorPage.tsx';
import HomeOrLanding from './HomeOrLanding.tsx';
import Page from './Page.tsx';
import Shell from './Shell.tsx';

/** `/__design`: every component and token (development builds only, never in production). */
const DesignPage = import.meta.env.DEV ? lazy(() => import('./DesignPage.tsx')) : null;

/**
 * The pages of each area, owned by that area's builder: each area edits only its own
 * `features/<area>/routes.tsx`. The paths are the app's addresses (`paths.ts`).
 */
const areaRoutes: RouteObject[] = [
  ...identityRoutes,
  ...discoveryRoutes,
  ...profileRoutes,
  ...socialRoutes,
  ...chatRoutes,
  ...screeningsRoutes,
  ...staffRoutes,
  {
    path: 'settings',
    element: <SettingsLayout />,
    children: [...identitySettingsRoutes, ...socialSettingsRoutes],
  },
];

/**
 * Every page of the web app. `main.tsx` serves them with a browser router; tests use a memory
 * router on the same routes (`src/test/render.tsx`). A suspended account sees only the
 * suspended page; full-screen pages (Log in …) have no shell; the rest is in the shell.
 */
export const appRoutes: RouteObject[] = [
  {
    path: '/',
    element: (
      <SuspendedGate>
        <ToastProvider>
          <Page />
        </ToastProvider>
      </SuspendedGate>
    ),
    errorElement: <ErrorPage />,
    children: [
      ...identityFullScreenRoutes,
      {
        element: <Shell />,
        children: [
          {
            errorElement: <ErrorPage />,
            children: [
              {
                index: true,
                element: <HomeOrLanding home={<HomeScreen />} landing={<LandingScreen />} />,
              },
              ...areaRoutes,
              ...(DesignPage
                ? [
                    {
                      path: '__design',
                      element: (
                        <Suspense fallback={null}>
                          <DesignPage />
                        </Suspense>
                      ),
                    },
                  ]
                : []),
              { path: '*', element: <NotFound /> },
            ],
          },
        ],
      },
    ],
  },
];
