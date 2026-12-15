import type { Schemas } from '@solaris/api-types';
import { useId, useState } from 'react';
import { Link } from 'react-router';
import { useSession } from '../../api/session.ts';
import ReportDialog from '../identity/ReportDialog.tsx';
import { loginPath } from '../identity/next.ts';
import { paths, useMe, usePaged, watchDate } from './data.ts';
import { EmptyState, LoadMore, LoadState, ReviewText, Stars } from './parts.tsx';

type Review = Schemas['FilmReviewDto'];
type ReviewsPage = Schemas['FilmReviewsDto'];

const countFormat = new Intl.NumberFormat('en-GB');

/**
 * The film page's Solaris rating and reviews (W-FILM-01, FR-08.7): the average of the current
 * ratings with their count, then the reviews the viewer may see, newest first, 30 at a time.
 * Each review links to its author's cinema (FR-07.8); a spoiler review stays hidden until the
 * reader shows it (FR-08.3). The signed-in viewer's own review is marked, with a link to their
 * diary, where it is edited. Public: guests see it too. `logged`: the viewer logged the film;
 * a new `version` reads the reviews again.
 */
export function FilmReviews({
  filmId,
  logged = false,
  unreleased = false,
  version = 0,
}: {
  filmId: number;
  logged?: boolean;
  /** The film is not out yet: nobody can log or review it. */
  unreleased?: boolean;
  version?: number;
}) {
  const headingId = useId();
  const me = useMe();
  const list = usePaged(
    (page) => paths.filmReviews(filmId, page),
    (answer: ReviewsPage) => answer.reviews,
    version,
  );
  const mine = (review: Review) =>
    me !== null && me.username.toLowerCase() === review.username.toLowerCase();

  return (
    <section aria-labelledby={headingId} data-testid="W-FILM-01.reviews" className="space-y-4">
      <h2 id={headingId} className="text-2xl font-black uppercase">
        Reviews
      </h2>
      <LoadState
        loaded={list.state}
        hiddenText="Reviews are not available for this film."
        retry={list.retry}
      >
        {({ items, hasMore, first }) => (
          <>
            <Average average={first.average_rating ?? null} count={first.rating_count} />
            {items.length === 0 && unreleased ? (
              <EmptyState title="No reviews yet" text="Reviews can be written once it is out." />
            ) : items.length === 0 ? (
              <NoReviews filmId={filmId} logged={logged} />
            ) : (
              <ol className="divide-y divide-neutral-800">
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
      <Link
        to={loginPath(`/film/${filmId}`)}
        className="mt-1 inline-block text-sm text-neutral-300 underline underline-offset-4 hover:text-white"
      >
        Log in to write the first one
      </Link>
    </div>
  );
}

/** "Solaris average": the mean of every current rating except suspended raters' (FR-08.7). */
function Average({ average, count }: { average: number | null; count: number }) {
  return (
    <div className="rounded-lg border border-neutral-800 bg-neutral-900 px-4 py-3">
      <p className="font-mono text-xs tracking-widest text-neutral-400 uppercase">
        Solaris average
      </p>
      {average === null ? (
        <p className="font-semibold">No ratings yet</p>
      ) : (
        <p data-testid="W-FILM-01.average" className="flex flex-wrap items-baseline gap-x-2">
          <span aria-hidden="true" className="text-2xl text-amber-300">
            ★
          </span>
          <span className="text-3xl font-black">{Number(average.toFixed(2))}</span>
          <span className="sr-only">stars out of 5, from</span>
          <span className="text-sm text-neutral-400">
            {count === 1 ? '1 rating' : `${countFormat.format(count)} ratings`}
          </span>
        </p>
      )}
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
    <li className="min-w-0 space-y-2 py-4 [overflow-wrap:anywhere]">
      <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
        <Link
          to={cinema}
          className="font-semibold text-rose-400 underline-offset-4 hover:text-rose-300 hover:underline focus-visible:outline-2 focus-visible:outline-rose-400"
        >
          {review.username}
        </Link>
        {own && (
          <span className="rounded bg-rose-950 px-1.5 text-xs text-rose-200">Your review</span>
        )}
        {review.rating != null && <Stars rating={review.rating} />}
        {review.watched_on != null && (
          <span className="text-neutral-400">
            Watched <time dateTime={review.watched_on}>{watchDate(review.watched_on)}</time>
          </span>
        )}
        {review.rewatch && <span className="rounded bg-neutral-800 px-1.5 text-xs">Rewatch</span>}
      </p>
      <ReviewText review={review} />
      {own && (
        <Link
          to={`${cinema}?tab=diary`}
          className="inline-block text-sm text-neutral-300 underline underline-offset-4 hover:text-white focus-visible:outline-2 focus-visible:outline-rose-400"
        >
          Edit in your diary
        </Link>
      )}
      {canReport && (
        <button
          type="button"
          data-testid="W-FILM-01.report-review"
          aria-label={`Report review by ${review.username}`}
          onClick={() => setReporting(true)}
          className="text-sm text-neutral-400 underline-offset-4 hover:text-neutral-200 hover:underline focus-visible:outline-2 focus-visible:outline-rose-400"
        >
          Report
        </button>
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
