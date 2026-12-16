import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';

/** The ticket request of the live connection (`api/live.ts`), which the pages open (J3). */
export const TICKET = 'POST /api/auth/ws-ticket';

/** A ticket for the live connection, for tests that play the server with `fakeSockets()`. */
export const ticket = () => () => Response.json({ ticket: 't-live', expires_in: 30 });

/** One answer of the fake API; it may read the request body. */
type Handler = (body: unknown) => Response | Promise<Response>;

/**
 * A fake API for the screenings tests: `fetch` answers from `routes` by "METHOD /path?query"
 * and records each call with its JSON body. An unknown route answers `404`.
 */
export function fakeApi(routes: Record<string, Handler>) {
  const calls: { key: string; body: unknown }[] = [];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      const body: unknown = typeof init.body === 'string' ? JSON.parse(init.body) : undefined;
      calls.push({ key, body });
      const route = routes[key];
      return route ? route(body) : new Response('no such route in the test', { status: 404 });
    }),
  );
  return {
    calls,
    /** The keys of the calls, in order, without the live connection's ticket requests. */
    keys: () => calls.map((call) => call.key).filter((key) => key !== TICKET),
    /** The JSON body of the last call to `key`. */
    bodyOf: (key: string) => calls.filter((call) => call.key === key).at(-1)?.body,
  };
}

export const json =
  (body: unknown, status = 200) =>
  () =>
    Response.json(body, { status });

export const noContent = () => () => new Response(null, { status: 204 });

export const failure =
  (status: number, code: string, message = code, headers: HeadersInit = {}) =>
  () =>
    Response.json({ error: { code, message } }, { status, headers });

/** Answers `first` once, then `then` for every later call. */
export function sequence(first: Handler, then: Handler): Handler {
  let used = false;
  return (body) => {
    if (used) return then(body);
    used = true;
    return first(body);
  };
}

/** Answers `bodies` in turn, then the last one again; `served()` says how often it was called. */
export function inTurn(...bodies: unknown[]) {
  let served = 0;
  const handler: Handler = () => Response.json(bodies[Math.min(served++, bodies.length - 1)]);
  return Object.assign(handler, { served: () => served });
}

export const me: Schemas['Me'] = {
  id: 'u-ada',
  email: 'ada@solaris.test',
  username: 'ada',
  role: 'user',
  has_password: true,
  google_linked: false,
  passkey_count: 0,
  country: 'TR',
  created_at: '2026-11-01T10:00:00Z',
};

export const ada: Schemas['ScreeningUser'] = { id: 'u-ada', username: 'ada', verified: false };
export const deniz: Schemas['ScreeningUser'] = { id: 'u-deniz', username: 'deniz', verified: true };
export const cem: Schemas['ScreeningUser'] = { id: 'u-cem', username: 'cem', verified: false };

export const winterSleep: Schemas['ScreeningFilm'] = {
  id: 265177,
  title: 'Winter Sleep',
  original_title: 'Kış Uykusu',
  release_year: 2014,
  runtime_minutes: 196,
  poster_path: '/winter.jpg',
  directors: [],
  platforms: [],
};

export const fallenLeaves: Schemas['ScreeningFilm'] = {
  id: 986280,
  title: 'Fallen Leaves',
  original_title: 'Kuolleet lehdet',
  release_year: 2023,
  runtime_minutes: 81,
  poster_path: '/leaves.jpg',
  directors: [],
  platforms: [],
};

export const perfectDays: Schemas['ScreeningFilm'] = {
  id: 976893,
  title: 'Perfect Days',
  original_title: 'Perfect Days',
  release_year: 2023,
  runtime_minutes: null,
  poster_path: null,
  directors: [],
  platforms: [],
};

/** Ada's Movie Night in Slow Cinema Club while voting is open; Ada and Deniz take part. */
export const votingNight: Schemas['MovieNight'] = {
  id: 'n-friday',
  room: 'r-club',
  title: 'Friday sci-fi',
  created_by: ada,
  created_by_name: 'ada',
  starts_at: '2026-12-04T18:00:00Z',
  voting_deadline: '2026-12-03T20:00:00Z',
  state: 'voting',
  winner: null,
  ends_at: null,
  time_changed: false,
  cancelled: null,
  participant_count: 3,
  participants: [ada, deniz],
  finished_voters: 1,
  finished_voter_ids: [deniz.id],
  me: { participant: true, can_manage: true, can_pick: false, can_report: false },
  candidates: [
    {
      film: winterSleep,
      source: 'added',
      added_by: deniz,
      added_by_name: 'deniz',
      my_vote: true,
    },
    {
      film: fallenLeaves,
      source: 'suggested',
      added_by: null,
      added_by_name: null,
      my_vote: null,
    },
  ],
};

export const scheduledNight: Schemas['MovieNight'] = {
  ...votingNight,
  state: 'scheduled',
  winner: fallenLeaves,
  ends_at: '2026-12-04T19:21:00Z',
  finished_voters: 3,
};

export const awaitingPickNight: Schemas['MovieNight'] = {
  ...votingNight,
  state: 'awaiting_pick',
  me: { participant: true, can_manage: true, can_pick: true, can_report: false },
  candidates: votingNight.candidates.map((candidate) => ({ ...candidate, my_vote: false })),
};

export const fallenLeavesPage: Schemas['FilmPageDto'] = {
  film: {
    id: fallenLeaves.id,
    title: fallenLeaves.title,
    original_title: fallenLeaves.original_title,
    release_year: 2023,
    runtime_minutes: 81,
    poster_path: '/leaves.jpg',
    genres: ['Drama'],
    directors: [],
    release_date: '2023-09-15',
    turkish_date: false,
    upcoming: false,
  },
  details: {
    overview: 'Two lonely people meet in Helsinki.',
    backdrop_path: null,
    cast: [],
    platforms: [
      {
        key: 'netflix',
        name: 'Netflix',
        kinds: ['stream'],
        search_url: 'https://www.netflix.com/search?q=Fallen',
      },
    ],
  },
};

/** A Film Event in Slow Cinema Club that Ada created; Ada goes with a ticket. */
export const festivalEvent: Schemas['FilmEvent'] = {
  id: 'e-atlas',
  room: 'r-club',
  film: winterSleep,
  created_by: ada,
  created_by_name: 'ada',
  starts_at: '2026-12-12T17:30:00Z',
  venue_name: 'Atlas 1948',
  venue_address: 'İstiklal Cd. 131, Beyoğlu',
  festival_url: 'https://film.iksv.org/en',
  ticket_url: 'https://biletinial.com/atlas',
  note: 'Meet at the entrance.',
  changed: false,
  cancelled: null,
  going_count: 3,
  going: [ada, deniz],
  me: { going: true, has_ticket: true, can_manage: true, can_report: false },
};

export const filmSearch: Schemas['FilmCardsDto'] = {
  page: 1,
  has_more: false,
  total: 1,
  films: [
    {
      id: perfectDays.id,
      title: 'Perfect Days',
      original_title: 'Perfect Days',
      release_year: 2023,
      poster_path: null,
      genres: ['Drama'],
      directors: [],
    },
  ],
};
