import type { Schemas } from '@solaris/api-types';
import { useSession } from '../../api/session.ts';
import { Poster } from './parts.tsx';
import { useApiData } from './useApiData.ts';

/**
 * The "For you" shelf of Home (W-HOME-01, FR-10.1, UC-10.1): films the user has not watched, best
 * first. With too few ratings it is "Popular on Solaris" with a hint to rate more, and while the
 * engine cannot answer it is popular films without the hint (FR-10.4,
 * W-HOME-01.few-ratings-1280). Signed-in users only; an empty list shows no shelf.
 */
export default function ForYouShelf() {
  const signedIn = useSession().status === 'authenticated';
  const [state] = useApiData<Schemas['RecommendedFilms']>('/api/recommendations/for-you', signedIn);
  if (!signedIn || state.status === 'loading') return null;
  if (state.status === 'failed') {
    return <p className="text-neutral-400">Something went wrong. Please try again in a moment.</p>;
  }
  const list = state.data;
  if (list.films.length === 0) return null;
  const personal = list.source === 'personal';
  return (
    <section aria-labelledby="for-you-title" className="flex w-full flex-col gap-3">
      <div className="flex items-baseline gap-3">
        <h2 id="for-you-title" className="text-2xl font-bold">
          {personal ? 'For you' : 'Popular on Solaris'}
        </h2>
        {personal && <span className="text-sm text-neutral-400">Not watched yet</span>}
      </div>
      {list.reason === 'too_few_ratings' && (
        <p className="text-sm text-neutral-300">Rate a few more films and this becomes For you.</p>
      )}
      <ul className="flex gap-3 overflow-x-auto pb-2">
        {list.films.map((film) => (
          <li key={film.id} className="flex w-28 shrink-0 flex-col gap-1">
            <Poster film={film} width="w-28" />
            <span className="truncate text-sm" aria-hidden="true">
              {film.title}
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
