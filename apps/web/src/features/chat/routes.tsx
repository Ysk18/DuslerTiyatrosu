import type { RouteObject } from 'react-router';
import RoomsPage from './RoomsPage.tsx';

/** The chat pages (W-CHAT-01 to W-CHAT-08), owned by @tahacali. */
export const chatRoutes: RouteObject[] = [
  { path: 'rooms', element: <RoomsPage /> },
  { path: 'rooms/:roomId', element: <RoomsPage /> },
];
