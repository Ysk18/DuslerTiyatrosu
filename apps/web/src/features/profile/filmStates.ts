import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';

export type FilmStateItem = Schemas['FilmStateItemDto'];

/** At most this many ids in one `GET /api/profiles/me/films?ids=` (BG-PROF-09). */
const BATCH = 100;

/** `GET /api/profiles/me/films?ids=1,2,3`: the caller's state of many films. */
export const filmStatesPath = (ids: number[]) => `/api/profiles/me/films?ids=${ids.join(',')}`;

/**
 * The signed-in member's state of each shown film (BG-PROF-09): watched, "Watched 2×", my
 * rating and the watchlist bookmark, read in batches of 100 for the ids not asked yet. A guest
 * (`member` null) asks nothing. A failed batch is asked again when the ids change; until an
 * answer the film has no state (`undefined`), and the screens draw it unmarked. `set` changes
 * one film after an action on this screen (a bookmark).
 */
export function useFilmStates(member: string | null, ids: number[]) {
  // Kept with the member they belong to: another member's answers are never shown.
  const [states, setStates] = useState<{
    member: string | null;
    items: Record<number, FilmStateItem>;
  }>({ member, items: {} });
  const asked = useRef(new Set<number>());
  // Answers for an earlier member (after a log out or a log in) are dropped.
  const generation = useRef(0);
  const key = ids.join(',');

  useEffect(() => {
    generation.current += 1;
    asked.current = new Set();
  }, [member]);

  useEffect(() => {
    if (!member) return;
    const missing = [...new Set(key.split(',').filter(Boolean).map(Number))].filter(
      (id) => !asked.current.has(id),
    );
    const current = generation.current;
    for (let start = 0; start < missing.length; start += BATCH) {
      const batch = missing.slice(start, start + BATCH);
      for (const id of batch) asked.current.add(id);
      api<Schemas['FilmStatesDto']>(filmStatesPath(batch))
        .then((answer) => {
          if (generation.current !== current) return;
          setStates((now) => {
            const items = now.member === member ? { ...now.items } : {};
            for (const item of answer.films) items[item.film_id] = item;
            return { member, items };
          });
        })
        .catch(() => {
          if (generation.current === current) for (const id of batch) asked.current.delete(id);
        });
    }
  }, [member, key]);

  const set = useCallback(
    (id: number, change: Partial<FilmStateItem>) =>
      setStates((now) => {
        const items = now.member === member ? now.items : {};
        return {
          member,
          items: {
            ...items,
            [id]: {
              ...(items[id] ?? { film_id: id, on_watchlist: false, viewings: 0, watched: false }),
              ...change,
            },
          },
        };
      }),
    [member],
  );

  return {
    get: (id: number): FilmStateItem | undefined =>
      states.member === member ? states.items[id] : undefined,
    set,
  };
}

export type FilmStates = ReturnType<typeof useFilmStates>;

/** "Watched 2×" for a rewatched film, "Watched" for one viewing or a rating only. */
export function watchedLabel(state: FilmStateItem | undefined): string | null {
  if (!state?.watched) return null;
  return state.viewings > 1 ? `Watched ${state.viewings}×` : 'Watched';
}
