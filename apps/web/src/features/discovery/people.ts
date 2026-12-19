import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';

/** How long typing must pause before a search is sent. */
export const TYPING_PAUSE_MS = 250;

/** TMDB's department as the screens name it: `Directing` → Director, `Acting` → Actor. */
export function roleOf(person: Schemas['PersonCardDto']): string {
  switch (person.known_for_department) {
    case 'Directing':
      return 'Director';
    case 'Acting':
      return 'Actor';
    default:
      return person.known_for_department ?? '';
  }
}

export type Suggestions<T> =
  { status: 'idle' } | { status: 'loading' } | { status: 'ok'; data: T } | { status: 'error' };

/**
 * Runs `load(text)` once typing has paused, for the trimmed `text`; an empty text is `idle`.
 * A newer text cancels the older request.
 */
export function useTypedSearch<T>(
  text: string,
  load: (text: string, signal: AbortSignal) => Promise<T>,
): Suggestions<T> {
  const query = text.trim();
  const [result, setResult] = useState<{ query: string; state: Suggestions<T> } | null>(null);

  useEffect(() => {
    if (query === '') return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      load(query, controller.signal)
        .then((data) => setResult({ query, state: { status: 'ok', data } }))
        .catch(() => {
          if (!controller.signal.aborted) setResult({ query, state: { status: 'error' } });
        });
    }, TYPING_PAUSE_MS);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
    // `load` is a module function at every call site.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query]);

  if (query === '') return { status: 'idle' };
  return result?.query === query ? result.state : { status: 'loading' };
}

/** `GET /api/people?q=&role=director`: only people with a directing credit (BG-CAT-05). */
export function searchDirectors(text: string, signal: AbortSignal) {
  return api<Schemas['PersonCardDto'][]>(
    `/api/people?q=${encodeURIComponent(text)}&role=director`,
    { signal },
  );
}

/** `GET /api/people?q=&role=actor`: only people with an acting credit (BG-CAT-05). */
export function searchActors(text: string, signal: AbortSignal) {
  return api<Schemas['PersonCardDto'][]>(`/api/people?q=${encodeURIComponent(text)}&role=actor`, {
    signal,
  });
}

/** `GET /api/people?q=` (at most 20, best match first). */
export function searchPeople(text: string, signal: AbortSignal) {
  return api<Schemas['PersonCardDto'][]>(`/api/people?q=${encodeURIComponent(text)}`, { signal });
}
