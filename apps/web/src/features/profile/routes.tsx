import type { RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';
import RequireLogin from '../../auth/RequireLogin.tsx';
import CinemaRoute from './CinemaRoute.tsx';

/**
 * Profile area (T-07/T-08, @cigdemahmet27): PROFILE, LISTS, DIARY, STATS. A cinema is
 * `/u/:username` with its tabs in `?tab=` (diary, watchlist, lists, stats).
 */
export const routes: RouteObject[] = [
  { path: 'u/:username', element: <CinemaRoute /> },
  { path: 'u/:username/watched', element: <Placeholder id="W-PROFILE-04" /> },
  { path: 'lists/:listId', element: <Placeholder id="W-LISTS-03" /> },
  {
    path: 'lists/:listId/edit',
    element: (
      <RequireLogin>
        <Placeholder id="W-LISTS-04" />
      </RequireLogin>
    ),
  },
];
