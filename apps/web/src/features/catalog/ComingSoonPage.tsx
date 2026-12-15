import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { Link, useLocation, useNavigate, useSearchParams } from 'react-router';
import Icon from '../../design/Icon.tsx';
import PosterArt from '../../design/PosterArt.tsx';
import { buttonClass, chipClass } from '../../design/styles.ts';
import { api } from '../../api/client.ts';
import { useCurrentUser, useSession } from '../../api/session.ts';
import { failureText, paths, useToast } from '../profile/data.ts';
import { Toast } from '../profile/parts.tsx';
import { calendarDate, parseId, tmdbImage } from './data.ts';
import { useKeep, useKept } from './kept.ts';
import { LoadFailed, Loading, Message, TmdbAttribution } from './parts.tsx';

type Film = Schemas['UpcomingFilmDto'];
type Genre = Schemas['GenreDto'];

/** `GET /api/releases/upcoming` for a genre id (or all) at `page` (1 is left out). */
function upcomingPath(genre: number | null, page: number): string {
  const query = new URLSearchParams();
  if (genre !== null) query.set('genre', String(genre));
  if (page > 1) query.set('page', String(page));
  const text = query.toString();
  return text ? `/api/releases/upcoming?${text}` : '/api/releases/upcoming';
}

type Wall =
  | { status: 'loading' }
  | { status: 'error' }
  | { status: 'ok'; films: Film[]; page: number; hasMore: boolean; moreFailed: boolean };

interface Month {
  title: string;
  films: Film[];
}

/** Films in the API's order (month by month, Turkish dates first) under one heading per month. */
function byMonth(films: Film[]): Month[] {
  const months: Month[] = [];
  for (const film of films) {
    const title = calendarDate(film.release_date)?.monthYear ?? 'Date to be announced';
    const last = months.at(-1);
    if (last?.title === title) last.films.push(film);
    else months.push({ title, films: [film] });
  }
  return months;
}

/**
 * W-SOON-01: films released from today on, grouped by month, in each month those with a Turkish
 * date first, nearest first (FR-06.2–FR-06.5).
 * A film without a Turkish date shows its primary date with a "Worldwide date" label (FR-06.3).
 * The genre filter and the view live in the address (`/coming-soon?genre=27&view=list`). Public; each film carries a
 * watchlist bookmark (FR-06.6, below).
 */
