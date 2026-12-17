import type { RouteObject } from 'react-router';
import Placeholder from '../../app/Placeholder.tsx';

/**
 * Discovery area (catalog, T-05/T-06, @akifdundar): HOME, SEARCH, FILM, PERSON, SOON. Open to
 * guests. The top bar's search field is `TopBarSearch.tsx` here.
 */
export const routes: RouteObject[] = [
  { path: 'search', element: <Placeholder id="W-SEARCH-02" /> },
  { path: 'film/:id', element: <Placeholder id="W-FILM-01" /> },
  { path: 'person/:id', element: <Placeholder id="W-PERSON-01" /> },
  { path: 'coming-soon', element: <Placeholder id="W-SOON-01" /> },
];
