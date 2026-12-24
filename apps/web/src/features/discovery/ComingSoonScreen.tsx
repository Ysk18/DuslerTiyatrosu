import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useKept, useKeptPlace } from '../../app/kept.ts';
import { useGuestPrompt } from '../../auth/useGuestPrompt.tsx';
import {
  Button,
  Chip,
  cx,
  EmptyState,
  ErrorState,
  FilmLink,
  Icon,
  PosterSkeleton,
  Segmented,
  Skeleton,
  tmdbImage,
  useLayout,
  useMediaQuery,
  useToast,
  fadeInImage,
} from '../../design/index.ts';
import { useFilmStates } from '../profile/filmStates.ts';
import { calendarDate, failureText, useApi, useMember } from './data.ts';
import { useFocusNew } from './focus.ts';
import { Attribution, BackButton } from './parts.tsx';
import type { Genre } from './search/query.ts';

type Film = Schemas['UpcomingFilmDto'];
type Page = Schemas['UpcomingFilmsDto'];
type View = 'wall' | 'list';

type Reel =
  | { status: 'loading' }
  | { status: 'error' }
  | {
      status: 'ok';
      films: Film[];
      page: number;
      hasMore: boolean;
      more: 'idle' | 'loading' | 'failed';
    };

const upcomingPath = (genre: number | null, page: number) => {
  const params = new URLSearchParams();
  if (genre !== null) params.set('genre', String(genre));
  if (page > 1) params.set('page', String(page));
  const search = params.toString();
  return search ? `/api/releases/upcoming?${search}` : '/api/releases/upcoming';
};

/**
 * W-SOON-01 · Coming soon (FR-06.2–FR-06.6), open to guests: the films released from today,
 * nearest first, grouped by month, as a poster wall or a list. One genre filters (kept in the
 * address); only genres with films are offered. A film without a Turkish date carries "Worldwide
 * date". The bookmark adds the film to the watchlist (a guest is asked to log in). Back shows the
 * same films at the same place.
 */