export default function ComingSoonPage() {
  const member = useCurrentUser() !== null;
  const [params, setParams] = useSearchParams();
  const genre = parseId(params.get('genre') ?? undefined);
  const firstPage = upcomingPath(genre, 1);
  const [attempt, setAttempt] = useState(0);
  const key = `${firstPage}#${attempt}`;
  const [result, setResult] = useState<{ key: string; wall: Wall } | null>(null);
  const [genres, setGenres] = useState<Genre[]>([]);
  const view = params.get('view') === 'list' ? 'list' : 'wall';
  const kept = useKept<Wall>(firstPage);
  const known = result?.key === key || (attempt === 0 && kept !== null);

  useEffect(() => {
    const controller = new AbortController();
    api<Genre[]>('/api/releases/upcoming/genres', { signal: controller.signal })
      .then(setGenres)
      .catch(() => {});
    return () => controller.abort();
  }, []);

  useEffect(() => {
    if (known) return;
    const controller = new AbortController();
    api<Schemas['UpcomingFilmsDto']>(firstPage, { signal: controller.signal })
      .then((answer) =>
        setResult({
          key,
          wall: {
            status: 'ok',
            films: answer.films,
            page: answer.page,
            hasMore: answer.has_more,
            moreFailed: false,
          },
        }),
      )
      .catch(() => {
        if (!controller.signal.aborted) setResult({ key, wall: { status: 'error' } });
      });
    return () => controller.abort();
  }, [firstPage, key, known]);

  const wall: Wall =
    result?.key === key ? result.wall : ((attempt === 0 ? kept : null) ?? { status: 'loading' });
  useKeep(firstPage, wall.status === 'ok' ? wall : null);

  // The wall a next page is loading for; an answer for an older wall (another genre, a
  // retry) is dropped, so it cannot replace the wall on screen.
  const loadingFor = useRef<string | null>(null);
  async function loadMore() {
    if (wall.status !== 'ok' || !wall.hasMore || loadingFor.current === key) return;
    loadingFor.current = key;
    const forThisWall = (next: Wall) =>
      setResult((current) =>
        current === null || current.key === key ? { key, wall: next } : current,
      );
    try {
      const next = await api<Schemas['UpcomingFilmsDto']>(upcomingPath(genre, wall.page + 1));
      forThisWall({
        status: 'ok',
        films: [...wall.films, ...next.films],
        page: next.page,
        hasMore: next.has_more,
        moreFailed: false,
      });
    } catch {
      forThisWall({ ...wall, moreFailed: true });
    } finally {
      if (loadingFor.current === key) loadingFor.current = null;
    }
  }

  function chooseGenre(id: number | null) {
    const next = new URLSearchParams(params);
    if (id === null) next.delete('genre');
    else next.set('genre', String(id));
    setParams(next);
  }

  /** The view is not a step of its own: Back leaves the page. */
  function setView(view: 'wall' | 'list') {
    const next = new URLSearchParams(params);
    if (view === 'wall') next.delete('view');
    else next.set('view', view);
    setParams(next, { replace: true });
  }

  const genreName = genres.find((g) => g.id === genre)?.name;
  const films = wall.status === 'ok' ? wall.films : [];
  const [bookmark, toast] = useBookmarks(films);

  return (
    <div data-testid="W-SOON-01" className="flex flex-1 flex-col gap-[18px] pt-3 pb-6 lg:py-7">
      <div className="flex flex-wrap items-end gap-3">
        <div className="flex min-w-[200px] flex-1 flex-col gap-1">
          {/* On a phone the app bar of a member has the title. */}
          <h1
            className={`text-4xl leading-none font-black lg:text-5xl ${member ? 'max-lg:sr-only' : ''}`}
          >
            Coming soon
          </h1>
          <p className="text-sm text-secondary">Turkish release dates, nearest first</p>
        </div>
        <ViewSwitch view={view} setView={setView} />
      </div>
      <GenreChips genres={genres} selected={genre} choose={chooseGenre} />

      {wall.status === 'loading' && <Loading />}
      {wall.status === 'error' && <LoadFailed retry={() => setAttempt((n) => n + 1)} />}
      {wall.status === 'ok' &&
        (wall.films.length === 0 ? (
          <Empty
            genreName={genre === null ? null : (genreName ?? 'films')}
            reset={() => chooseGenre(null)}
          />
        ) : (
          <>
            {byMonth(wall.films).map((month) => (
              <MonthGroup key={month.title} month={month} view={view} bookmark={bookmark} />
            ))}
            <Footer wall={wall} loadMore={loadMore} />
          </>
        ))}
      <TmdbAttribution screenId="W-SOON-01" />
      {toast}
    </div>
  );
}

/** What the bookmark of one film shows; `null` while unknown (or failed): no bookmark then. */
type Mark = { guest: true } | { guest: false; on: boolean; busy: boolean } | null;

/**
 * The watchlist bookmarks of the films on the wall (FR-06.6). A guest's bookmark goes to Log in
 * and back; while the session is still starting there is none, so a signed-in user is never sent
 * to Log in. For a signed-in user each film's state comes from `GET /api/profiles/me/films/{id}`
 * (once per film, as films load); a film whose state does not load shows no bookmark, so it never
 * claims a wrong state. A press adds or removes the film at once and goes back if the API refuses.
 */
