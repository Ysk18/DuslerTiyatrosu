import type { RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireLogin from '../../auth/RequireLogin.tsx';

/** Chat area (T-11, @tahacali): the rooms page, private conversations, discover, join, create. */
export const routes: RouteObject[] = [
  {
    element: <RequireLogin />,
    children: [
      { path: 'rooms', element: <Placeholder id="W-CHAT-07" /> },
      { path: 'rooms/discover', element: <Placeholder id="W-CHAT-02" /> },
      { path: 'rooms/new', element: <Placeholder id="W-CHAT-01" /> },
      { path: 'rooms/join', element: <Placeholder id="W-CHAT-03" /> },
      { path: 'rooms/:roomId', element: <Placeholder id="W-CHAT-07" /> },
    ],
  },
];
