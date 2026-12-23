import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../../api/client.ts';
import { paths } from '../../../app/paths.ts';
import { Button, ErrorState, ReviewCard, Skeleton, useToast } from '../../../design/index.ts';
import { blockedToast } from '../../../safety/safety.ts';
import SafetyMenu from '../../../safety/SafetyMenu.tsx';
import { calendarDate } from '../data.ts';
import { SectionHeading } from '../parts.tsx';

type Page = Schemas['FilmReviewsDto'];
type State =
  | { status: 'loading' }
  | { status: 'error' }
  | { status: 'ok'; page: Page; reviews: Schemas['FilmReviewDto'][]; moreFailed: boolean };

/**
 * The first page read again (`version`): its reviews lead, and the ones already loaded after them
 * stay, each once, so a reader who opened more pages loses nothing.
 */
function refreshed(now: State, page: Page): State {
  if (now.status !== 'ok' || now.page.page === 1) {
    return { status: 'ok', page, reviews: page.reviews, moreFailed: false };
  }
  return { ...now, reviews: merged(page.reviews, now.reviews) };
}

/** Both lists in order, without the reviews of the second that the first already has. */
function merged(first: Schemas['FilmReviewDto'][], second: Schemas['FilmReviewDto'][]) {
  const ids = new Set(first.map((review) => review.id));
  return [...first, ...second.filter((review) => !ids.has(review.id))];
}

const reviewsPath = (filmId: number, page: number) =>
  page > 1 ? `/api/films/${filmId}/reviews?page=${page}` : `/api/films/${filmId}/reviews`;

/**
 * The film's reviews, newest first (FR-08.7): only those the viewer may see (the server hides
 * blocked and private authors). Spoilers are veiled; others' reviews have the ⋯ Report menu
 * for a signed-in viewer; my own review leads to my diary to edit it. A new `version` (I rated,
 * logged or reviewed the film) reads the first page and the average again, quietly.
 */
export function Reviews({
  filmId,
  title,
  member,
  version = 0,
  onAverage,
}: {
  filmId: number;
  title: string;
  member: string | null;
  version?: number;
  onAverage: (
    average: number | null,
    count: number,
    distribution: Schemas['RatingBucketDto'][],
  ) => void;
}) {
  const [attempt, setAttempt] = useState(0);
  const [state, setState] = useState<State>({ status: 'loading' });
  const [loadingMore, setLoadingMore] = useState(false);
  const [hidden, setHidden] = useState<string[]>([]);
  const toast = useToast();

  useEffect(() => {
    const controller = new AbortController();
    api<Page>(reviewsPath(filmId, 1), { signal: controller.signal })
      .then((page) => {
        setState((now) => refreshed(now, page));
        onAverage(page.average_rating ?? null, page.rating_count, page.rating_distribution);
      })
      .catch(() => {
        // A failed quiet read keeps what is shown.
        if (!controller.signal.aborted) {
          setState((now) => (now.status === 'ok' ? now : { status: 'error' }));
        }
      });
    return () => controller.abort();
    // `onAverage` is the page's setter.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [filmId, attempt, version]);

  async function more() {
    if (state.status !== 'ok' || loadingMore) return;
    setLoadingMore(true);
    try {
      const next = await api<Page>(reviewsPath(filmId, state.page.page + 1));
      // On the state of now: a quiet read may have answered meanwhile.
      setState((now) =>
        now.status === 'ok'
          ? {
              status: 'ok',
              page: next,
              reviews: merged(now.reviews, next.reviews),
              moreFailed: false,
            }
          : now,
      );
    } catch {
      setState((now) => (now.status === 'ok' ? { ...now, moreFailed: true } : now));
    } finally {
      setLoadingMore(false);
    }
  }

  const shown =
    state.status === 'ok' ? state.reviews.filter((r) => !hidden.includes(r.username)) : [];
  return (
    <section
      aria-labelledby="film-reviews"
      data-testid="W-FILM-01.reviews"
      className="flex flex-col gap-4"
    >
      <SectionHeading
        id="film-reviews"
        aside={
          <span className="type-mono-s text-text-tertiary uppercase">
            {/* The API gives no total: the count is known once every page is here. */}
            {state.status === 'ok' && !state.page.has_more && shown.length > 0
              ? `Newest first · ${shown.length}`
              : 'Newest first'}
          </span>
        }
      >
        Reviews
      </SectionHeading>
      {state.status === 'loading' && (
        <div aria-busy="true" className="flex flex-col gap-3">
          <Skeleton shape="row" className="h-28" />
          <Skeleton shape="row" className="h-28" />
        </div>
      )}
      {state.status === 'error' && (
        <ErrorState
          title="Couldn't load the reviews."
          onRetry={() => {
            setState({ status: 'loading' });
            setAttempt((n) => n + 1);
          }}
        />
      )}
      {state.status === 'ok' && shown.length === 0 && (
        <p className="rounded-l border border-outline-subtle bg-surface-1 p-4 type-body-m text-text-secondary">
          No reviews yet.
        </p>
      )}
      {shown.map((item) => {
        const mine = member !== null && item.username === member;
        const watched = calendarDate(item.watched_on);
        return (
          <div key={item.id} className="flex flex-col gap-1">
            <ReviewCard
              testId={`W-FILM-01.review.${item.id}`}
              author={{
                username: item.username,
                shownName: item.display_name,
                photo_version: item.photo_version,
                verified: item.verified,
              }}
              rating={item.rating}
              text={item.text}
              spoilerFilm={item.spoiler ? title : null}
              time={
                watched && item.watched_on
                  ? { label: `Watched ${watched.full}`, iso: item.watched_on }
                  : undefined
              }
              mine={mine}
              menu={
                member && !mine ? (
                  <SafetyMenu
                    id={`W-FILM-01.review.${item.id}.more`}
                    report={{
                      target: { kind: 'review', id: item.id },
                      context: `Review by @${item.username} on ${title}`,
                    }}
                    reportLabel="Report review"
                    blockable={
                      item.author_id ? { id: item.author_id, username: item.username } : undefined
                    }
                    onBlocked={(username) => {
                      setHidden((now) => [...now, username]);
                      toast.show({ message: blockedToast(username), tone: 'success' });
                    }}
                  />
                ) : undefined
              }
            />
            {mine && (
              <Link
                to={paths.diary(member)}
                className="flex min-h-11 items-center self-start px-1 type-label-l text-accent-text underline underline-offset-2"
              >
                Edit in your diary
              </Link>
            )}
          </div>
        );
      })}
      {state.status === 'ok' && state.page.has_more && (
        <Button
          variant="secondary"
          loading={loadingMore}
          loadingLabel="Loading"
          className="self-start"
          onClick={() => void more()}
        >
          {state.moreFailed ? 'Try again' : 'More reviews'}
        </Button>
      )}
      {state.status === 'ok' && state.moreFailed && (
        <p role="alert" className="type-body-m text-danger-text">
          Couldn't load more reviews. Check your connection and try again.
        </p>
      )}
    </section>
  );
}
