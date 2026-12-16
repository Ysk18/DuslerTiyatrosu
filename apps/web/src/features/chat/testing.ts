import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';

/** One answer of the fake API; it may read the request body, and may wait (see `held`). */
export type Handler = (body: unknown) => Response | Promise<Response>;

/**
 * A fake API for the chat tests: `fetch` answers from `routes` by "METHOD /path?query" and
 * records each call with its JSON body. An unknown route answers `404`.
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
    /** The keys of the calls, in order. */
    keys: () => calls.map((call) => call.key),
    /** The JSON body of the last call to `key`. */
    bodyOf: (key: string) => calls.filter((call) => call.key === key).at(-1)?.body,
  };
}

export const json =
  (body: unknown, status = 200) =>
  () =>
    Response.json(body, { status });

export const noContent = () => () => new Response(null, { status: 204 });

/**
 * An answer that waits until `release()`: for requests that finish in a chosen order. The
 * answer itself comes from `answer`, for example `json(page)`.
 */
export function held(answer: Handler) {
  let release: () => void = () => {};
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  return {
    handler: async (body: unknown) => {
      await gate;
      return answer(body);
    },
    release: () => release(),
  };
}

export const failure =
  (status: number, code: string, message = code, headers: HeadersInit = {}) =>
  () =>
    Response.json({ error: { code, message } }, { status, headers });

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

export const ada: Schemas['ChatUser'] = { id: 'u-ada', username: 'ada', verified: false };
export const deniz: Schemas['ChatUser'] = { id: 'u-deniz', username: 'deniz', verified: true };
export const cem: Schemas['ChatUser'] = { id: 'u-cem', username: 'cem', verified: false };

export const filmClub: Schemas['MyRoomView'] = {
  id: 'r-club',
  kind: 'private',
  name: 'Slow Cinema Club',
  role: 'owner',
  members: 4,
  unread: 3,
  muted: false,
};

export const kadikoy: Schemas['MyRoomView'] = {
  id: 'r-kadikoy',
  kind: 'public',
  name: 'Kadıköy Thursday Screenings',
  role: 'member',
  members: 80,
  unread: 0,
  muted: false,
};

export const withDeniz: Schemas['MyRoomView'] = {
  id: 'r-deniz',
  kind: 'direct',
  name: null,
  other: deniz,
  role: 'member',
  members: 2,
  unread: 1,
  muted: false,
};

export const clubDetails: Schemas['RoomDetails'] = {
  id: 'r-club',
  kind: 'private',
  name: 'Slow Cinema Club',
  description: 'Long takes, Fridays at nine',
  role: 'owner',
  members: 4,
  muted: false,
};
