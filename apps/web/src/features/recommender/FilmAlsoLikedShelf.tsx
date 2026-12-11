import type { Schemas } from '@solaris/api-types';
import { Shelf } from './Shelf.tsx';
import { useApiData } from './useApiData.ts';

/**
 * The film page's "People who liked this also liked" (W-FILM-01, FR-10.2): films that people
 * who rated this one highly also rated highly, the same list for every visitor, so it needs no
 * login. Each tile opens its film page. While loading, without films or when the request fails
 * there is no shelf: the rest of the film page does not depend on it.
 */
export default function FilmAlsoLikedShelf({ filmId }: { filmId: number }) {
  const [state] = useApiData<Schemas['AlsoLikedFilms']>(
    `/api/recommendations/films/${filmId}/also-liked`,
    true,
  );
  if (state.status !== 'ready' || state.data.films.length === 0) return null;
  return (
    <div className="mt-10">
      <Shelf
        title="People who liked this also liked"
        films={state.data.films}
        testId="W-FILM-01.also-liked"
        linked
      />
    </div>
  );
}
