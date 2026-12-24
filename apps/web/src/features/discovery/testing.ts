import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';
import { fakeApi, type Handler, json } from '../../test/api.ts';

/**
 * API answers for the discovery tests (ADR 0018: no real server). Inception (27205) by
 * Christopher Nolan (525) with Leonardo DiCaprio (6193), as in the seed.
 */
export const inception = (
  overrides: Partial<Schemas['FilmInfoDto']> = {},
  details: Partial<Schemas['FilmDetailsDto']> | null = {},
): Schemas['FilmPageDto'] => ({
  film: {
    id: 27205,
    title: 'Inception',
    original_title: 'Inception',
    genres: ['Action', 'Science Fiction'],
    directors: [{ id: 525, name: 'Christopher Nolan' }],
    poster_path: '/inception.jpg',
    release_year: 2010,
    runtime_minutes: 148,
    turkish_date: false,
    upcoming: false,
    ...overrides,
  },
  details:
    details === null
      ? null
      : {
          overview: 'A thief who steals corporate secrets through dream-sharing technology.',
          backdrop_path: '/backdrop.jpg',
          directors: [
            { id: 525, name: 'Christopher Nolan', character: null, profile_path: '/nolan.jpg' },
          ],
          cast: [
            {
              id: 6193,
              name: 'Leonardo DiCaprio',
              character: 'Cobb',
              profile_path: '/leo.jpg',
            },
            { id: 24045, name: 'Joseph Gordon-Levitt', character: 'Arthur', profile_path: null },
          ],
          platforms: [
            {
              key: 'netflix',
              name: 'Netflix',
              search_url: 'https://www.netflix.com/search?q=Inception',
              kinds: [],
            },
          ],
          ...details,
        },
});

export const reviews = (
  items: Schemas['FilmReviewDto'][] = [],
  overrides: Partial<Schemas['FilmReviewsDto']> = {},
): Schemas['FilmReviewsDto'] => ({
  reviews: items,
  rating_count: items.length,
  average_rating: items.length ? 4.25 : null,
  page: 1,
  has_more: false,
  rating_distribution: [],
  ...overrides,
});

export const review = (
  overrides: Partial<Schemas['FilmReviewDto']> = {},
): Schemas['FilmReviewDto'] => ({
  id: '0190e6c0-0000-7000-8000-0000000000r1',
  author_id: `u-${overrides.username ?? 'deniz'}`,
  username: 'deniz',
  verified: false,
  text: 'Quiet, patient and completely devastating in the last ten minutes.',
  spoiler: false,
  rating: 4,
  rewatch: false,
  watched_on: '2026-11-03',
  ...overrides,
});

export const nolan = (
  overrides: Partial<Schemas['PersonPageDto']> = {},
): Schemas['PersonPageDto'] => ({
  id: 525,
  name: 'Christopher Nolan',
  biography: 'British-American film director.',
  birthday: '1970-07-30',
  deathday: null,
  profile_path: '/nolan.jpg',
  directed: [
    card({ id: 157336, title: 'Interstellar', release_year: 2014 }),
    card({ id: 27205, title: 'Inception', release_year: 2010 }),
  ],
  acted: [{ film: card({ id: 27205, title: 'Inception', release_year: 2010 }), character: null }],
  ...overrides,
});

export function card(overrides: Partial<Schemas['FilmCardDto']> = {}): Schemas['FilmCardDto'] {
  return {
    id: 27205,
    title: 'Inception',
    original_title: 'Inception',
    genres: ['Science Fiction'],
    poster_path: null,
    release_year: 2010,
    directors: [],
    ...overrides,
  };
}

/** The calls a signed-in shell makes on every page, answered quietly. */
export const SHELL: Record<string, Handler> = {
  'GET /api/rooms/mine': json([]),
  'GET /api/notifications/unread': json({ unread: 0 }),
};

/** `fakeApi` with the shell's calls answered. */
export const discoveryApi = (routes: Record<string, Handler | Handler[]>) =>
  fakeApi({ ...SHELL, ...routes });

/** The window's scroll position, which jsdom does not keep: `at` scrolls, `y` reads. */
export function scrolledTo() {
  let top = 0;
  vi.stubGlobal('scrollTo', (_x: number, y: number) => {
    top = y;
  });
  vi.spyOn(window, 'scrollY', 'get').mockImplementation(() => top);
  return {
    at(y: number) {
      top = y;
      window.dispatchEvent(new Event('scroll'));
    },
    y: () => top,
  };
}
