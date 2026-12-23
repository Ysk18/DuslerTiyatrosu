import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { type Session, useSession } from '../../api/session.ts';
import { useRetryWhenOnline } from '../../design/index.ts';

export type FilmCard = Schemas['ProfileFilmCard'];
export type Lobby = Schemas['LobbyDto'];
export type DiaryEntry = Schemas['DiaryEntryDto'];
export type ListSummary = Schemas['ListSummaryDto'];
export type YearStats = Schemas['YearStatsDto'];
export type SearchFilm = Schemas['FilmCardDto'];
export type ShelfSort = 'watched' | 'rating' | 'release';
export type WatchlistSort = 'added' | 'release';

const part = encodeURIComponent;

/** Paths of the profile routes (`crates/profile/src/http.rs`) and the few others it reads. */
export const endpoints = {
  lobby: (username: string) => `/api/profiles/${part(username)}`,
  /** `sort`: `watched` (latest watch first, the default), `rating` or `release`. */
  shelves: (username: string, page: number, sort: ShelfSort = 'watched', year = '') =>
    `/api/profiles/${part(username)}/shelves?page=${page}` +
    (sort === 'watched' ? '' : `&sort=${sort}`) +
    (year ? `&year=${year}` : ''),
  /** `month` (1–12) only counts together with `year`, as the API asks (FR-08.5). */
  diary: (username: string, page: number, year = '', month = 0) =>
    `/api/profiles/${part(username)}/diary?page=${page}` +
    (year ? `&year=${year}` + (month ? `&month=${month}` : '') : ''),
  /** `sort=release`: soonest release first; `unreleased`: only films still to come (BG-PROF-05). */
  watchlist: (username: string, page: number, sort: WatchlistSort = 'added', unreleased = false) =>
    `/api/profiles/${part(username)}/watchlist?page=${page}` +
    (sort === 'added' ? '' : `&sort=${sort}`) +
    (unreleased ? '&unreleased=true' : ''),
  lists: (username: string, page: number) => `/api/profiles/${part(username)}/lists?page=${page}`,
  stats: (username: string, year: number) => `/api/profiles/${part(username)}/stats?year=${year}`,
  list: (id: string, page: number) => `/api/lists/${part(id)}?page=${page}`,
  me: '/api/auth/me',
  filmSearch: (query: string) => `/api/films?q=${part(query)}`,
  log: '/api/diary',
  entry: (id: string) => `/api/diary/${part(id)}`,
  /** Undo of a deleted entry, within 10 minutes (BG-PROF-14). */
  restore: (id: string) => `/api/diary/${part(id)}/restore`,
  /** The diary's twelve month counts of a year, at the diary's level (BG-PROF-13). */
  diaryMonths: (username: string, year: number) =>
    `/api/profiles/${part(username)}/diary/months?year=${year}`,
  review: (entry: string) => `/api/diary/${part(entry)}/review`,
  watchlistFilm: (film: number) => `/api/watchlist/${film}`,
  filmState: (film: number) => `/api/profiles/me/films/${film}`,
  favorites: '/api/profiles/me/favorites',
  about: '/api/profiles/me/about',
  photo: (username: string, version: string) =>
    `/api/profiles/${part(username)}/photo?v=${part(version)}`,
  myPhoto: '/api/profiles/me/photo',
  newList: '/api/lists',
  listEdit: (id: string) => `/api/lists/${part(id)}`,
  listFilms: (id: string) => `/api/lists/${part(id)}/films`,
  listFilm: (id: string, film: number) => `/api/lists/${part(id)}/films/${film}`,
  requests: '/api/matches/requests',
  relation: (userId: string) => `/api/matches/relation/${part(userId)}`,
  request: (userId: string) => `/api/matches/requests/${part(userId)}`,
  twin: (userId: string) => `/api/matches/twins/${part(userId)}`,
  conversations: '/api/conversations',
};

