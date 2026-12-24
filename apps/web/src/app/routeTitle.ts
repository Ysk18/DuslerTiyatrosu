import { useEffect } from 'react';
import { matchPath, useLocation } from 'react-router';
import { setRouteTitle } from './pageTitle.ts';

/** The name of each address, the first match wins; a page can set a better one (its film). */
const NAMES: [pattern: string, name: string | ((id: string) => string)][] = [
  ['/', 'Home'],
  ['/search', 'Search'],
  ['/coming-soon', 'Coming soon'],
  ['/film/:id', 'Film'],
  ['/person/:id', 'Person'],
  ['/u/:id', (username) => `@${username}`],
  ['/u/:id/watched', (username) => `@${username} · Watched`],
  ['/lists/new', 'New list'],
  ['/lists/:id', 'List'],
  ['/lists/:id/edit', 'Edit list'],
  ['/twins/*', 'Film twins'],
  ['/notifications', 'Notifications'],
  ['/rooms/discover', 'Discover rooms'],
  ['/rooms/new', 'Create a room'],
  ['/rooms/join', 'Join with a code'],
  ['/rooms/:id/plans', 'Plans'],
  ['/rooms/:id/movie-nights/new', 'New Movie Night'],
  ['/rooms/:id/film-events/new', 'New Film Event'],
  ['/rooms/*', 'Rooms'],
  ['/movie-nights/:id', 'Movie Night'],
  ['/film-events/:id', 'Film Event'],
  ['/admin/*', 'Admin'],
  ['/moderation/*', 'Moderation'],
];

export function routeTitle(pathname: string): string | null {
  for (const [pattern, name] of NAMES) {
    const match = matchPath(pattern, pathname);
    if (match) return typeof name === 'string' ? name : name(match.params.id ?? '');
  }
  return null;
}

/** Names the browser tab after the open address, until the page names itself. */
export function useRouteTitle() {
  const { pathname } = useLocation();
  useEffect(() => setRouteTitle(routeTitle(pathname)), [pathname]);
}
