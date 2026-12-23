import type { RouteObject } from 'react-router';
import RequireLogin from '../../auth/RequireLogin.tsx';
import { overRoomRoutes } from '../screenings/routes.tsx';
import CreateRoomRoute from './CreateRoom.tsx';
import Discover from './Discover.tsx';
import JoinCodeRoute from './JoinCode.tsx';
import RoomsPage, { PickRoom } from './RoomsPage.tsx';

/** Chat area (T-11, @tahacali): the rooms page, private conversations, discover, join, create. */
export const routes: RouteObject[] = [
  {
    element: <RequireLogin />,
    children: [
      {
        path: 'rooms',
        element: <RoomsPage />,
        children: [
          { index: true, element: <PickRoom /> },
          { path: 'discover', element: <Discover /> },
          { path: 'new', element: <CreateRoomRoute /> },
          { path: 'join', element: <JoinCodeRoute /> },
          // The rooms page draws the room itself, so it stays under Create and Join code.
          { path: ':roomId', element: null },
          // New Movie Night and New Film Event open over their room (W-NIGHT-03, W-EVENT-01).
          ...overRoomRoutes,
        ],
      },
    ],
  },
];
