import type { Schemas } from '@solaris/api-types';
import Icon from '../../design/Icon.tsx';
import { useSession } from '../../api/session.ts';
import { Shelf } from './Shelf.tsx';
import { useApiData } from './useApiData.ts';

/** The shelf's test id, the same for both titles, as in the app (M-HOME-01.for-you). */
const SHELF = 'W-HOME-01.for-you';

const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

/**
 * The "For you" shelf of Home (W-HOME-01, FR-10.1, UC-10.1): films the user has not watched,
 * best first, each with their own predicted rating, "based on" their rating count. With too few
 * ratings it is "Popular on Solaris" and says how many more films to rate; while the engine
 * cannot answer it is popular films without the hint (FR-10.4). Signed-in users only; an empty
 * list shows no shelf.
 */
export default function ForYouShelf() {
  const signedIn = useSession().status === 'authenticated';
  const [state] = useApiData<Schemas['RecommendedFilms']>('/api/recommendations/for-you', signedIn);
  if (!signedIn || state.status === 'loading') return null;
  if (state.status === 'failed') {
    return (
      <p className="text-sm text-secondary">Something went wrong. Please try again in a moment.</p>
    );
  }
  const list = state.data;
  if (list.films.length === 0) return null;
  if (list.source === 'personal') {
    return (
      <Shelf
        title="For you"
        headingClass="lg:text-[28px]"
        testId={SHELF}
        chip={`Based on ${plural(list.ratings, 'rating', 'ratings')}`}
        films={list.films}
      />
    );
  }
  return (
    <Shelf
      title="Popular on Solaris"
      headingClass="lg:text-[28px]"
      testId={SHELF}
      films={list.films}
    >
      {list.reason === 'too_few_ratings' && (
        <p
          data-testid={`${SHELF}.hint`}
          className="flex items-center gap-2.5 rounded-m bg-surface-2 px-3 py-2.5 text-[13px] leading-[18px] text-secondary"
        >
          <Icon name="stars_2" className="size-6 text-warning-text" />
          {list.ratings_needed > 0
            ? `Rate ${plural(list.ratings_needed, 'more film', 'more films')} and this becomes For you.`
            : 'Rate a few more films and this becomes For you.'}
        </p>
      )}
    </Shelf>
  );
}
