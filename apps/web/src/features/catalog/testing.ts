import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';
import { forgetKept } from './kept.ts';

export function card(id: number, title: string, year: number, genres: string[] = []) {
  return {
    id,
    title,
    original_title: title,
    release_year: year,
    poster_path: null,
    genres,
    directors: [],
  } satisfies Schemas['FilmCardDto'];
}

export function person(id: number, name: string, department: string) {
  return {
    id,
    name,
    known_for_department: department,
    profile_path: null,
  } satisfies Schemas['PersonCardDto'];
}

export const GENRES: Schemas['GenreDto'][] = [
  { id: 18, name: 'Drama' },
  { id: 35, name: 'Comedy' },
  { id: 10749, name: 'Romance' },
];

/**
 * Answers `fetch` from a map of API paths (with their query strings): a `Response` as it is,
 * anything else as JSON. Any other path answers `404 not_found`. Returns the mock, whose calls are the requested paths.
 */
export function stubApi(answers: Record<string, unknown>) {
  forgetKept();
  const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
    const path = String(input);
    const answer = answers[path];
    if (answer instanceof Response) return answer.clone();
    if (path in answers) return Response.json(answer);
    return Response.json({ error: { code: 'not_found', message: 'Not found.' } }, { status: 404 });
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

/** The paths `fetch` was called with, in order. */
export function requested(fetchMock: ReturnType<typeof vi.fn>): string[] {
  return fetchMock.mock.calls.map(([input]) => String(input));
}
