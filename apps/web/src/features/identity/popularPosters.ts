import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';

/** The answer, kept until the tab is reloaded or closed: the wall does not need a newer one. */
let known: string[] = [];
let asking: Promise<string[]> | null = null;

function ask(): Promise<string[]> {
  asking ??= api<Schemas['FilmCardsDto']>('/api/films')
    .then((answer) => (known = answer.films.flatMap((film) => film.poster_path ?? [])))
    // The wall keeps its coloured tiles; the next page with a wall asks again.
    .catch(() => [])
    .finally(() => (asking = null));
  return asking;
}

/** For tests: the next wall asks for its films again. */
export function forgetPopularPosters() {
  known = [];
  asking = null;
}

/**
 * The poster paths of the most popular films (`GET /api/films` without a search lists them so),
 * asked for once in a tab: each such request takes one of the few places for searches
 * (SEC-CAT-03). `shown`: the page has a wall in this layout; without one nothing is asked. Empty
 * until the films arrive, and when they cannot be read: the wall then keeps its coloured tiles.
 */
export function usePopularPosters(shown = true): string[] {
  const [posters, setPosters] = useState(known);
  const missing = shown && posters.length === 0;
  useEffect(() => {
    if (!missing) return;
    let left = false;
    void ask().then((paths) => {
      if (!left && paths.length > 0) setPosters(paths);
    });
    return () => {
      left = true;
    };
  }, [missing]);
  return posters;
}
