import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';
import { useKept } from '../../../app/kept.ts';
import { type FilmCards, filmsPath, type SearchQuery } from './query.ts';

type Card = Schemas['FilmCardDto'];

export type FilmPages =
  | { status: 'idle' }
  | { status: 'loading' }
  | { status: 'error' }
  | {
      status: 'ok';
      films: Card[];
      /** Films of the whole query (BG-CAT-03); `0` until the server counts them. */
      total: number;
      page: number;
      hasMore: boolean;
      more: 'idle' | 'loading' | 'failed';
    };

/**
 * The films of a query, page by page: the first page on a new query, the next on `loadMore`.
 * A failed next page keeps what is shown (`more: 'failed'`). `enabled: false` is `idle`. Back
 * shows every page that was loaded, without asking again.
 */
export function useFilmPages(
  query: SearchQuery,
  enabled: boolean,
): { state: FilmPages; loadMore: () => void; retry: () => void } {
  const first = enabled ? filmsPath(query, 1) : null;
  const { read, keep } = useKept();
  const [attempt, setAttempt] = useState(0);
  const key = `${first}#${attempt}`;
  const [result, setResult] = useState<{ key: string; state: FilmPages } | null>(null);
  const answered = result?.key === key;
  const kept = first !== null && !answered ? read<FilmPages>(first) : undefined;
  if (kept) setResult({ key, state: kept });

  useEffect(() => {
    if (first === null || answered) return;
    const controller = new AbortController();
    api<FilmCards>(first, { signal: controller.signal })
      .then((page) =>
        setResult({
          key,
          state: {
            status: 'ok',
            films: page.films,
            total: page.total,
            page: page.page,
            hasMore: page.has_more,
            more: 'idle',
          },
        }),
      )
      .catch(() => {
        if (!controller.signal.aborted) setResult({ key, state: { status: 'error' } });
      });
    return () => controller.abort();
  }, [first, key, answered]);

  useEffect(() => {
    if (first !== null && result?.key === key && result.state.status === 'ok') {
      // A next page still on its way is asked again.
      keep(first, { ...result.state, more: 'idle' });
    }
  }, [first, key, result, keep]);

  const state: FilmPages =
    first === null ? { status: 'idle' } : answered ? result.state : { status: 'loading' };

  function loadMore() {
    if (state.status !== 'ok' || state.more === 'loading' || !state.hasMore) return;
    const shown = state;
    setResult({ key, state: { ...shown, more: 'loading' } });
    api<FilmCards>(filmsPath(query, shown.page + 1))
      .then((page) => {
        const known = new Set(shown.films.map((film) => film.id));
        setResult((now) =>
          now?.key === key
            ? {
                key,
                state: {
                  status: 'ok',
                  films: [...shown.films, ...page.films.filter((film) => !known.has(film.id))],
                  total: page.total,
                  page: page.page,
                  hasMore: page.has_more,
                  more: 'idle',
                },
              }
            : now,
        );
      })
      .catch(() =>
        setResult((now) => (now?.key === key ? { key, state: { ...shown, more: 'failed' } } : now)),
      );
  }

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  return { state, loadMore, retry };
}
