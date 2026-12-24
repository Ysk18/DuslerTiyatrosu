import type { RouteObject } from 'react-router';
import RequireLogin from '../../auth/RequireLogin.tsx';
import CreateEventPage from './CreateEventPage.tsx';
import CreateNightPage from './CreateNightPage.tsx';
import EventPage from './EventPage.tsx';
import NightPage from './NightPage.tsx';
import PlansPage from './PlansPage.tsx';

/** The create forms: dialogs over their room, so the rooms page (chat) holds these routes. */
export const overRoomRoutes: RouteObject[] = [
  { path: ':roomId/movie-nights/new', element: <CreateNightPage /> },
  { path: ':roomId/film-events/new', element: <CreateEventPage /> },
];

/**
 * Screenings area (T-13/T-14, @itu-itis23-ciftcia22): NIGHT, EVENT. A night or event link asks a
 * guest to log in on the page itself (it may be shared); the room's plans send a guest to log in
 * first.
 */
export const routes: RouteObject[] = [
  { path: 'movie-nights/:nightId', element: <NightPage /> },
  { path: 'film-events/:eventId', element: <EventPage /> },
  {
    element: <RequireLogin />,
    children: [{ path: 'rooms/:roomId/plans', element: <PlansPage /> }],
  },
];
