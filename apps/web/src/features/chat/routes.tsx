import type { RouteObject } from 'react-router';
import CreateRoomPage from './CreateRoomPage.tsx';
import DiscoverPage from './DiscoverPage.tsx';
import JoinWithCodePage from './JoinWithCodePage.tsx';
import RoomsPage from './RoomsPage.tsx';

/** The chat pages (W-CHAT-01 to W-CHAT-08), owned by @tahacali. */
export const chatRoutes: RouteObject[] = [
  { path: 'rooms', element: <RoomsPage /> },
  { path: 'rooms/discover', element: <DiscoverPage /> },
  { path: 'rooms/new', element: <CreateRoomPage /> },
  { path: 'rooms/join', element: <JoinWithCodePage /> },
  { path: 'rooms/:roomId', element: <RoomsPage /> },
];