function useBookmarks(films: Film[]): [BookmarkOf, ReactNode] {
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  // Whose states are held: another account (or none) starts over, so one user's states never
  // show for the next.
  const owner = session.status === 'authenticated' ? (session.user?.username ?? '') : null;
  const navigate = useNavigate();
  const location = useLocation();
  const [held, setMarks] = useState<{
    owner: string | null;
    marks: Record<number, { on: boolean; busy: boolean }>;
  }>({ owner: null, marks: {} });
  const marks = held.owner === owner ? held.marks : {};
  const asked = useRef({ owner: null as string | null, films: new Set<number>() });
  const [toast, showToast] = useToast();

  useEffect(() => {
    if (owner === null) return;
    if (asked.current.owner !== owner) asked.current = { owner, films: new Set() };
    const ask = asked.current.films;
    for (const film of films) {
      if (ask.has(film.id)) continue;
      ask.add(film.id);
      api<Schemas['FilmStateDto']>(paths.filmState(film.id))
        .then((state) => set(owner, film.id, { on: state.on_watchlist, busy: false }))
        .catch(() => {
          // No bookmark for this film; the rest of the wall works.
        });
    }
  }, [owner, films]);

  /** Sets one film's mark, for `owner` only (an answer for an earlier account is dropped). */
  function set(forOwner: string, film: number, mark: { on: boolean; busy: boolean }) {
    setMarks((current) => ({
      owner: forOwner,
      marks: { ...(current.owner === forOwner ? current.marks : {}), [film]: mark },
    }));
  }

  const toggle = useCallback(
    async (forOwner: string, film: Film, on: boolean) => {
      const adding = !on;
      set(forOwner, film.id, { on: adding, busy: true });
      try {
        await api(paths.watchlistFilm(film.id), { method: adding ? 'PUT' : 'DELETE' });
        set(forOwner, film.id, { on: adding, busy: false });
        showToast(adding ? 'Added to your watchlist' : 'Removed from your watchlist');
      } catch (failure) {
        set(forOwner, film.id, { on, busy: false });
        showToast(failureText(failure, "Couldn't change your watchlist. Try again."));
      }
    },
    [showToast],
  );

  const bookmark: BookmarkOf = (film, placement) => {
    const state = marks[film.id];
    // A session still starting (or a suspended one) shows nothing: the visitor may be signed in.
    const mark: Mark =
      session.status === 'anonymous'
        ? { guest: true }
        : signedIn && state
          ? { guest: false, ...state }
          : null;
    if (mark === null) return null;
    const press = mark.guest
      ? () => {
          const next = `${location.pathname}${location.search}`;
          void navigate(`/login?next=${encodeURIComponent(next)}`);
        }
      : () => void toggle(owner ?? '', film, mark.on);
    return <Bookmark film={film} mark={mark} press={press} placement={placement} />;
  };
  return [bookmark, <Toast toast={toast} />];
}

function Bookmark({
  film,
  mark,
  press,
  placement,
}: {
  film: Film;
  mark: NonNullable<Mark>;
  press: () => void;
  placement: Placement;
}) {
  const on = !mark.guest && mark.on;
  const label = mark.guest
    ? `Log in to add ${film.title} to your watchlist`
    : on
      ? `Remove ${film.title} from watchlist`
      : `Add ${film.title} to watchlist`;
  return (
    <button
      type="button"
      data-testid={`W-SOON-01.film-${film.id}.watchlist`}
      aria-label={label}
      aria-pressed={mark.guest ? undefined : on}
      disabled={!mark.guest && mark.busy}
      onClick={press}
      className={`grid shrink-0 cursor-pointer place-items-center rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text ${
        placement === 'row' ? 'size-12' : 'size-11'
      } ${
        placement === 'row'
          ? `hover:bg-surface-3 ${on ? 'bg-accent-container' : 'bg-surface-2'}`
          : on
            ? 'bg-accent-fill text-accent-on-fill'
            : 'bg-surface-0/85 hover:bg-surface-2'
      } ${
        placement === 'poster'
          ? `absolute top-1.5 right-1.5 ${
              on
                ? ''
                : 'opacity-0 group-hover/card:opacity-100 focus-visible:opacity-100 [@media(hover:none)]:opacity-100'
            }`
          : ''
      }`}
    >
      <Icon name={on ? 'bookmark-fill' : 'bookmark'} className="size-[22px]" />
    </button>
  );
}

/** `poster`: over a wall card's poster; `row`: at the end of a list row, always shown. */
type Placement = 'poster' | 'row';
type BookmarkOf = (film: Film, placement: Placement) => ReactNode;

function ViewSwitch({
  view,
  setView,
}: {
  view: 'wall' | 'list';
  setView: (view: 'wall' | 'list') => void;
}) {
  return (
    <fieldset className="flex overflow-hidden rounded-full border border-outline-strong">
      <legend className="sr-only">View</legend>
      {(['wall', 'list'] as const).map((option) => (
        <label
          key={option}
          data-testid={`W-SOON-01.view-${option}`}
          className={`flex h-10 cursor-pointer items-center gap-1.5 px-3.5 text-[13px] font-semibold -outline-offset-2 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-accent-text ${
            view === option ? 'bg-accent-container' : 'text-secondary hover:bg-surface-2'
          }`}
        >
          <input
            type="radio"
            name="coming-soon-view"
            value={option}
            checked={view === option}
            onChange={() => setView(option)}
            className="sr-only"
          />
          <Icon name={option === 'wall' ? 'view_module' : 'view_agenda'} className="size-[18px]" />
          {option === 'wall' ? 'Wall' : 'List'}
        </label>
      ))}
    </fieldset>
  );
}