/**
 * The signed-in user, or `null` while signed out or not known yet. A cinema whose username is
 * theirs gets the owner's actions. A session without the account (unit tests sign in with a
 * token only) asks `GET /api/auth/me`; that answer counts only for the session it was asked in.
 */
export function useMe(): Schemas['Me'] | null {
  const session = useSession();
  const known = session.status === 'authenticated' ? session.user : undefined;
  const needsFetch = session.status === 'authenticated' && known === undefined;
  const [fetched, setFetched] = useState<{ session: Session; me: Schemas['Me'] } | null>(null);

  useEffect(() => {
    if (!needsFetch) return;
    const controller = new AbortController();
    api<Schemas['Me']>(endpoints.me, { signal: controller.signal })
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

/** A number as the design writes it: "1,284". */
export const grouped = (value: number) => value.toLocaleString('en-GB');

/** A count caption: "1 film", "12 films", "20+ films" (RR-040). */
export function countOf(count: number, hasMore: boolean, one: string, many = `${one}s`): string {
  return `${grouped(count)}${hasMore ? '+' : ''} ${count === 1 && !hasMore ? one : many}`;
}

/**
 * A count caption from a section's total (BG-PROF-03): "24 films". A total of 0 next to shown
 * items is not known yet (the contract placeholder), and so is a total smaller than what is
 * shown: then the caption counts the loaded items, "30+ films".
 */
export function totalCount(
  total: number | null | undefined,
  shown: number,
  hasMore: boolean,
  one: string,
  many = `${one}s`,
): string {
  if (typeof total === 'number' && total > 0 && total >= shown) {
    return `${grouped(total)} ${total === 1 ? one : many}`;
  }
  return countOf(shown, hasMore, one, many);
}

/** Today in Istanbul as `YYYY-MM-DD`: the day "Coming soon" is decided by (BG-PROF-04). */
export function todayInIstanbul(now = new Date()): string {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: 'Europe/Istanbul',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).format(now);
}

const shortDay = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  timeZone: 'UTC',
});

/**
 * A watchlist film's "Coming soon" label (BG-PROF-04, UI-161): its release date as "12 Dec"
 * and whether that is the worldwide date, or `null` for a released film or one without a date.
 */
export function comingSoon(
  film: Pick<FilmCard, 'release_date' | 'turkish_date'>,
  today = todayInIstanbul(),
): { day: string; full: string; worldwide: boolean } | null {
  const date = film.release_date;
  if (!date || !/^\d{4}-\d{2}-\d{2}$/.test(date) || date <= today) return null;
  return {
    day: shortDay.format(new Date(`${date}T00:00:00Z`)),
    full: watchDate(date),
    worldwide: !film.turkish_date,
  };
}

export const sameUser = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/**
 * What to show when a write failed: the server's reason for a refusal it explains (`422`,
 * `409`), else `generic` (the design's words, `copy.md`).
 */
export function failureText(error: unknown, generic: string): string {
  if (error instanceof ApiError && (error.code === 'validation' || error.code === 'conflict')) {
    return error.message;
  }
  return generic;
}

/** A `429`'s end as a `Date.now()` time, for a button's rate-limited state. */
export function rateLimitUntil(error: unknown): number | null {
  if (error instanceof ApiError && error.status === 429) {
    return Date.now() + (error.retryAfterSeconds ?? 30) * 1000;
  }
  return null;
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

const loading: Loaded<never> = { status: 'loading' };
const skipped: Loaded<never> = { status: 'hidden' };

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
 * GETs `path` (nothing for `null`, which reads as `hidden`), again when it changes or after
 * `reload()`. While the same path is read again the content shown so far stays (no flicker).
 */
export function useResource<T>(path: string | null): [Loaded<T>, () => void] {
  const [attempt, setAttempt] = useState(0);
  const key = `${path}#${attempt}`;
  const [result, setResult] = useState<{ key: string; path: string; loaded: Loaded<T> } | null>(
    null,
  );

  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setResult({ key, path, loaded: { status: 'ready', data } }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setResult({ key, path, loaded: failure(error) });
      });
    return () => controller.abort();
  }, [path, key]);

  const reload = useCallback(() => setAttempt((n) => n + 1), []);
  const shown = path === null ? skipped : (current(result, key, path) ?? loading);
  useRetryWhenOnline(shown.status === 'failed', reload);
  return [shown, reload];
}

