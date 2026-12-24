import { expect, test } from 'vitest';
import { paths } from './paths.ts';
import { routeTitle } from './routeTitle.ts';

// WID-015: these pages were all just "Solaris" in the browser tab.
test.each([
  [paths.home(), 'Home'],
  [paths.search('dune').split('?')[0], 'Search'],
  [paths.soon(), 'Coming soon'],
  [paths.cinema('ada'), '@ada'],
  [paths.twins(), 'Film twins'],
  [paths.twin('u-1'), 'Film twins'],
  [paths.chat(), 'Rooms'],
  [paths.room('r-1'), 'Rooms'],
  [paths.newRoom(), 'Create a room'],
  [paths.notifications(), 'Notifications'],
  [paths.newList(), 'New list'],
  [paths.list('l-1'), 'List'],
  [paths.night('n-1'), 'Movie Night'],
  ['/nope', null],
])('%s is named %s', (path, name) => {
  expect(routeTitle(path)).toBe(name);
});