export default function ComingSoonScreen() {
  const [params, setParams] = useSearchParams();
  const layout = useLayout();
  const member = useMember();
  const genreParam = params.get('genre');
  const genre = genreParam && /^\d{1,10}$/.test(genreParam) ? Number(genreParam) : null;
  const view: View = params.get('view') === 'list' ? 'list' : 'wall';
  // For a control that goes away with its press (Try again, Show all genres).
  const heading = useRef<HTMLHeadingElement>(null);
  const focusHeading = () => heading.current?.focus({ preventScroll: true });
  const [genres] = useApi<Genre[]>('/api/releases/upcoming/genres', { keep: true });
  const { reel, loadMore, retry } = useReel(genre);
  const states = useWatchlistStates(member, reel.status === 'ok' ? reel.films : []);
  const months = useRef<HTMLDivElement>(null);
  const newFrom = useFocusNew(
    months,
    reel.status === 'ok' ? reel.films.length : 0,
    reel.status === 'ok' && reel.hasMore,
  );
  useKeptPlace();

  function update(next: { genre?: number | null; view?: View }) {
    const merged = new URLSearchParams(params);
    if ('genre' in next) {
      if (next.genre === null || next.genre === undefined) merged.delete('genre');
      else merged.set('genre', String(next.genre));
    }
    if (next.view) {
      if (next.view === 'list') merged.set('view', 'list');
      else merged.delete('view');
    }
    setParams(merged, { replace: true });
  }

  const genreName =
    genre !== null && genres.status === 'ok'
      ? (genres.data.find((g) => g.id === genre)?.name ?? 'films')
      : 'films';

  return (
    <div data-testid="W-SOON-01" className="mx-auto flex w-full max-w-360 flex-col gap-6">
      <title>Coming soon · Solaris</title>
      <div className="flex flex-col gap-4 tablet:flex-row tablet:items-end">
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex items-center gap-2">
            {(layout === 'phone' || layout === 'tablet') && <BackButton className="-ml-3" />}
            <h1
              ref={heading}
              tabIndex={-1}
              className="outline-none type-display-m text-text-primary laptop-compact:type-display-xl"
            >
              Coming soon
            </h1>
          </div>
          {/* Issue 486: the order of UI-053, Turkish dates before worldwide ones inside a month. */}
          <p className="type-body-m text-text-secondary">
            By month: Turkish dates first, then worldwide dates, nearest first
          </p>
        </div>
        <div className="w-48 shrink-0">
          <Segmented
            label="View"
            hideLabel
            size="s"
            options={[
              { value: 'wall', label: 'Wall', icon: 'grid_view' },
              { value: 'list', label: 'List', icon: 'view_agenda' },
            ]}
            value={view}
            onChange={(next) => update({ view: next })}
            testId="W-SOON-01.view"
          />
        </div>
      </div>

      <div
        role="radiogroup"
        aria-label="Genre"
        className="-mx-4 flex gap-2 overflow-x-auto px-4 pb-1 tablet:mx-0 tablet:flex-wrap tablet:overflow-visible tablet:px-0"
      >
        <Chip
          variant="choice"
          label="All"
          selected={genre === null}
          onToggle={() => update({ genre: null })}
          testId="W-SOON-01.genre-all"
        />
        {genres.status === 'ok' &&
          genres.data.map((item) => (
            <Chip
              key={item.id}
              variant="choice"
              label={item.name}
              selected={genre === item.id}
              onToggle={() => update({ genre: item.id })}
              testId={`W-SOON-01.genre-${item.id}`}
            />
          ))}
      </div>

      {reel.status === 'loading' && <ReelSkeleton view={view} />}
      {reel.status === 'error' && (
        <div data-testid="W-SOON-01.error">
          <ErrorState
            title="Couldn't load the films"
            text="Check your connection and try again."
            onRetry={() => {
              focusHeading();
              retry();
            }}
          />
        </div>
      )}
      {reel.status === 'ok' &&
        (reel.films.length === 0 ? (
          genre !== null ? (
            <EmptyState
              icon="event_busy"
              title={`No ${genreName} coming soon`}
              text="Nothing in this genre is announced yet."
              action={
                <Button
                  variant="secondary"
                  onClick={() => {
                    focusHeading();
                    update({ genre: null });
                  }}
                  testId="W-SOON-01.show-all"
                >
                  Show all genres
                </Button>
              }
              testId="W-SOON-01.empty"
            />
          ) : (
            <EmptyState
              icon="event_upcoming"
              title="Nothing announced yet"
              text="New releases appear here as they are announced."
              testId="W-SOON-01.empty"
            />
          )
        ) : (
          <div ref={months} className="flex flex-col gap-6">
            {byMonth(reel.films).map((group, index, all) => (
              <Month
                key={group.key}
                title={group.title}
                films={group.films}
                // "Posters to come" holds films of many months: its rows need the whole date.
                fullDates={group.key === 'no-poster'}
                // Issue 489: the last month may go on on the next page: no count until it is whole.
                count={reel.hasMore && index === all.length - 1 ? null : group.films.length}
                view={view}
                member={member}
                states={states}
              />
            ))}
            <ReelEnd
              reel={reel}
              onMore={loadMore}
              onPress={() => {
                newFrom();
                loadMore();
              }}
            />
          </div>
        ))}
      <Attribution testId="W-SOON-01.attribution" className="pt-2" />
    </div>
  );
}

/** The films of the chosen genre, page by page. Back shows every page that was loaded. */
function useReel(genre: number | null) {
  const first = upcomingPath(genre, 1);
  const { read, keep } = useKept();
  const [attempt, setAttempt] = useState(0);
  const key = `${genre}#${attempt}`;
  const [result, setResult] = useState<{ key: string; reel: Reel } | null>(null);
  const answered = result?.key === key;
  const kept = answered ? undefined : read<Reel>(first);
  if (kept) setResult({ key, reel: kept });

  useEffect(() => {
    if (answered) return;
    const controller = new AbortController();
    api<Page>(first, { signal: controller.signal })
      .then((page) =>
        setResult({
          key,
          reel: {
            status: 'ok',
            films: page.films,
            page: page.page,
            hasMore: page.has_more,
            more: 'idle',
          },
        }),
      )
      .catch(() => {
        if (!controller.signal.aborted) setResult({ key, reel: { status: 'error' } });
      });
    return () => controller.abort();
  }, [first, key, answered]);

  useEffect(() => {
    if (result?.key === key && result.reel.status === 'ok') {
      // A next page still on its way is asked again.
      keep(first, { ...result.reel, more: 'idle' });
    }
  }, [first, key, result, keep]);

  const reel: Reel = answered ? result.reel : { status: 'loading' };

  function loadMore() {
    if (reel.status !== 'ok' || !reel.hasMore || reel.more === 'loading') return;
    const shown = reel;
    setResult({ key, reel: { ...shown, more: 'loading' } });
    api<Page>(upcomingPath(genre, shown.page + 1))
      .then((page) => {
        const known = new Set(shown.films.map((film) => film.id));
        setResult((now) =>
          now?.key === key
            ? {
                key,
                reel: {
                  status: 'ok',
                  films: [...shown.films, ...page.films.filter((film) => !known.has(film.id))],
                  page: page.page,
                  hasMore: page.has_more,
                  more: 'idle',
                },
              }
            : now,
        );
      })
      .catch(() =>
        setResult((now) => (now?.key === key ? { key, reel: { ...shown, more: 'failed' } } : now)),
      );
  }

  return { reel, loadMore, retry: () => setAttempt((n) => n + 1) };
}

