import type { RouteObject } from 'react-router';
import FilmPage from './FilmPage.tsx';

/** Pages of the catalogue area (T-05, T-06). */
export const catalogRoutes: RouteObject[] = [{ path: 'film/:id', element: <FilmPage /> }];
