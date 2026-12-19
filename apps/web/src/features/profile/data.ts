import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { type Session, useSession } from '../../api/session.ts';

export type FilmCard = Schemas['ProfileFilmCard'];

/** Paths of the profile routes (`crates/profile/src/http.rs`). */
export const paths = {
  lobby: (username: string) => `/api/profiles/${encodeURIComponent(username)}`,
  shelves: (username: string, page: number, sort: string, year: string) =>
    `/api/profiles/${encodeURIComponent(username)}/shelves?page=${page}&sort=${sort}` +
    (year ? `&year=${year}` : ''),
  /** `month` (1–12) only counts together with `year`, as the API asks (FR-08.5). */
  diary: (username: string, page: number, year = '', month = 0) =>
    `/api/profiles/${encodeURIComponent(username)}/diary?page=${page}` +
    (year ? `&year=${year}` + (month ? `&month=${month}` : '') : ''),
  watchlist: (username: string, page: number) =>
    `/api/profiles/${encodeURIComponent(username)}/watchlist?page=${page}`,
  lists: (username: string, page: number) =>
    `/api/profiles/${encodeURIComponent(username)}/lists?page=${page}`,
  stats: (username: string, year: number) =>
    `/api/profiles/${encodeURIComponent(username)}/stats?year=${year}`,
  list: (id: string, page: number) => `/api/lists/${encodeURIComponent(id)}?page=${page}`,
  me: '/api/auth/me',
  filmSearch: (query: string) => `/api/films?q=${encodeURIComponent(query)}`,
  log: '/api/diary',
  entry: (id: string) => `/api/diary/${encodeURIComponent(id)}`,
  review: (entry: string) => `/api/diary/${encodeURIComponent(entry)}/review`,
  watchlistFilm: (film: number) => `/api/watchlist/${film}`,
  rating: (film: number) => `/api/ratings/${film}`,
  filmState: (film: number) => `/api/profiles/me/films/${film}`,
  favorites: '/api/profiles/me/favorites',
  photo: (username: string, version: string) =>
    `/api/profiles/${encodeURIComponent(username)}/photo?v=${encodeURIComponent(version)}`,
  myPhoto: '/api/profiles/me/photo',
  newList: '/api/lists',
  listEdit: (id: string) => `/api/lists/${encodeURIComponent(id)}`,
  listFilms: (id: string) => `/api/lists/${encodeURIComponent(id)}/films`,
  listFilm: (id: string, film: number) => `/api/lists/${encodeURIComponent(id)}/films/${film}`,
  listOrder: (id: string) => `/api/lists/${encodeURIComponent(id)}/order`,
  filmReviews: (film: number, page: number) => `/api/films/${film}/reviews?page=${page}`,
};

/**
 * The signed-in user, or `null` while signed out or not known yet. A cinema whose username is
 * theirs gets the owner's actions.
 *
 * The session store already holds the account from the login or refresh answer. A session
 * without one (unit tests sign in with a token only) asks `GET /api/auth/me`, and that answer
 * counts only for the session it was asked in: after a logout, or a login as someone else, the
 * old account never comes back.
 */
export function useMe(): Schemas['Me'] | null {
  const session = useSession();
  const known = session.status === 'authenticated' ? session.user : undefined;
  const needsFetch = session.status === 'authenticated' && known === undefined;
  const [fetched, setFetched] = useState<{ session: Session; me: Schemas['Me'] } | null>(null);

  useEffect(() => {
    if (!needsFetch) return;
    const controller = new AbortController();
    api<Schemas['Me']>(paths.me, { signal: controller.signal })
      .then((me) => setFetched({ session, me }))
      .catch(() => {
        // Without it the page stays read-only, as for a visitor.
      });
    return () => controller.abort();
  }, [needsFetch, session]);

  if (session.status !== 'authenticated') return null;
  if (known) return known;
  return fetched?.session === session ? fetched.me : null;
}

/**
 * What to show when a write failed: the server's reason for a refusal it explains (`422`,
 * `409`), else the design's generic error (`copy.md`).
 */
export function failureText(error: unknown, generic: string): string {
  if (error instanceof ApiError && (error.code === 'validation' || error.code === 'conflict')) {
    return error.message;
  }
  if (error instanceof ApiError && error.code === 'rate_limited') {
    return 'Too many changes at once. Wait a moment and try again.';
  }
  return generic;
}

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
 * The answer to show for request `key`: its own answer, or, while the same `path` is read
 * again after a change, the content shown so far (no flicker, nothing unmounts).
 */
