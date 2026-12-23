import type { Schemas } from '@solaris/api-types';
import { useParams } from 'react-router';
import { paths } from '../../../app/paths.ts';
import {
  EmptyState,
  ErrorState,
  NotFound,
  PosterCard,
  PosterSkeleton,
} from '../../../design/index.ts';
import {
  cinemaOf,
  totalCount,
  endpoints,
  type ShelfSort,
  toPoster,
  usePaged,
  watchYears,
} from '../data.ts';
import { useAddressValue, useCinemaName, useDiaryYears } from '../hooks.ts';
import { LoadMore, PageHead, PillSelect } from '../parts.tsx';

const SORTS: ShelfSort[] = ['watched', 'rating', 'release'];

type ShelvesPage = Schemas['ShelvesPageDto'];

const GRID =
  'grid grid-cols-3 gap-x-4 gap-y-6 tablet:grid-cols-4 laptop-compact:grid-cols-5 laptop:grid-cols-6 wide:grid-cols-8';

/**
 * W-PROFILE-04 · the Watched shelf as a grid: every film the user logged, with their current
 * rating, sorted by date watched, rating or release, filtered by the year watched. Both are in
 * the address, so Back from a film finds the shelf as it was (WPR-021).
 */
export default function WatchedPage() {
  const { username = '' } = useParams();
  const name = useCinemaName(username);
  const thisYear = new Date().getFullYear();
  const [sort, setSort] = useAddressValue<ShelfSort>('sort', SORTS, 'watched');
  const [year, setYear] = useAddressValue('year', watchYears(thisYear).map(String), '');
  const years = useDiaryYears(username);
  const shelf = usePaged<ShelvesPage, Schemas['ShelfFilmDto']>(
    (page) => endpoints.shelves(username, page, sort, year),
    (page) => page.films,
  );

  if (name.status === 'hidden' || shelf.state.status === 'hidden') return <NotFound />;
  const owner = name.status === 'ready' ? name.data : username;

  return (
    <div data-testid="W-PROFILE-04" className="flex flex-col gap-6">
      <PageHead
        back={{ to: paths.cinema(username), label: cinemaOf(owner) }}
        title="Watched"
        caption={
          shelf.state.status === 'ready'
            ? totalCount(
                shelf.state.data.first.total,
                shelf.state.data.items.length,
                shelf.state.data.hasMore,
                'film',
              )
            : null
        }
        actions={
          <>
            <PillSelect
              id="watched-page-sort"
              label="Sort"
              icon="sort"
              value={sort}
              onChange={(value) => setSort(value as ShelfSort)}
              options={[
                { value: 'watched', label: 'Date watched' },
                { value: 'rating', label: 'Rating' },
                { value: 'release', label: 'Release year' },
              ]}
            />
            <PillSelect
              id="watched-page-year"
              label="Watched in"
              icon="calendar_today"
              value={year}
              onChange={setYear}
              options={[
                { value: '', label: 'Any year' },
                ...[...new Set([...years, ...(year ? [Number(year)] : [])])].map((y) => ({
                  value: String(y),
                  label: `Watched in ${y}`,
                })),
              ]}
            />
          </>
        }
      />
      {shelf.state.status === 'loading' && (
        <div className={GRID} aria-busy="true">
          {Array.from({ length: 12 }, (_, index) => (
            <PosterSkeleton key={index} size="grid" />
          ))}
        </div>
      )}
      {shelf.state.status === 'failed' && (
        <ErrorState
          title="Couldn’t load this shelf"
          text="Check your connection and try again."
          onRetry={shelf.reload}
        />
      )}
      {shelf.state.status === 'ready' &&
        (shelf.state.data.items.length === 0 ? (
          <EmptyState
            icon="movie"
            title={year ? `No films watched in ${year}` : 'Nothing on this shelf yet'}
            text={year ? 'Pick another year to see more.' : 'Films land here once they are logged.'}
          />
        ) : (
          <>
            <ul className={GRID}>
              {shelf.state.data.items.map((item) => (
                <li key={item.film.id}>
                  <PosterCard
                    film={toPoster(item.film)}
                    size="grid"
                    showTitle
                    myRating={item.rating ?? null}
                  />
                </li>
              ))}
            </ul>
            {shelf.state.data.hasMore && (
              <LoadMore
                loading={shelf.loadingMore}
                failed={shelf.moreFailed}
                onClick={shelf.loadMore}
              />
            )}
          </>
        ))}
    </div>
  );
}
