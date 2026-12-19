import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { paths } from './data.ts';

export type FilmState = Schemas['FilmStateDto'];

/**
 * The signed-in viewer's state of a film: current rating, watchlist, logged or not. `null` for
 * guests and while it is unknown (loading or failed), so no control claims a wrong state. It is
 * read again when `version` changes (after a log), and the old state stays until then. The
 * second value changes it here after a saved change.
 */
export function useFilmState(
  filmId: number,
  version: number,
): [FilmState | null, (change: Partial<FilmState>) => void] {
  const signedIn = useSession().status === 'authenticated';
  const [state, setState] = useState<FilmState | null>(null);

  useEffect(() => {
    if (!signedIn) return;
    const controller = new AbortController();
    api<FilmState>(paths.filmState(filmId), { signal: controller.signal })
      .then(setState)
      .catch(() => {
        // The rest of the film page works without it.
      });
    return () => controller.abort();
  }, [signedIn, filmId, version]);

  const change = useCallback(
    (part: Partial<FilmState>) => setState((old) => (old ? { ...old, ...part } : old)),
    [],
  );
  return [signedIn ? state : null, change];
}
