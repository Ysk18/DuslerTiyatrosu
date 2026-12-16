import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';

/** A fake answer with a status; `body` is sent as JSON (none for `204`). */
export interface Reply {
  status: number;
  body?: unknown;
}

export const reply = (status: number, body?: unknown): Reply => ({ status, body });

/** A fake image answer (`200` with `type` and some bytes), e.g. for a profile photo. */
export interface ImageReply {
  image: string;
}

export const imageReply = (type: string): ImageReply => ({ image: type });

/**
 * A fake API for the profile tests. Keys are paths for `GET` (`/api/profiles/deniz`) or
 * `METHOD path` for writes (`POST /api/diary`); values are JSON for `200` or a `reply(...)`.
 * Anything else answers `404 not_found`.
 */
export function stubApi(answers: Record<string, unknown>) {
  const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = typeof input === 'string' ? input : input.toString();
    const method = init?.method ?? 'GET';
    const key = method === 'GET' ? url : `${method} ${url}`;
    if (!(key in answers)) {
      return Response.json(
        { error: { code: 'not_found', message: 'Not found.' } },
        { status: 404 },
      );
    }
    const answer = answers[key];
    if (answer && typeof answer === 'object' && 'image' in answer) {
      const type = (answer as ImageReply).image;
      return new Response('image-bytes', { headers: { 'Content-Type': type } });
    }
    if (answer && typeof answer === 'object' && 'status' in answer) {
      const { status, body } = answer as Reply;
      return body === undefined ? new Response(null, { status }) : Response.json(body, { status });
    }
    return Response.json(answer);
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

/** The paths the fake API was asked for, in order (`METHOD path` for writes). */
export function requestedPaths(fetchMock: ReturnType<typeof stubApi>): string[] {
  return fetchMock.mock.calls.map(([input, init]) => {
    const url = typeof input === 'string' ? input : input.toString();
    const method = init?.method ?? 'GET';
    return method === 'GET' ? url : `${method} ${url}`;
  });
}

/** The JSON body sent with the first `METHOD path` request. */
export function sentBody(fetchMock: ReturnType<typeof stubApi>, key: string): unknown {
  const call = fetchMock.mock.calls.find(([input, init]) => {
    const url = typeof input === 'string' ? input : input.toString();
    return `${init?.method ?? 'GET'} ${url}` === key;
  });
  const body = call?.[1]?.body;
  return typeof body === 'string' ? JSON.parse(body) : undefined;
}

export function card(id: number, title: string, year: number | null = 2020) {
  return {
    id,
    title,
    release_year: year,
    poster_path: `/${id}.jpg`,
    directors: [],
    turkish_date: false,
  } satisfies Schemas['ProfileFilmCard'];
}

/** `GET /api/auth/me` for a signed-in user named `username`. */
export function me(username: string) {
  return {
    id: '0190e6c0-0000-7000-8000-000000000001',
    email: `${username}@solaris.test`,
    username,
    role: 'user',
    country: 'TR',
    created_at: '2026-11-01T00:00:00Z',
    google_linked: false,
    has_password: true,
    passkey_count: 0,
  } satisfies Schemas['Me'];
}
