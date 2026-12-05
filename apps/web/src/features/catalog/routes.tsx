import type { RouteObject } from 'react-router';
import ComingSoonPage from './ComingSoonPage.tsx';
import FilmPage from './FilmPage.tsx';
import PersonPage from './PersonPage.tsx';
import SearchPage from './SearchPage.tsx';

/** Pages of the catalogue area (T-05, T-06). */
export const catalogRoutes: RouteObject[] = [
  { path: 'film/:id', element: <FilmPage /> },
  { path: 'person/:id', element: <PersonPage /> },
  { path: 'search', element: <SearchPage /> },
  { path: 'coming-soon', element: <ComingSoonPage /> },
];
