/**
 * Fake API answers of the profile area's tests (ADR 0018): a cinema, its shelves, lists,
 * diary and statistics. Each test adds or replaces the routes it is about.
 */
import type { Schemas } from '@solaris/api-types';
import { type Handler, json } from '../../test/api.ts';

export const DENIZ_ID = '0190e6c0-0000-7000-8000-0000000000d1';

export const film = (id: number, title: string, year = 2023): Schemas['ProfileFilmCard'] => ({
  id,
  title,
  release_year: year,
  poster_path: null,
  directors: [],
  turkish_date: false,
});

export const INCEPTION = film(27205, 'Inception', 2010);
export const INTERSTELLAR = film(157336, 'Interstellar', 2014);
export const PAST_LIVES = film(666277, 'Past Lives', 2023);
export const ARRIVAL = film(329865, 'Arrival', 2016);

export function lobby(overrides: Partial<Schemas['LobbyDto']> = {}): Schemas['LobbyDto'] {
  return {
    id: DENIZ_ID,
    username: 'deniz',
    display_name: 'Deniz Aydın',
    bio: 'Film club organiser in Ankara.',
    favorites: [PAST_LIVES, INCEPTION],
    photo_version: null,
    verified: false,
    sections: { diary: true, reviews: true, lists: true, watchlist: true, stats: true },
    ...overrides,
  };
}

const page = <K extends string, T>(key: K, items: T[], hasMore = false) =>
  ({ [key]: items, has_more: hasMore, page: 1 }) as { [P in K]: T[] } & {
    has_more: boolean;
    page: number;
  };

export const watched = (films = [PAST_LIVES, ARRIVAL]) =>
  page(
    'films',
    films.map((f) => ({ film: f, last_watched: '2026-11-13', rating: 4.5 })),
  );
export const watchlistPage = (films = [INTERSTELLAR]) => page('films', films);
export const listsPage = (lists: Schemas['ListSummaryDto'][] = [summary()]) => page('lists', lists);
export const diaryPage = (entries: Schemas['DiaryEntryDto'][] = [entry()]) =>
  page('entries', entries);

export function summary(overrides: Partial<Schemas['ListSummaryDto']> = {}) {
  return {
    id: '0190e6c0-0000-7000-8000-00000000a001',
    title: 'Slow cinema starter pack',
    description: null,
    film_count: 2,
    preview: [PAST_LIVES, ARRIVAL],
    ...overrides,
  } satisfies Schemas['ListSummaryDto'];
}

export function entry(overrides: Partial<Schemas['DiaryEntryDto']> = {}): Schemas['DiaryEntryDto'] {
  return {
    id: '0190e6c0-0000-7000-8000-00000000e001',
    film: ARRIVAL,
    rating: 4,
    rewatch: false,
    review: null,
    watched_on: '2026-11-13',
    ...overrides,
  };
}

export function stats(overrides: Partial<Schemas['YearStatsDto']> = {}): Schemas['YearStatsDto'] {
  return {
    year: new Date().getFullYear(),
    films: 12,
    viewings: 14,
    minutes_watched: 1500,
    viewings_without_runtime: 0,
    unrated_films: 1,
    per_month: Array.from({ length: 12 }, (_, index) => ({
      month: index + 1,
      viewings: index === 7 ? 5 : index < 11 ? 1 : 0,
    })),
    ratings: [
      { stars: 4, films: 6 },
      { stars: 3.5, films: 5 },
    ],
    genres: [
      { name: 'Drama', films: 8 },
      { name: 'Romance', films: 3 },
    ],
    directors: [{ id: 1, name: 'Celine Song', films: 2 }],
    ...overrides,
  };
}

/** Everything a cinema reads, for `username`, with `overrides` on top. */
export function cinemaRoutes(
  username: string,
  overrides: Record<string, Handler | Handler[]> = {},
  shown: Partial<Schemas['LobbyDto']> = {},
): Record<string, Handler | Handler[]> {
  const year = new Date().getFullYear();
  return {
    [`GET /api/profiles/${username}`]: json(lobby({ username, ...shown })),
    [`GET /api/profiles/${username}/watchlist?page=1`]: json(watchlistPage()),
    [`GET /api/profiles/${username}/shelves?page=1`]: json(watched()),
    [`GET /api/profiles/${username}/lists?page=1`]: json(listsPage()),
    [`GET /api/profiles/${username}/diary?page=1`]: json(diaryPage()),
    // The diary opens on the year of its newest entry (RR-043).
    [`GET /api/profiles/${username}/diary?page=1&year=2026`]: json(diaryPage()),
    [`GET /api/profiles/${username}/stats?year=2026`]: json(stats()),
    [`GET /api/profiles/${username}/stats?year=${year}`]: json(stats()),
    // A signed-in visitor reads the button from the relation route; none unless a test says so.
    [`GET /api/matches/relation/${shown.id ?? DENIZ_ID}`]: json({ relation: 'none' }),
    ...overrides,
  };
}

/** 41 characters without a space: the long-text render check. */
export const LONG_NAME = 'Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
