import type { RouteObject } from 'react-router';
import RequireLogin from '../../auth/RequireLogin.tsx';
import WatchedPage from './cinema/WatchedPage.tsx';
import ListEditor from './lists/ListEditor.tsx';
import ListPage from './lists/ListPage.tsx';
import CinemaRoute from './CinemaRoute.tsx';

/**
 * Profile area (T-07/T-08, @cigdemahmet27): PROFILE, LISTS, DIARY, STATS. A cinema is
 * `/u/:username` with its tabs in `?tab=` (diary, watchlist, lists, stats).
 */
export const routes: RouteObject[] = [
  { path: 'u/:username', element: <CinemaRoute /> },
  { path: 'u/:username/watched', element: <WatchedPage /> },
  { path: 'lists/:listId', element: <ListPage /> },
  {
    path: 'lists/new',
    element: (
      <RequireLogin>
        <ListEditor />
      </RequireLogin>
    ),
  },
  {
    path: 'lists/:listId/edit',
    element: (
      <RequireLogin>
        <ListEditor />
      </RequireLogin>
    ),
  },
];
