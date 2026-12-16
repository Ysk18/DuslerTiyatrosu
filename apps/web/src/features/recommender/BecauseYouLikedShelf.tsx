import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { useSession } from '../../api/session.ts';
import { Shelf } from './Shelf.tsx';
import { useApiData } from './useApiData.ts';

/**
 * Home's "People who liked X also liked" (W-HOME-01, FR-10.2): X is a film the user rated
 * highly, a different one each day, and the films are ones they have not watched. Signed-in
 * users only. Without such a film, or when the request fails, there is no shelf: the For you
 * shelf above already says when something is wrong.
 */
export default function BecauseYouLikedShelf() {
  const signedIn = useSession().status === 'authenticated';
  const [state] = useApiData<Schemas['BecauseYouLiked']>(
    '/api/recommendations/because-you-liked',
    signedIn,
  );
  if (!signedIn || state.status !== 'ready') return null;
  const { film, films } = state.data;
  if (!film || films.length === 0) return null;
  return (
    <Shelf
      title={`People who liked ${film.title} also liked`}
      heading={
        <>
          People who liked{' '}
          <Link
            to={`/film/${film.id}`}
            className="underline decoration-outline-strong decoration-2 underline-offset-4 hover:decoration-current focus-visible:outline-2 focus-visible:outline-accent-text"
          >
            {film.title}
          </Link>{' '}
          also liked
        </>
      }
      headingClass="lg:text-[28px]"
      testId="W-HOME-01.also-liked"
      films={films}
    />
  );
}