export interface Paged<T, P = unknown> {
  /** `first`: the whole answer for page 1. */
  state: Loaded<{ items: T[]; hasMore: boolean; first: P }>;
  loadingMore: boolean;
  /** The last `loadMore` failed: the loaded pages stay, and the page says so (WPR-013). */
  moreFailed: boolean;
  loadMore: () => void;
  /** Starts again at page 1. */
  reload: () => void;
  /**
   * Reads the loaded pages again without going back to page 1: after a change that moves items
   * between pages. A failure keeps what is shown.
   */
  refresh: () => void;
  /** Changes the loaded items in place (an Undo, a removed row). */
  update: (change: (items: T[]) => T[]) => void;
}

interface PagedResult<T, P> {
  key: string;
  path: string;
  loaded: Loaded<{ items: T[]; hasMore: boolean; first: P }>;
  page: number;
}

/**
 * Reads a paged list: page 1 whenever `pathFor(1)` changes, more on `loadMore()` (30 items per
 * page on the server, `has_more` says whether there are more). `null` reads nothing.
 */
export function usePaged<P extends { has_more: boolean }, T>(
  pathFor: ((page: number) => string) | null,
  itemsOf: (page: P) => T[],
): Paged<T, P> {
  const [attempt, setAttempt] = useState(0);
  const firstPath = pathFor ? pathFor(1) : null;
  const key = `${firstPath}#${attempt}`;
  const [result, setResult] = useState<PagedResult<T, P> | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const [failedMore, setFailedMore] = useState<string | null>(null);
  const latest = useRef({ pathFor, itemsOf });
  // Only the newest `refresh` counts: an older answer may miss the last change.
  const refreshes = useRef(0);
  useEffect(() => {
    latest.current = { pathFor, itemsOf };
  });

  useEffect(() => {
    if (firstPath === null) return;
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

  const latestPage = result?.key === key ? result : null;

  const loadMore = useCallback(() => {
    const pathOf = latest.current.pathFor;
    if (!latestPage || latestPage.loaded.status !== 'ready' || !pathOf) return;
    if (!latestPage.loaded.data.hasMore || loadingMore) return;
    const next = latestPage.page + 1;
    setLoadingMore(true);
    setFailedMore(null);
    api<P>(pathOf(next))
      .then((answer) =>
        setResult((previous) =>
          previous?.key === key && previous.loaded.status === 'ready'
            ? {
                ...previous,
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
      .catch(() => setFailedMore(key))
      .finally(() => setLoadingMore(false));
  }, [latestPage, key, loadingMore]);

  const refresh = useCallback(() => {
    const pathOf = latest.current.pathFor;
    if (!latestPage || latestPage.loaded.status !== 'ready' || !pathOf) return;
    const pages = latestPage.page;
    refreshes.current += 1;
    const mine = refreshes.current;
    Promise.all(Array.from({ length: pages }, (_, index) => api<P>(pathOf(index + 1))))
      .then((answers) =>
        setResult((previous) =>
          mine === refreshes.current &&
          previous?.key === key &&
          previous.page === pages &&
          previous.loaded.status === 'ready'
            ? {
                ...previous,
                loaded: {
                  status: 'ready',
                  data: {
                    items: answers.flatMap((answer) => latest.current.itemsOf(answer)),
                    hasMore: answers[pages - 1].has_more,
                    first: answers[0],
                  },
                },
              }
            : previous,
        ),
      )
      .catch(() => {
        // The items shown stay.
      });
  }, [latestPage, key]);

  const update = useCallback(
    (change: (items: T[]) => T[]) =>
      setResult((previous) =>
        previous && previous.loaded.status === 'ready'
          ? {
              ...previous,
              loaded: {
                status: 'ready',
                data: { ...previous.loaded.data, items: change(previous.loaded.data.items) },
              },
            }
          : previous,
      ),
    [],
  );

  const reload = useCallback(() => setAttempt((n) => n + 1), []);
  const shown = firstPath === null ? skipped : (current(result, key, firstPath) ?? loading);
  useRetryWhenOnline(shown.status === 'failed', reload);
  return {
    state: shown,
    loadingMore,
    moreFailed: failedMore === key,
    loadMore,
    reload,
    refresh,
    update,
  };
}

const dayFormat = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
});
const longDayFormat = new Intl.DateTimeFormat('en-GB', {
  weekday: 'short',
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
});

const asDate = (day: string) => new Date(`${day}T00:00:00Z`);

/** `YYYY-MM-DD` as "2 Nov 2026"; the date has no time zone, so it is read as UTC. */
export function watchDate(day: string): string {
  return dayFormat.format(asDate(day));
}

/** `YYYY-MM-DD` as "Fri 13 Nov 2026". */
export function watchDay(day: string): string {
  return longDayFormat.format(asDate(day)).replace(',', '');
}

/** The weekday of `YYYY-MM-DD`, "FRI". */
export function weekday(day: string): string {
  return asDate(day).toLocaleDateString('en-GB', { weekday: 'short', timeZone: 'UTC' });
}

/** Today in the device's time zone as `YYYY-MM-DD`. */
export function today(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, '0');
  const day = String(now.getDate()).padStart(2, '0');
  return `${now.getFullYear()}-${month}-${day}`;
}

/** The first year the year pickers offer (diary, Watched, stats): one range everywhere (RR-044). */
export const FIRST_YEAR = 1990;

/** This year back to `FIRST_YEAR`, newest first: the years every year picker lists. */
export function watchYears(thisYear = new Date().getFullYear()): number[] {
  return Array.from({ length: thisYear - FIRST_YEAR + 1 }, (_, index) => thisYear - index);
}

export const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

export const sameFilms = (a: FilmCard[], b: FilmCard[]) =>
  a.length === b.length && a.every((film, index) => film.id === b[index].id);

/** Moves the item at `index` by `step` and returns the new array. */
export function moved<T>(items: T[], index: number, step: number): T[] {
  const target = index + step;
  if (target < 0 || target >= items.length || step === 0) return items;
  const next = [...items];
  const [item] = next.splice(index, 1);
  next.splice(target, 0, item);
  return next;
}

/** "4.5" for 4.5 and "4" for 4: how a rating is written next to its stars. */
export const ratingText = (rating: number) =>
  Number.isInteger(rating) ? String(rating) : rating.toFixed(1);

/** "4 stars", "3.5 stars", "1 star": the name of a rating. */
export const starsLabel = (rating: number) =>
  `${ratingText(rating)} ${rating === 1 ? 'star' : 'stars'}`;

/** A search result as a profile film card (a picked favorite, a logged or listed film). */
export const filmCardOf = (film: SearchFilm): FilmCard => ({
  id: film.id,
  title: film.title,
  release_year: film.release_year ?? null,
  poster_path: film.poster_path ?? null,
  directors: film.directors,
  turkish_date: false,
});

/** A film as `PosterCard` takes it. */
export const toPoster = (film: FilmCard | SearchFilm) => ({
  id: film.id,
  title: film.title,
  year: film.release_year ?? null,
  poster_path: film.poster_path ?? null,
});

/** The name a cinema shows: the display name, else the username. */
export const shownName = (lobby: Pick<Lobby, 'display_name' | 'username'>) =>
  lobby.display_name?.trim() || lobby.username;

/** "Ece's cinema" (the back link of the list and shelf pages). */
export const cinemaOf = (name: string) => `${name}’s cinema`;