function current<R extends { key: string; path: string; loaded: Loaded<unknown> }>(
  result: R | null,
  key: string,
  path: string,
): R['loaded'] | null {
  if (!result) return null;
  if (result.key === key) return result.loaded;
  return result.path === path && result.loaded.status === 'ready' ? result.loaded : null;
}

/**
 * GETs `path`, again when it changes or after `retry()`. Each answer is kept with the request it
 * belongs to, so a newer request shows "loading" without resetting state inside the effect.
 */
export function useResource<T>(path: string): [Loaded<T>, () => void] {
  const [attempt, setAttempt] = useState(0);
  const key = `${path}#${attempt}`;
  const [result, setResult] = useState<{ key: string; path: string; loaded: Loaded<T> } | null>(
    null,
  );

  useEffect(() => {
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setResult({ key, path, loaded: { status: 'ready', data } }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setResult({ key, path, loaded: failure(error) });
      });
    return () => controller.abort();
  }, [path, key]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  return [current(result, key, path) ?? loading, retry];
}

export interface Paged<T, P = unknown> {
  /** `first`: the whole answer for page 1, for what a page carries besides its items. */
  state: Loaded<{ items: T[]; hasMore: boolean; first: P }>;
  loadingMore: boolean;
  loadMore: () => void;
  retry: () => void;
}

interface PagedResult<T, P> {
  key: string;
  path: string;
  loaded: Loaded<{ items: T[]; hasMore: boolean; first: P }>;
  /** The last page read. */
  page: number;
}

/**
 * Reads a paged profile list: page 1 whenever `pathFor` gives a new first path, more on
 * `loadMore()`. Each page answer has `has_more` (30 items per page on the server). A new `version`
 * reads it again and keeps the old content until the answer arrives.
 */
export function usePaged<P extends { has_more: boolean }, T>(
  pathFor: (page: number) => string,
  itemsOf: (page: P) => T[],
  version = 0,
): Paged<T, P> {
  const [attempt, setAttempt] = useState(0);
  const firstPath = pathFor(1);
  const key = `${firstPath}#${attempt}#${version}`;
  const [result, setResult] = useState<PagedResult<T, P> | null>(null);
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
          path: firstPath,
          page: 1,
          loaded: {
            status: 'ready',
            data: {
              items: latest.current.itemsOf(answer),
              hasMore: answer.has_more,
              first: answer,
            },
          },
        }),
      )
      .catch((error: unknown) => {
        if (!controller.signal.aborted)
          setResult({ key, path: firstPath, page: 1, loaded: failure(error) });
      });
    return () => controller.abort();
  }, [firstPath, key]);

  const shown = current(result, key, firstPath);
  const latestPage = result?.key === key ? result : null;

  const loadMore = useCallback(() => {
    if (!latestPage || latestPage.loaded.status !== 'ready') return;
    if (!latestPage.loaded.data.hasMore || loadingMore) return;
    const next = latestPage.page + 1;
    setLoadingMore(true);
    api<P>(latest.current.pathFor(next))
      .then((answer) =>
        setResult((previous) =>
          previous?.key === key && previous.loaded.status === 'ready'
            ? {
                key,
                path: firstPath,
                page: next,
                loaded: {
                  status: 'ready',
                  data: {
                    items: [...previous.loaded.data.items, ...latest.current.itemsOf(answer)],
                    hasMore: answer.has_more,
                    first: previous.loaded.data.first,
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
  }, [latestPage, key, firstPath, loadingMore]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  return { state: shown ?? loading, loadingMore, loadMore, retry };
}

const dateFormat = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
});

/** `YYYY-MM-DD` as "2 Nov 2026"; the date has no time zone, so it is read as UTC. */
export function watchDate(day: string): string {
  return dateFormat.format(new Date(`${day}T00:00:00Z`));
}

export interface ToastMessage {
  text: string;
  id: number;
}

/** A short confirmation (`C-TOAST`) that hides itself after four seconds. */
export function useToast(): [ToastMessage | null, (text: string) => void] {
  const [toast, setToast] = useState<ToastMessage | null>(null);
  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), 4000);
    return () => clearTimeout(timer);
  }, [toast]);
  const show = useCallback((text: string) => setToast({ text, id: Date.now() }), []);
  return [toast, show];
}

/** Moves the item at `index` by `step` (-1 up, +1 down) and returns the new array. */
export function moved<T>(items: T[], index: number, step: -1 | 1): T[] {
  const target = index + step;
  if (target < 0 || target >= items.length) return items;
  const next = [...items];
  [next[index], next[target]] = [next[target], next[index]];
  return next;
}