/**
 * Whether each shown film is on my watchlist, read for every page of films in one call
 * (BG-PROF-09). A film without an answer yet has an unpressed bookmark.
 */
function useWatchlistStates(member: string | null, films: Film[]) {
  const states = useFilmStates(
    member,
    films.map((film) => film.id),
  );
  return {
    member,
    onWatchlist: (id: number): boolean | undefined => states.get(id)?.on_watchlist,
    set: (id: number, on: boolean) => states.set(id, { on_watchlist: on }),
  };
}

type States = ReturnType<typeof useWatchlistStates>;

/**
 * The films month by month. The API sends the films without a poster after all the others, so
 * they make one group of their own at the end, after the last month.
 */
function byMonth(films: Film[]) {
  const groups: { key: string; title: string; films: Film[] }[] = [];
  for (const film of films) {
    const date = calendarDate(film.release_date);
    const key = film.poster_path ? film.release_date.slice(0, 7) : 'no-poster';
    const last = groups[groups.length - 1];
    if (last && last.key === key) last.films.push(film);
    else
      groups.push({
        key,
        title:
          key === 'no-poster' ? 'Posters to come' : (date?.monthYear ?? 'Date to be announced'),
        films: [film],
      });
  }
  return groups;
}

/** A month: its marquee title, how many films (`null`: not all loaded yet), then the wall or the list. */
function Month({
  title,
  films,
  count,
  view,
  member,
  states,
  fullDates,
}: {
  title: string;
  films: Film[];
  count: number | null;
  /** The list rows show the whole date: the heading names no month. */
  fullDates: boolean;
  view: View;
  member: string | null;
  states: States;
}) {
  const headingId = `soon-${title.replace(/\s+/g, '-').toLowerCase()}`;
  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-4">
      <div className="flex items-center gap-4">
        <h2
          id={headingId}
          className="rounded-xs border-2 border-dotted border-warning-text px-4 py-1.5 type-display-m text-text-primary"
        >
          {title}
        </h2>
        <span aria-hidden="true" className="h-px flex-1 bg-surface-3" />
        {count !== null && (
          <span className="type-mono-s text-text-tertiary">
            {count} {count === 1 ? 'film' : 'films'}
          </span>
        )}
      </div>
      {view === 'wall' ? (
        <ul className="grid grid-cols-2 gap-x-4 gap-y-6 tablet:grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] laptop:grid-cols-[repeat(auto-fill,minmax(11rem,1fr))]">
          {films.map((film) => (
            <li key={film.id} className="min-w-0">
              <WallCard film={film} member={member} states={states} />
            </li>
          ))}
        </ul>
      ) : (
        <ul className="flex flex-col">
          {films.map((film) => (
            <ListRow
              key={film.id}
              film={film}
              member={member}
              states={states}
              fullDate={fullDates}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

function Poster({ film, className }: { film: Film; className?: string }) {
  const src = tmdbImage(film.poster_path, 'w342');
  return src ? (
    <img
      ref={fadeInImage}
      src={src}
      alt=""
      loading="lazy"
      className={cx('object-cover', className)}
    />
  ) : (
    <span
      className={cx(
        'flex items-center justify-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_8px,var(--color-surface-1)_8px_16px)] text-text-tertiary',
        className,
      )}
    >
      <Icon name="movie" size={32} />
    </span>
  );
}

function WorldwideLabel({ film, className }: { film: Film; className?: string }) {
  if (film.turkish_date) return null;
  return (
    <span
      data-testid={`W-SOON-01.film-${film.id}.worldwide`}
      title="Not the Turkish release date"
      className={cx(
        'inline-flex rounded-xs border border-outline-strong px-1.5 py-0.5 type-mono-s text-text-primary',
        className,
      )}
    >
      Worldwide date
    </span>
  );
}

/** A poster with its date stamp and bookmark; title, genres and the full date under it. */
function WallCard({ film, member, states }: { film: Film; member: string | null; states: States }) {
  const date = calendarDate(film.release_date);
  const touch = useMediaQuery('(pointer: coarse)');
  const on = states.onWatchlist(film.id) === true;
  return (
    <div className="group relative flex flex-col gap-2">
      <FilmLink
        id={film.id}
        testId={`W-SOON-01.film-${film.id}`}
        className="flex flex-col gap-2 rounded-poster"
      >
        <span className="relative block overflow-hidden rounded-poster bg-surface-2 shadow-1 transition-transform duration-fast group-hover:-translate-y-0.5">
          <Poster film={film} className="aspect-poster w-full" />
          {date && (
            <span className="absolute top-2 left-2 rounded-xs border-2 border-dotted border-warning-text bg-surface-0 px-2 py-0.5 type-display-s text-text-primary">
              {date.day} {date.month}
            </span>
          )}
        </span>
        <span className="flex min-w-0 flex-col gap-0.5">
          <span className="line-clamp-2 type-label-l text-text-primary [overflow-wrap:anywhere]">
            {film.title}
          </span>
          {film.genres.length > 0 && (
            <span className="truncate type-body-m text-text-tertiary">
              {film.genres.join(', ')}
            </span>
          )}
          {date && <span className="type-body-m text-text-secondary">{date.full}</span>}
        </span>
      </FilmLink>
      <WorldwideLabel film={film} className="self-start" />
      <Bookmark
        film={film}
        member={member}
        states={states}
        className={cx(
          'absolute top-1.5 right-1.5',
          !touch &&
            !on &&
            'opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100 focus-visible:opacity-100',
        )}
      />
    </div>
  );
}

/**
 * A row: the day, a small poster, title and genres, the worldwide label and the bookmark. With
 * `fullDate` (a group without a month in its heading) the whole date is under the title too.
 */
function ListRow({
  film,
  member,
  states,
  fullDate = false,
}: {
  film: Film;
  member: string | null;
  states: States;
  fullDate?: boolean;
}) {
  const date = calendarDate(film.release_date);
  // Beside the bookmark (W-SOON-01.list-view-desktop); under the title where there is no room.
  const phone = useLayout() === 'phone';
  return (
    <li className="flex items-center gap-3 border-b border-outline-subtle py-2">
      <FilmLink
        id={film.id}
        testId={`W-SOON-01.film-${film.id}`}
        className="group flex min-h-20 min-w-0 flex-1 items-center gap-4"
      >
        <span className="flex w-12 shrink-0 flex-col items-center">
          {date && (
            <>
              <span className="type-mono-s text-text-tertiary normal-case">{date.weekday}</span>
              <span className="type-display-m text-text-primary">{date.day}</span>
            </>
          )}
        </span>
        <span className="block w-13 shrink-0 overflow-hidden rounded-poster bg-surface-2">
          <Poster film={film} className="aspect-poster w-full" />
        </span>
        <span className="flex min-w-0 flex-col">
          <span className="type-title-m text-text-primary group-hover:underline [overflow-wrap:anywhere]">
            {film.title}
          </span>
          {fullDate && date && (
            <span
              data-testid={`W-SOON-01.film-${film.id}.date`}
              className="type-body-m text-text-primary"
            >
              {date.full}
            </span>
          )}
          <span className="truncate type-body-m text-text-secondary">{film.genres.join(', ')}</span>
          {phone && <WorldwideLabel film={film} className="mt-1 self-start" />}
        </span>
      </FilmLink>
      {!phone && <WorldwideLabel film={film} className="shrink-0" />}
      <Bookmark film={film} member={member} states={states} inList />
    </li>
  );
}

/**
 * The watchlist bookmark (FR-06.6): `aria-pressed` once the film is on the watchlist, disabled
 * until that is known; a second press while the change is on its way does nothing. A guest is
 * asked to log in and comes back here.
 */
function Bookmark({
  film,
  member,
  states,
  inList = false,
  className,
}: {
  film: Film;
  member: string | null;
  states: States;
  /** On the page's black, not on a poster: a surface that can be seen. */
  inList?: boolean;
  className?: string;
}) {
  const [prompt, askToLogIn] = useGuestPrompt();
  const toast = useToast();
  const [busy, setBusy] = useState(false);
  const known = states.onWatchlist(film.id);
  const on = known === true;

  async function toggle() {
    if (!member) {
      askToLogIn('save films', 'bookmark');
      return;
    }
    if (known === undefined || busy) return;
    setBusy(true);
    try {
      await api(`/api/watchlist/${film.id}`, { method: on ? 'DELETE' : 'PUT' });
      states.set(film.id, !on);
      toast.show({
        message: on ? 'Removed from your watchlist.' : 'Added to your watchlist.',
        tone: 'success',
      });
    } catch (error) {
      toast.show({
        message: failureText(error, "Couldn't change your watchlist. Try again."),
        tone: 'error',
      });
    } finally {
      setBusy(false);
    }
  }

  const label = !member
    ? `Log in to add ${film.title} to your watchlist`
    : on
      ? `Remove ${film.title} from watchlist`
      : `Add ${film.title} to watchlist`;
  return (
    <>
      <button
        type="button"
        data-testid={`W-SOON-01.film-${film.id}.watchlist`}
        aria-label={label}
        title={label}
        aria-pressed={member ? on : undefined}
        aria-busy={busy || undefined}
        disabled={member !== null && known === undefined}
        onClick={() => void toggle()}
        className={cx(
          'grid size-11 shrink-0 place-items-center rounded-full shadow-1 disabled:opacity-55',
          on
            ? 'bg-accent-fill text-accent-on-fill'
            : cx(
                'text-text-primary hover:bg-surface-3',
                inList ? 'bg-surface-1' : 'bg-surface-0/85',
              ),
          className,
        )}
      >
        <Icon name="bookmark" filled={on} size={22} />
      </button>
      {prompt}
    </>
  );
}

function ReelEnd({
  reel,
  onMore,
  onPress,
}: {
  reel: Extract<Reel, { status: 'ok' }>;
  /** The end came into view. */
  onMore: () => void;
  /** Load more was pressed. */
  onPress: () => void;
}) {
  const sentinel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const element = sentinel.current;
    if (!element || !reel.hasMore || reel.more !== 'idle' || !('IntersectionObserver' in window)) {
      return;
    }
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) onMore();
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [reel.hasMore, reel.more, onMore]);

  if (!reel.hasMore) {
    return (
      <div className="flex flex-col items-center gap-1 py-6 text-center">
        <p className="type-mono-s text-text-tertiary">— End of reel —</p>
        <p className="type-body-m text-text-secondary">That's everything announced so far.</p>
      </div>
    );
  }
  return (
    <div ref={sentinel} className="flex flex-col items-center gap-3 py-4">
      {reel.more === 'loading' && (
        <div className="grid w-full grid-cols-2 gap-4 tablet:grid-cols-4" aria-hidden="true">
          {[0, 1, 2, 3].map((n) => (
            <PosterSkeleton key={n} size="grid" />
          ))}
        </div>
      )}
      {reel.more === 'failed' && (
        <p role="alert" className="type-body-m text-danger-text">
          Couldn't load more. Try again.
        </p>
      )}
      <Button variant="secondary" loading={reel.more === 'loading'} onClick={onPress}>
        Load more
      </Button>
    </div>
  );
}

function ReelSkeleton({ view }: { view: View }) {
  return (
    <div aria-busy="true" className="flex flex-col gap-4">
      <p role="status" className="sr-only">
        Loading
      </p>
      <Skeleton shape="line" className="h-10 w-56" />
      {view === 'wall' ? (
        <div className="grid grid-cols-2 gap-4 tablet:grid-cols-4 laptop:grid-cols-5">
          {[0, 1, 2, 3, 4].map((n) => (
            <PosterSkeleton key={n} size="grid" />
          ))}
        </div>
      ) : (
        [0, 1, 2].map((n) => <Skeleton key={n} shape="row" />)
      )}
    </div>
  );
}
