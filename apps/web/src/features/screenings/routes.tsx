import type { RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireLogin from '../../auth/RequireLogin.tsx';

/** Screenings area (T-13/T-14, @itu-itis23-ciftcia22): NIGHT, EVENT. */
export const routes: RouteObject[] = [
  { path: 'movie-nights/:nightId', element: <Placeholder id="W-NIGHT-04" /> },
  { path: 'film-events/:eventId', element: <Placeholder id="W-EVENT-02" /> },
  {
    element: <RequireLogin />,
    children: [
      { path: 'rooms/:roomId/plans', element: <Placeholder id="W-NIGHT-01" /> },
      { path: 'rooms/:roomId/movie-nights/new', element: <Placeholder id="W-NIGHT-03" /> },
      { path: 'rooms/:roomId/film-events/new', element: <Placeholder id="W-EVENT-01" /> },
    ],
  },
];
