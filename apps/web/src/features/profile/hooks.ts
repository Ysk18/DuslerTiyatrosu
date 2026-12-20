import { useEffect, useState } from 'react';
import { useLocation, useNavigationType } from 'react-router';
import { api } from '../../api/client.ts';
import { useReducedMotion } from '../../design/index.ts';
import {
  endpoints,
  type Loaded,
  type Lobby,
  type SearchFilm,
  shownName,
  useResource,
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
