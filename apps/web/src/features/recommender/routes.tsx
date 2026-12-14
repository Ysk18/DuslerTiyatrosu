import type { RouteObject } from 'react-router';
import TwinsPage from './TwinsPage.tsx';

/** Pages of the recommender area (T-09, @Ysk18). */
export const recommenderRoutes: RouteObject[] = [
  { path: 'twins', element: <TwinsPage /> },
  { path: 'twins/:userId', element: <TwinsPage /> },
];
