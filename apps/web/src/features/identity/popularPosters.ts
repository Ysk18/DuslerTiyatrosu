import type { Schemas } from '@solaris/api-types';
import { useApi } from '../discovery/data.ts';

/**
 * The poster paths of the most popular films (`GET /api/films` without a search lists them so).
 * Empty until they arrive, and when they cannot be read: the wall then keeps its coloured tiles.
 */
export function usePopularPosters(): string[] {
  const [films] = useApi<Schemas['FilmCardsDto']>('/api/films');
  if (films.status !== 'ok') return [];
  return films.data.films.flatMap((film) => film.poster_path ?? []);
}
