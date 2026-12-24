import type { RouteObject } from 'react-router';
import ComingSoonScreen from './ComingSoonScreen.tsx';
import FilmScreen from './FilmScreen.tsx';
import PersonScreen from './PersonScreen.tsx';
import SearchScreen from './SearchScreen.tsx';

/**
 * Discovery area (catalog, T-05/T-06, @akifdundar): HOME, SEARCH, FILM, PERSON, SOON. Open to
 * guests. The top bar's search field is `TopBarSearch.tsx` here; Home is `HomeScreen.tsx`.
 */
export const routes: RouteObject[] = [
  { path: 'search', element: <SearchScreen /> },
  { path: 'film/:id', element: <FilmScreen /> },
  { path: 'person/:id', element: <PersonScreen /> },
  { path: 'coming-soon', element: <ComingSoonScreen /> },
];
