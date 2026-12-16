import type { Schemas } from '@solaris/api-types';
import { useId, useState } from 'react';
import { Link } from 'react-router';
import Icon from '../../design/Icon.tsx';
import { iconButtonClass, linkClass } from '../../design/styles.ts';
import { useSession } from '../../api/session.ts';
import ReportDialog from '../identity/ReportDialog.tsx';
import { loginPath } from '../identity/next.ts';
import { useMe, watchDate } from './data.ts';
import type { FilmReviewList } from './filmReviewList.ts';
import { EmptyState, LoadMore, LoadState, ReviewText, Stars } from './parts.tsx';

type Review = Schemas['FilmReviewDto'];

const tag = 'rounded-xs bg-surface-3 px-1.5 py-0.5 text-xs text-secondary';
const countFormat = new Intl.NumberFormat('en-GB');

/**
 * The card "Solaris rating" in the side column (W-FILM-01): the mean of every current rating
 * except suspended raters', with their count. Nothing while loading, and when the read failed: the
 * reviews say so.
 */
export function SolarisRating({ reviews }: { reviews: FilmReviewList }) {
  if (reviews.state.status !== 'ready') return null;
  const { average_rating: average, rating_count: count } = reviews.state.data.first;
  return (
    <section
      aria-label="Solaris rating"
      className="flex flex-col gap-2.5 rounded-ticket bg-surface-1 p-4"
    >
      <p
        aria-hidden="true"
        className="font-mono text-[10px] font-medium tracking-[.08em] text-tertiary uppercase"
      >
        Solaris rating
      </p>
      {average == null ? (
        <p className="text-sm text-secondary">No ratings yet</p>
      ) : (
        <p data-testid="W-FILM-01.average" className="flex flex-col gap-2.5">
          <span className="font-display text-5xl leading-[42px] font-black">
            {Number(average.toFixed(2))}
          </span>
          <span className="sr-only">stars out of 5, from</span>
          <span className="font-mono text-[11px] font-medium text-tertiary uppercase">
            {count === 1 ? '1 rating' : `${countFormat.format(count)} ratings`}
          </span>
        </p>
      )}
    </section>
  );
}

/**
 * The film page's reviews (W-FILM-01, FR-08.7): the ones the viewer may see. Each links to its
 * author's cinema (FR-07.8); a spoiler review stays hidden until the reader shows it (FR-08.3).
 * The signed-in viewer's own review is marked, with a link to their diary, where it is edited.
 * Public: guests see it too. `logged`: the viewer logged the film.
 */
export function FilmReviews({
  filmId,
  reviews: list,
  logged = false,
  unreleased = false,
}: {
  filmId: number;
  reviews: FilmReviewList;
  logged?: boolean;
  /** The film is not out yet: nobody can log or review it. */
  unreleased?: boolean;
}) {
  const headingId = useId();
  const me = useMe();
  const mine = (review: Review) =>
    me !== null && me.username.toLowerCase() === review.username.toLowerCase();

  return (
    <section
      aria-labelledby={headingId}
      data-testid="W-FILM-01.reviews"
      className="flex flex-col gap-3"
    >
      <div className="flex items-baseline justify-between">
        <h2 id={headingId} className="text-2xl">
          Reviews
        </h2>
        <span className="font-mono text-[11px] font-medium text-tertiary uppercase">
          Newest first
        </span>
      </div>
      <LoadState
        loaded={list.state}
        hiddenText="Reviews are not available for this film."
        retry={list.retry}
      >
        {({ items, hasMore }) => (
          <>
            {items.length === 0 && unreleased ? (
              <EmptyState title="No reviews yet" text="Reviews can be written once it is out." />
            ) : items.length === 0 ? (
              <NoReviews filmId={filmId} logged={logged} />
            ) : (
              <ol className="flex flex-col gap-3">
                {items.map((review) => (
                  <ReviewItem
                    key={review.id}
                    review={review}
                    own={mine(review)}
                    canReport={me !== null && !mine(review)}
                  />
                ))}
              </ol>
            )}
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
          </>
        )}
      </LoadState>
    </section>
  );
}

/** What to do about it depends on the viewer: log in, log the film, or write in the diary. */
function NoReviews({ filmId, logged }: { filmId: number; logged: boolean }) {
  const guest = useSession().status !== 'authenticated';
  if (!guest) {
    return (
      <EmptyState
        title="No reviews yet"
        text={
          logged
            ? 'Write the first one from your entry in the diary.'
            : 'Log the film and write the first one.'
        }
      />
    );
  }
  return (
    <div className="py-10 text-center">
      <p className="font-semibold">No reviews yet</p>
      <Link to={loginPath(`/film/${filmId}`)} className={`${linkClass} mt-1 inline-block text-sm`}>
        Log in to write the first one
      </Link>
    </div>
  );
}

function ReviewItem({
  review,
  own,
  canReport,
}: {
  review: Review;
  own: boolean;
  canReport: boolean;
}) {
  // FR-02.11: a signed-in reader reports another author's review (W-SAFETY-03).
  const [reporting, setReporting] = useState(false);
  const cinema = `/u/${encodeURIComponent(review.username)}`;
  return (
    <li className="flex min-w-0 flex-col gap-1.5 rounded-ticket bg-surface-1 py-2 pr-1.5 pb-3.5 pl-4 [overflow-wrap:anywhere]">
      <div className="flex min-h-11 items-center gap-2.5">
        <span
          aria-hidden="true"
          className="grid size-8 shrink-0 place-items-center rounded-full bg-[oklch(0.52_0.1_20)] text-xs font-bold uppercase"
        >
          {review.username.slice(0, 1)}
        </span>
        <p className="flex min-w-0 flex-1 flex-wrap items-center gap-x-2.5 gap-y-0.5 text-sm">
          <Link
            to={cinema}
            className="rounded-xs font-semibold hover:underline focus-visible:outline-2 focus-visible:outline-accent-text"
          >
            {review.username}
          </Link>
          {own && <span className={tag}>Your review</span>}
          {review.rating != null && <Stars rating={review.rating} />}
          {review.rewatch && <span className={tag}>Rewatch</span>}
        </p>
        {review.watched_on != null && (
          <p className="shrink-0 pr-2.5 text-xs text-tertiary">
            <span className="max-sm:sr-only">Watched </span>
            <time dateTime={review.watched_on}>{watchDate(review.watched_on)}</time>
          </p>
        )}
        {canReport && (
          <button
            type="button"
            data-testid="W-FILM-01.report-review"
            aria-label={`Report review by ${review.username}`}
            title="Report"
            onClick={() => setReporting(true)}
            className={`${iconButtonClass} -ml-2.5 text-secondary`}
          >
            <Icon name="flag" className="size-5" />
          </button>
        )}
      </div>
      <div className="pr-2.5">
        <ReviewText review={review} own={own} />
      </div>
      {own && (
        <Link to={`${cinema}?tab=diary`} className={`${linkClass} self-start text-sm`}>
          Edit in your diary
        </Link>
      )}
      {reporting && (
        <ReportDialog
          target={{ kind: 'review', id: review.id }}
          context={`Review by @${review.username}`}
          onClose={() => setReporting(false)}
        />
      )}
    </li>
  );
}
