import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';

export type FilmCard = Schemas['ProfileFilmCard'];

/** Paths of the profile routes (`crates/profile/src/http.rs`). */
export const paths = {
  lobby: (username: string) => `/api/profiles/${encodeURIComponent(username)}`,
  shelves: (username: string, page: number, sort: string, year: string) =>
    `/api/profiles/${encodeURIComponent(username)}/shelves?page=${page}&sort=${sort}` +
    (year ? `&year=${year}` : ''),
  diary: (username: string, page: number) =>
    `/api/profiles/${encodeURIComponent(username)}/diary?page=${page}`,
  watchlist: (username: string, page: number) =>
    `/api/profiles/${encodeURIComponent(username)}/watchlist?page=${page}`,
  lists: (username: string, page: number) =>
    `/api/profiles/${encodeURIComponent(username)}/lists?page=${page}`,
  list: (id: string, page: number) => `/api/lists/${encodeURIComponent(id)}?page=${page}`,
};

/**
 * What a read gave. `hidden`: the API answered `404`, which means "does not exist" and "you may
 * not see it" alike (FR-02.5): the screens never tell the two apart.
 */
export type Loaded<T> =
  | { status: 'loading' }
  | { status: 'hidden' }
  | { status: 'failed' }
  | { status: 'ready'; data: T };

function failure(error: unknown): Loaded<never> {
  return error instanceof ApiError && error.status === 404
    ? { status: 'hidden' }
    : { status: 'failed' };
}

/** TMDB poster in the size of a card tile; `null` without a stored poster. */
export function posterUrl(path: string | null | undefined): string | null {
  return path ? `https://image.tmdb.org/t/p/w185${path}` : null;
}

const loading: Loaded<never> = { status: 'loading' };

/**
 * GETs `path`, again when it changes or after `retry()`. Each answer is kept with the request it
 * belongs to, so a newer request shows "loading" without resetting state inside the effect.
 */
export function useResource<T>(path: string): [Loaded<T>, () => void] {
  const [attempt, setAttempt] = useState(0);
  const key = `${path}#${attempt}`;
  const [result, setResult] = useState<{ key: string; loaded: Loaded<T> } | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setResult({ key, loaded: { status: 'ready', data } }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setResult({ key, loaded: failure(error) });
      });
    return () => controller.abort();
  }, [path, key]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  return [result?.key === key ? result.loaded : loading, retry];
}

export interface Paged<T> {
  state: Loaded<{ items: T[]; hasMore: boolean }>;
  loadingMore: boolean;
  loadMore: () => void;
  retry: () => void;
}

interface PagedResult<T> {
  key: string;
  loaded: Loaded<{ items: T[]; hasMore: boolean }>;
  /** The last page read. */
  page: number;
}

/**
 * Reads a paged profile list: page 1 whenever `pathFor` gives a new first path, more on
 * `loadMore()`. Each page answer has `has_more` (30 items per page on the server).
 */
export function usePaged<P extends { has_more: boolean }, T>(
  pathFor: (page: number) => string,
  itemsOf: (page: P) => T[],
): Paged<T> {
  const [attempt, setAttempt] = useState(0);
  const firstPath = pathFor(1);
  const key = `${firstPath}#${attempt}`;
  const [result, setResult] = useState<PagedResult<T> | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  // The latest callbacks, so a new arrow function each render does not reload the list.
  const latest = useRef({ pathFor, itemsOf });
  useEffect(() => {
    latest.current = { pathFor, itemsOf };
  });

  useEffect(() => {
    const controller = new AbortController();
    api<P>(firstPath, { signal: controller.signal })
      .then((answer) =>
        setResult({
          key,
          page: 1,
          loaded: {
            status: 'ready',
            data: { items: latest.current.itemsOf(answer), hasMore: answer.has_more },
          },
        }),
      )
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setResult({ key, page: 1, loaded: failure(error) });
      });
    return () => controller.abort();
  }, [firstPath, key]);

  const current = result?.key === key ? result : null;

  const loadMore = useCallback(() => {
    if (!current || current.loaded.status !== 'ready' || !current.loaded.data.hasMore) return;
    if (loadingMore) return;
    const next = current.page + 1;
    setLoadingMore(true);
    api<P>(latest.current.pathFor(next))
      .then((answer) =>
        setResult((previous) =>
          previous?.key === key && previous.loaded.status === 'ready'
            ? {
                key,
                page: next,
                loaded: {
                  status: 'ready',
                  data: {
                    items: [...previous.loaded.data.items, ...latest.current.itemsOf(answer)],
                    hasMore: answer.has_more,
                  },
                },
              }
            : previous,
        ),
      )
      .catch(() => {
        // The loaded pages stay; the button stays too, so the user can try again.
      })
      .finally(() => setLoadingMore(false));
  }, [current, key, loadingMore]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  return { state: current ? current.loaded : loading, loadingMore, loadMore, retry };
}