function GenreChips({
  genres,
  selected,
  choose,
}: {
  genres: Genre[];
  selected: number | null;
  choose: (id: number | null) => void;
}) {
  const chips: { id: number | null; name: string }[] = [{ id: null, name: 'All' }, ...genres];
  return (
    // A phone scrolls the row, with a fade where it goes on; a wider screen shows every genre.
    <div
      role="group"
      aria-label="Genre"
      className="-m-1 no-scrollbar flex gap-2 overflow-x-auto p-1 pr-10 max-md:[mask-image:linear-gradient(to_right,black_calc(100%-3rem),transparent)] md:flex-wrap md:overflow-visible md:pr-1"
    >
      {chips.map((chip) => {
        const on = chip.id === selected;
        return (
          <button
            key={chip.id ?? 'all'}
            type="button"
            data-testid={`W-SOON-01.genre-${chip.id ?? 'all'}`}
            aria-pressed={on}
            onClick={() => choose(chip.id)}
            className={`${chipClass(on)} h-10 shrink-0 cursor-pointer gap-1`}
          >
            {on && <Icon name="check" className="-ml-1 size-4" />}
            {chip.name}
          </button>
        );
      })}
    </div>
  );
}

function MonthGroup({
  month,
  view,
  bookmark,
}: {
  month: Month;
  view: 'wall' | 'list';
  bookmark: BookmarkOf;
}) {
  const id = `month-${month.title.replace(/\s+/g, '-').toLowerCase()}`;
  const count = month.films.length === 1 ? '1 film' : `${month.films.length} films`;
  return (
    <section aria-labelledby={id} className="flex flex-col gap-3.5 pt-1.5">
      <div className="flex items-center gap-3.5">
        <h2
          id={id}
          className="rounded-[6px] border-3 border-dotted border-warning-text px-3.5 py-1.5 text-[26px] leading-8 font-black tracking-[.06em]"
        >
          {month.title}
        </h2>
        <span aria-hidden="true" className="h-px flex-1 bg-surface-3" />
        <span className="font-mono text-[11px] font-medium text-tertiary uppercase">{count}</span>
      </div>
      {view === 'wall' ? (
        <ul className="grid grid-cols-2 gap-x-4 gap-y-[22px] sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5">
          {month.films.map((film) => (
            <li key={film.id} data-testid={`W-SOON-01.film-${film.id}`}>
              <WallCard film={film} bookmark={bookmark} />
            </li>
          ))}
        </ul>
      ) : (
        <ul className="flex flex-col">
          {month.films.map((film) => (
            <li key={film.id} data-testid={`W-SOON-01.film-${film.id}`}>
              <ListRow film={film} bookmark={bookmark} />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** The marquee date in the poster's corner: "20 Nov". */
function DateBadge({ film }: { film: Film }) {
  const date = calendarDate(film.release_date);
  if (!date) return null;
  return (
    <>
      <span className="absolute inset-x-0 top-0 h-[88px] rounded-t-[6px] bg-gradient-to-b from-surface-0/85 to-transparent" />
      <span
        aria-hidden="true"
        className="absolute top-2.5 left-2.5 rounded-xs border-2 border-dotted border-warning-text bg-surface-0 px-2.5 py-[3px] font-display text-[22px] leading-6 font-black tracking-[.04em] uppercase"
      >
        {`${date.day} ${date.month}`}
      </span>
    </>
  );
}

/** Says that the date is the world's, not Turkey's (FR-06.3). */
function Worldwide({ film }: { film: Film }) {
  if (film.turkish_date) return null;
  return (
    <span
      data-testid={`W-SOON-01.film-${film.id}.worldwide`}
      className="inline-flex h-5 shrink-0 items-center rounded-xs border border-outline-strong px-1.5 font-mono text-[10px] font-semibold whitespace-nowrap text-primary uppercase"
    >
      Worldwide date
    </span>
  );
}

function WallCard({ film, bookmark }: { film: Film; bookmark: BookmarkOf }) {
  // The bookmark sits over the poster but outside the link, so pressing it stays on this page.
  // With a mouse it shows on hover or focus, and always once the film is on the watchlist; on
  // touch screens it is always there (design: W-SOON-01.wall-desktop, .phone-always-visible).
  return (
    <div className="group/card relative">
      <Link
        to={`/film/${film.id}`}
        className="group flex flex-col gap-1.5 rounded-[6px] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
      >
        <span className="relative block">
          <PosterArt src={tmdbImage(film.poster_path, 'w342')} title={film.title} />
          <DateBadge film={film} />
        </span>
        <span className="line-clamp-2 text-[15px] leading-[19px] font-semibold group-hover:underline">
          {film.title}
        </span>
        {film.genres.length > 0 && (
          <span className="text-xs text-secondary">{film.genres.join(', ')}</span>
        )}
        <span className="flex flex-wrap items-center gap-1.5 text-xs text-secondary">
          <span>{calendarDate(film.release_date)?.full ?? film.release_date}</span>
          <Worldwide film={film} />
        </span>
      </Link>
      {bookmark(film, 'poster')}
    </div>
  );
}

function ListRow({ film, bookmark }: { film: Film; bookmark: BookmarkOf }) {
  const date = calendarDate(film.release_date);
  return (
    <div className="flex min-h-24 items-center gap-4 border-b border-surface-2">
      <Link
        to={`/film/${film.id}`}
        className="group flex min-w-0 flex-1 items-center gap-3 rounded-s py-2 focus-visible:outline-2 focus-visible:outline-accent-text sm:gap-4"
      >
        <span className="flex w-10 shrink-0 flex-col items-center leading-none sm:w-16">
          <span
            aria-hidden="true"
            className="font-mono text-[11px] font-semibold text-secondary uppercase"
          >
            {date?.weekday}
          </span>
          <span aria-hidden="true" className="font-display text-4xl leading-none font-black">
            {date?.day}
          </span>
        </span>
        <PosterArt
          src={tmdbImage(film.poster_path, 'w185')}
          title={film.title}
          compact
          className="w-[52px] shrink-0 rounded-poster"
        />
        {/* On a phone the label goes under the genres: beside them it leaves no room. */}
        <span className="flex min-w-0 flex-1 items-center gap-3 max-sm:flex-col max-sm:items-start max-sm:gap-1.5">
          <span className="flex min-w-0 flex-1 flex-col gap-[3px]">
            <span className="text-[15px] font-semibold group-hover:underline">{film.title}</span>
            {film.genres.length > 0 && (
              <span className="text-[13px] text-secondary">{film.genres.join(', ')}</span>
            )}
            <span className="sr-only">{date?.full ?? film.release_date}</span>
          </span>
          <Worldwide film={film} />
        </span>
      </Link>
      {bookmark(film, 'row')}
    </div>
  );
}

function Footer({
  wall,
  loadMore,
}: {
  wall: Extract<Wall, { status: 'ok' }>;
  loadMore: () => void;
}) {
  const sentinel = useRef<HTMLDivElement>(null);

  // Infinite scroll where the browser supports it; the button stays for keyboards and tests.
  useEffect(() => {
    const element = sentinel.current;
    if (!element || !wall.hasMore || wall.moreFailed || typeof IntersectionObserver === 'undefined')
      return;
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) loadMore();
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [wall.hasMore, wall.moreFailed, wall.page, loadMore]);

  if (wall.moreFailed) {
    return (
      <div className="flex flex-col items-center gap-2">
        <p className="text-sm text-secondary">Couldn’t load more films.</p>
        <button type="button" onClick={loadMore} className={buttonClass()}>
          Try again
        </button>
      </div>
    );
  }
  if (!wall.hasMore) {
    return (
      <div className="flex flex-col items-center gap-1.5 pt-4 pb-8 text-center">
        <p className="font-mono text-[11px] font-medium tracking-[.12em] text-tertiary uppercase">
          — End of reel —
        </p>
        <p className="text-sm text-secondary">That’s everything announced so far.</p>
      </div>
    );
  }
  return (
    <div ref={sentinel} className="flex justify-center">
      <button
        type="button"
        onClick={loadMore}
        className={`${buttonClass('secondary', 'small')} h-11`}
      >
        Load more
      </button>
    </div>
  );
}

function Empty({ genreName, reset }: { genreName: string | null; reset: () => void }) {
  if (genreName === null) {
    return (
      <Message
        icon="event_busy"
        title="Nothing announced yet"
        text="New films appear here as their release dates are set."
      />
    );
  }
  return (
    <Message
      icon="event_busy"
      title={`No ${genreName.toLowerCase()} coming soon`}
      text="Nothing in this genre is announced yet."
    >
      <button
        type="button"
        data-testid="W-SOON-01.show-all"
        onClick={reset}
        className={buttonClass('secondary')}
      >
        Show all genres
      </button>
    </Message>
  );
}
