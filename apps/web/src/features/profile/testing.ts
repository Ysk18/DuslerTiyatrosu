import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';

/** A fake API for the profile tests: each path answers with its JSON, anything else 404. */
export function stubApi(answers: Record<string, unknown>) {
  const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
    const url = typeof input === 'string' ? input : input.toString();
    if (url in answers) return Response.json(answers[url]);
    return Response.json({ error: { code: 'not_found', message: 'Not found.' } }, { status: 404 });
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

/** The paths the fake API was asked for, in order. */
export function requestedPaths(fetchMock: ReturnType<typeof stubApi>): string[] {
  return fetchMock.mock.calls.map(([input]) =>
    typeof input === 'string' ? input : input.toString(),
  );
}

export function card(id: number, title: string, year: number | null = 2020) {
  return {
    id,
    title,
    release_year: year,
    poster_path: `/${id}.jpg`,
  } satisfies Schemas['ProfileFilmCard'];
}
