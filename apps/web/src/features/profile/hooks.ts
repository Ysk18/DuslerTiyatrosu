import { useCallback, useEffect, useRef, useState } from 'react';
import { useLocation, useNavigationType, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useReducedMotion } from '../../design/index.ts';
import type { Schemas } from '@solaris/api-types';
import {
  endpoints,
  type Loaded,
  type Lobby,
  type SearchFilm,
  shownName,
  useResource,
  watchYears,
} from './data.ts';

/**
 * Searches films while typing (after 300 ms, two letters at least): `results` is `null` before
 * a search, `'failed'` when it could not load.
 */
export function useFilmSearch(query: string): {
  results: SearchFilm[] | null | 'failed';
  searching: boolean;
} {
  const [state, setState] = useState<{
    query: string;
    results: SearchFilm[] | 'failed';
  } | null>(null);
  const trimmed = query.trim();

  useEffect(() => {
    if (trimmed.length < 2) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      api<{ films: SearchFilm[] }>(endpoints.filmSearch(trimmed), { signal: controller.signal })
        .then((answer) => setState({ query: trimmed, results: answer.films.slice(0, 8) }))
        .catch(() => {
          if (!controller.signal.aborted) setState({ query: trimmed, results: 'failed' });
        });
    }, 300);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [trimmed]);

  if (trimmed.length < 2) return { results: null, searching: false };
  if (state?.query !== trimmed) return { results: null, searching: true };
  return { results: state.results, searching: false };
}

/**
 * "2023 · Celine Song": what a search result says under its title, the year and the first
 * director (BG-CAT-02), or the first genre when no director is known.
 */
export function resultLine(film: SearchFilm): string {
  return [film.release_year, film.directors[0]?.name ?? film.genres[0]].filter(Boolean).join(' · ');
}

/** The cinema's lobby, for its name in back links; `hidden` means the page is not found. */
export function useCinemaName(username: string): Loaded<string> {
  const [lobby] = useResource<Lobby>(endpoints.lobby(username));
  return lobby.status === 'ready' ? { status: 'ready', data: shownName(lobby.data) } : lobby;
}

/**
 * Plays the entering sequence (W-PROFILE-06.entering-a-cinema) on the first paint of a cinema,
 * not on back or forward, and never with reduced motion.
 */
export function useEntering(): boolean {
  const reduced = useReducedMotion();
  const type = useNavigationType();
  const location = useLocation();
  const [play] = useState(() => !reduced && (type !== 'POP' || location.key === 'default'));
  return play;
}

/**
 * A sort or filter kept in the address, so Back finds the page as it was left (WPR-021). The
 * `initial` value is left out of the address; anything not in `values` reads as `initial`.
 */
export function useAddressValue<T extends string>(
  key: string,
  values: readonly T[],
  initial: T,
): [T, (value: T) => void] {
  const [search, setSearch] = useSearchParams();
  const asked = search.get(key) as T | null;
  const value = asked !== null && values.includes(asked) ? asked : initial;
  return [
    value,
    (next) => {
      const params = new URLSearchParams(search);
      if (next === initial) params.delete(key);
      else params.set(key, next);
      setSearch(params, { replace: true });
    },
  ];
}

/**
 * For a control that goes away when it is used (a deleted row, an edit button): call the
 * returned function together with the state change, and the element `find` gives gets the focus
 * once the page is drawn anew, instead of the page's top (WPR-046).
 */
export function useFocusAfter(): (find: () => HTMLElement | null | undefined) => void {
  const wanted = useRef<(() => HTMLElement | null | undefined) | null>(null);
  useEffect(() => {
    const find = wanted.current;
    if (!find) return;
    wanted.current = null;
    find()?.focus();
  });
  return useCallback((find) => {
    wanted.current = find;
  }, []);
}

/** The diary's pages end at 100 (the API's limit). */
const LAST_PAGE = 100;

/**
 * This year back to the year of the oldest diary entry (WPR-033), read from the diary's last
 * page. A diary the viewer may not see, or one too long to reach its end, gives every year.
 * `null` asks nothing and gives this year.
 */
export function useDiaryYears(username: string | null): number[] {
  const [first] = useResource<Schemas['DiaryPageDto']>(
    username === null ? null : endpoints.diary(username, 1),
  );
  const newest = first.status === 'ready' ? first.data : null;
  const pages = newest?.has_more ? Math.ceil(newest.total / newest.entries.length) : 1;
  const reachable = pages > 1 && pages <= LAST_PAGE;
  const [last] = useResource<Schemas['DiaryPageDto']>(
    username !== null && reachable ? endpoints.diary(username, pages) : null,
  );
  const thisYear = new Date().getFullYear();
  if (username === null || first.status === 'loading') return [thisYear];
  if (reachable && last.status === 'loading') return [thisYear];
  const end = newest?.has_more ? (last.status === 'ready' ? last.data : null) : newest;
  if (!end) return watchYears(thisYear);
  const oldest = Number(end.entries.at(-1)?.watched_on.slice(0, 4) ?? thisYear);
  return watchYears(thisYear).filter((year) => year >= oldest);
}
