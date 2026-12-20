import type { Schemas } from '@solaris/api-types';
import { fakeApi, type Handler, json } from '../../test/api.ts';

/** API answers for the social screens' tests, shaped like the DTOs in the contract. */

export const DENIZ = '0190e6c0-0000-7000-8000-0000000000d1';
export const MERT = '0190e6c0-0000-7000-8000-0000000000d2';
export const SELIN = '0190e6c0-0000-7000-8000-0000000000d3';
export const CLUB = '0190e6c0-0000-7000-8000-0000000000d4';

export const userCard = (
  id: string,
  username: string,
  verified = false,
  more: Partial<Schemas['UserCard']> = {},
): Schemas['UserCard'] => ({
  id,
  username,
  verified,
  ...more,
});

export const film = (id: number, title: string): Schemas['FilmCard'] => ({
  id,
  title,
  poster_path: null,
  release_year: 2023,
});

export const twinCard = (overrides: Partial<Schemas['TwinCard']> = {}): Schemas['TwinCard'] => ({
  user: userCard(DENIZ, 'deniz'),
  match_percent: 87,
  relation: 'none',
  shared_favorites: [film(666277, 'Past Lives'), film(976893, 'Perfect Days')],
  shared_favorites_count: 4,
  ...overrides,
});

export const twinList = (
  twins: Schemas['TwinCard'][] = [
    twinCard(),
    twinCard({
      user: userCard(CLUB, 'kadikoyfilmclub', true),
      match_percent: 81,
      relation: 'matched',
      shared_favorites: [],
      shared_favorites_count: 2,
    }),
    twinCard({
      user: userCard(MERT, 'mert'),
      match_percent: 79,
      relation: 'request_received',
      shared_favorites_count: 1,
    }),
  ],
): Schemas['TwinList'] => ({ status: 'ready', ratings_needed: 0, twins });

export const twinDetail = (
  overrides: Partial<Schemas['TwinDetail']> = {},
): Schemas['TwinDetail'] => ({
  user: userCard(DENIZ, 'deniz'),
  match_percent: 87,
  relation: 'none',
  shared_favorites: [film(666277, 'Past Lives'), film(976893, 'Perfect Days')],
  loved_unseen: [film(1001, 'Cure'), film(1002, 'Close-Up')],
  films_hidden: false,
  ...overrides,
});

const HOUR = 3_600_000;
export const hoursAgo = (hours: number) => new Date(Date.now() - hours * HOUR).toISOString();

export const requests = (
  overrides: Partial<Schemas['MatchRequests']> = {},
): Schemas['MatchRequests'] => ({
  received: [{ user: userCard(MERT, 'mert'), sent_at: hoursAgo(2) }],
  sent: [{ user: userCard(SELIN, 'selin'), sent_at: hoursAgo(72) }],
  ...overrides,
});

export const matches = (): Schemas['MatchList'] => ({
  matches: [{ user: userCard(CLUB, 'kadikoyfilmclub', true), matched_at: hoursAgo(30) }],
});

export const forYou = (ratings = 3): Schemas['RecommendedFilms'] => ({
  source: 'popular',
  reason: 'too_few_ratings',
  ratings,
  ratings_needed: 10 - ratings,
  films: [
    { id: 496243, title: 'Parasite', poster_path: null, release_year: 2019 },
    { id: 194, title: 'Amélie', poster_path: null, release_year: 2001 },
  ],
});

export const application = (
  overrides: Partial<Schemas['MyApplication']> = {},
): Schemas['MyApplication'] => ({
  id: '0190e6c0-0000-7000-8000-0000000000a1',
  account_type: 'film_club',
  description: 'We run weekly screenings and discussions in Kadıköy since 2017.',
  link: 'https://kadikoyfilmclub.org',
  status: 'pending',
  created_at: '2026-11-13T10:00:00Z',
  decided_at: null,
  rejection_reason: null,
  revocation_reason: null,
  revoked_at: null,
  ...overrides,
});

/** The calls the signed-in shell makes on every page, answered quietly. */
export const SHELL: Record<string, Handler> = {
  'GET /api/rooms/mine': json([]),
  'GET /api/notifications/unread': json({ unread: 0 }),
};

/** The server cannot be reached (`fetch` rejects, as when offline). */
export const offline = (): Handler => () => Promise.reject(new TypeError('Failed to fetch'));

export const socialApi = (routes: Record<string, Handler | Handler[]>) =>
  fakeApi({ ...SHELL, ...routes });
