import { expect, test } from 'vitest';
import { sectionOf } from './section.ts';

test.each([
  ['/film/27205', 'search'],
  ['/person/525', 'search'],
  ['/movie-nights/n-1', 'rooms'],
  ['/film-events/e-1', 'rooms'],
  ['/coming-soon', 'home'],
  ['/settings/privacy', 'profile'],
  ['/lists/new', 'profile'],
  ['/lists/l-1/edit', 'profile'],
  // Anybody's list: its page says whose.
  ['/lists/l-1', null],
  ['/u/ada', 'profile'],
  ['/u/ada/watched', 'profile'],
  // Another cinema whose name starts like mine.
  ['/u/adam', null],
  ['/u/deniz', null],
  ['/search', null],
])('%s belongs to %s', (path, section) => {
  expect(sectionOf(path, '/u/ada')).toBe(section);
});
