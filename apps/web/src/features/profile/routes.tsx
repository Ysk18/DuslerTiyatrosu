import type { RouteObject } from 'react-router';
import CinemaPage from './CinemaPage.tsx';
import ListPage from './ListPage.tsx';

/** Pages of the profile area (T-07, T-08). */
export const profileRoutes: RouteObject[] = [
  { path: 'u/:username', element: <CinemaPage /> },
  { path: 'lists/:listId', element: <ListPage /> },
];
