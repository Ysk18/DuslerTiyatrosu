import type { Schemas } from '@solaris/api-types';
import { fakeApi, type Handler, json } from '../../test/api.ts';

/**
 * API answers for the screenings tests (ADR 0018: no real server): the room "Slow Cinema Club"
 * where Ada (the signed-in user of `user()`) is a member, its nights and events.
 */
export const ROOM = '01900000-0000-7000-8000-00000000c001';
export const NIGHT = '01900000-0000-7000-8000-00000000c101';
export const EVENT = '01900000-0000-7000-8000-00000000c301';

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

/** An ISO time `hours` from now. */
export const inHours = (hours: number) => new Date(Date.now() + hours * HOUR).toISOString();
export const inDays = (days: number) => new Date(Date.now() + days * DAY).toISOString();

export const person = (username: string, id = `u-${username}`, verified = false) => ({
  id,
  username,
  verified,
});

export const ada = person('ada', 'u-ada');
export const deniz = person('deniz', 'u-deniz', true);
export const selin = person('selin', 'u-selin');

export const film = (
  id: number,
  title: string,
  overrides: Partial<Schemas['ScreeningFilm']> = {},
): Schemas['ScreeningFilm'] => ({
  id,
  title,
  original_title: title,
  poster_path: null,
  release_year: 2023,
  runtime_minutes: 124,
  directors: [],
  platforms: [],
  ...overrides,
});

export const perfectDays = film(976893, 'Perfect Days', { runtime_minutes: 124 });
export const cure = film(36095, 'Cure', { release_year: 1997, runtime_minutes: 111 });
export const closeUp = film(30017, 'Close-Up', { release_year: 1990 });

export const candidate = (
  f: Schemas['ScreeningFilm'],
  overrides: Partial<Schemas['Candidate']> = {},
): Schemas['Candidate'] => ({
  film: f,
  source: 'suggested',
  added_by: null,
  added_by_name: null,
  my_vote: null,
  ...overrides,
});

export function night(overrides: Partial<Schemas['MovieNight']> = {}): Schemas['MovieNight'] {
  return {
    id: NIGHT,
    room: ROOM,
    title: 'Sunday double feature?',
    created_by: deniz,
    created_by_name: 'deniz',
    starts_at: inDays(3),
    voting_deadline: inDays(2),
    ends_at: null,
    state: 'voting',
    time_changed: false,
    cancelled: null,
    participant_count: 3,
    participants: [deniz, ada, selin],
    finished_voters: 1,
    finished_voter_ids: [],
    candidates: [
      candidate(perfectDays),
      candidate(closeUp, { source: 'added', added_by: deniz, added_by_name: 'deniz' }),
      candidate(cure, { source: 'added', added_by: selin, added_by_name: 'selin' }),
    ],
    winner: null,
    me: { participant: true, can_manage: false, can_pick: false, can_report: true },
    ...overrides,
  };
}

export function event(overrides: Partial<Schemas['FilmEvent']> = {}): Schemas['FilmEvent'] {
  return {
    id: EVENT,
    room: ROOM,
    film: film(37180, 'Kairo', { release_year: 2001 }),
    created_by: deniz,
    created_by_name: 'deniz',
    starts_at: inDays(5),
    venue_name: 'Kadıköy Sineması, Hall 1',
    venue_address: 'Caferağa, Bahariye Cd. No: 23, Kadıköy, İstanbul',
    ticket_url: 'https://tickets.example/kairo',
    festival_url: 'https://festival.example/kairo',
    note: 'Restored 4K print, introduced by the restoration team.',
    changed: false,
    cancelled: null,
    going_count: 2,
    going: [deniz, selin],
    me: {
      going: false,
      has_ticket: false,
      can_manage: false,
      can_edit_texts: false,
      can_report: true,
    },
    ...overrides,
  };
}

export function room(overrides: Partial<Schemas['RoomDetails']> = {}): Schemas['RoomDetails'] {
  return {
    id: ROOM,
    kind: 'private',
    name: 'Slow Cinema Club',
    description: null,
    members: 24,
    role: 'member',
    muted: false,
    ...overrides,
  };
}

export const page = <T>(items: T[], hasMore = false, n = 1) => ({
  items,
  page: n,
  has_more: hasMore,
});

/** The film page answer the result screen asks for its platforms and director. */
export function filmPage(id = perfectDays.id, title = perfectDays.title) {
  return {
    film: {
      id,
      title,
      original_title: title,
      genres: ['Drama'],
      directors: [{ id: 2725, name: 'Wim Wenders' }],
      poster_path: null,
      release_year: 2023,
      runtime_minutes: 124,
    },
    details: {
      overview: 'A toilet cleaner in Tokyo.',
      backdrop_path: null,
      cast: [],
      platforms: [
        { key: 'mubi', name: 'MUBI', search_url: 'https://mubi.com/search?q=Perfect%20Days' },
      ],
    },
  };
}

export const NIGHT_GET = `GET /api/movie-nights/${NIGHT}`;
export const EVENT_GET = `GET /api/film-events/${EVENT}`;
export const ROOM_GET = `GET /api/rooms/${ROOM}`;

/** The fake API with the room answering, plus `routes`. */
export function screeningsApi(routes: Record<string, Handler | Handler[]> = {}) {
  return fakeApi({ [ROOM_GET]: json(room()), ...routes });
}

/** The answers the shared route table (`src/app/routes.test.tsx`) needs for room `r-1`. */
export function screeningsRoutes(): Record<string, Handler> {
  return {
    'GET /api/rooms/r-1': json(room({ id: 'r-1' })),
    // The room screen (chat) reads these too when the room is found.
    'GET /api/rooms/r-1/messages': json([]),
    'GET /api/rooms/r-1/members': json([]),
    'GET /api/rooms/r-1/movie-nights': json(page([night({ id: 'n-1', room: 'r-1' })])),
    'GET /api/rooms/r-1/film-events': json(page([event({ id: 'e-1', room: 'r-1' })])),
    'GET /api/movie-nights/n-1': json(night({ id: 'n-1', room: 'r-1' })),
    'GET /api/film-events/e-1': json(event({ id: 'e-1', room: 'r-1' })),
  };
}
