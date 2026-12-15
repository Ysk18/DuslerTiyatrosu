import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { Link, useLocation, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { failureText, paths, useToast } from '../profile/data.ts';
import { Toast } from '../profile/parts.tsx';
import { calendarDate, parseId, tmdbImage } from './data.ts';
import { useKeep, useKept } from './kept.ts';
import { LoadFailed, Loading, TmdbAttribution } from './parts.tsx';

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
    <div data-testid="W-SOON-01" className="space-y-6 py-8">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-3xl font-black uppercase">Coming soon</h1>
          <p className="text-neutral-400">Turkish release dates, nearest first</p>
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
      className={`flex size-11 shrink-0 items-center justify-center rounded-full focus-visible:outline-2 focus-visible:outline-rose-400 ${
        on
          ? 'bg-rose-700 text-neutral-50'
          : 'bg-neutral-950/85 text-neutral-100 hover:bg-neutral-800'
      } ${
        placement === 'poster'
          ? `absolute top-2 right-2 ${
              on
                ? ''
                : 'opacity-0 group-hover/card:opacity-100 focus-visible:opacity-100 [@media(hover:none)]:opacity-100'
            }`
          : ''
      }`}
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        className="size-5"
        fill={on ? 'currentColor' : 'none'}
        stroke="currentColor"
        strokeWidth="2"
        strokeLinejoin="round"
      >
        <path d="M6 3h12v18l-6-4-6 4z" />
      </svg>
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
    <fieldset className="flex rounded-md border border-neutral-700 p-0.5 text-sm">
      <legend className="sr-only">View</legend>
      {(['wall', 'list'] as const).map((option) => (
        <label
          key={option}
          data-testid={`W-SOON-01.view-${option}`}
          className={`cursor-pointer rounded px-3 py-1 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-rose-400 ${
            view === option ? 'bg-rose-950 text-neutral-100' : 'text-neutral-300'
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
      className="flex gap-2 overflow-x-auto pr-10 pb-2 max-md:[mask-image:linear-gradient(to_right,black_calc(100%-3rem),transparent)] md:flex-wrap md:overflow-visible md:pr-0"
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
            className={`shrink-0 rounded-full border px-3 py-1 text-sm ${
              on
                ? 'border-rose-400 bg-rose-950 text-rose-200'
                : 'border-neutral-700 hover:bg-neutral-800'
            }`}
          >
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
    <section aria-labelledby={id} className="space-y-3">
      <div className="flex items-baseline gap-3 border-b border-neutral-800 pb-2">
        <h2 id={id} className="text-xl font-bold">
          {month.title}
        </h2>
        <span className="font-mono text-xs tracking-widest text-neutral-400 uppercase">
          {count}
        </span>
      </div>
      {view === 'wall' ? (
        <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
          {month.films.map((film) => (
            <li key={film.id} data-testid={`W-SOON-01.film-${film.id}`}>
              <WallCard film={film} bookmark={bookmark} />
            </li>
          ))}
        </ul>
      ) : (
        <ul className="divide-y divide-neutral-800">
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

/** The marquee date on a poster: weekday and day, in the poster's corner. */
function DateTile({ film }: { film: Film }) {
  const date = calendarDate(film.release_date);
  if (!date) return null;
  return (
    <span
      aria-hidden="true"
      className={`absolute top-2 left-2 flex flex-col items-center rounded bg-neutral-950/85 px-2 py-1 font-mono leading-tight ${
        film.turkish_date ? 'border border-rose-400' : 'border border-dashed border-neutral-500'
      }`}
    >
      <span className="text-[10px] tracking-widest text-neutral-300 uppercase">{date.weekday}</span>
      <span className="text-lg font-bold">{date.day}</span>
      <span className="text-[10px] tracking-widest text-neutral-300 uppercase">{date.month}</span>
    </span>
  );
}

function DateLine({ film }: { film: Film }) {
  const date = calendarDate(film.release_date);
  return (
    <span className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-neutral-300">
      <span>{date?.full ?? film.release_date}</span>
      {!film.turkish_date && (
        <span
          data-testid={`W-SOON-01.film-${film.id}.worldwide`}
          className="rounded border border-neutral-600 px-1 font-mono text-[10px] tracking-widest text-neutral-300 uppercase"
        >
          Worldwide date
        </span>
      )}
    </span>
  );
}

function WallCard({ film, bookmark }: { film: Film; bookmark: BookmarkOf }) {
  const poster = tmdbImage(film.poster_path, 'w342');
  // The bookmark sits over the poster but outside the link, so pressing it stays on this page.
  // With a mouse it shows on hover or focus, and always once the film is on the watchlist; on
  // touch screens it is always there (design: W-SOON-01.wall-desktop, .phone-always-visible).
  return (
    <div className="group/card relative">
      <Link to={`/film/${film.id}`} className="group block space-y-1">
        <span className="relative block">
          {poster ? (
            <img
              src={poster}
              alt=""
              className="aspect-[2/3] w-full rounded-md object-cover group-hover:opacity-80"
            />
          ) : (
            <span className="flex aspect-[2/3] w-full items-center justify-center rounded-md border border-neutral-700 bg-neutral-900 p-2 text-center text-sm font-bold text-neutral-300">
              {film.title}
            </span>
          )}
          <DateTile film={film} />
        </span>
        <span className="line-clamp-2 block font-semibold group-hover:underline">{film.title}</span>
        {film.genres.length > 0 && (
          <span className="block text-sm text-neutral-400">{film.genres.join(', ')}</span>
        )}
        <DateLine film={film} />
      </Link>
      {bookmark(film, 'poster')}
    </div>
  );
}

function ListRow({ film, bookmark }: { film: Film; bookmark: BookmarkOf }) {
  const poster = tmdbImage(film.poster_path, 'w185');
  return (
    <div className="flex items-center gap-4">
      <Link to={`/film/${film.id}`} className="group flex min-w-0 flex-1 items-center gap-4 py-3">
        {poster ? (
          <img src={poster} alt="" className="aspect-[2/3] w-14 shrink-0 rounded object-cover" />
        ) : (
          <span className="aspect-[2/3] w-14 shrink-0 rounded border border-neutral-700 bg-neutral-900" />
        )}
        <span className="min-w-0 space-y-1">
          <span className="block font-semibold group-hover:underline">{film.title}</span>
          {film.genres.length > 0 && (
            <span className="block text-sm text-neutral-400">{film.genres.join(', ')}</span>
          )}
          <DateLine film={film} />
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
      <div className="flex items-center gap-4">
        <p className="text-neutral-300">Couldn’t load more films.</p>
        <button
          type="button"
          onClick={loadMore}
          className="rounded-md bg-rose-700 px-4 py-2 font-semibold hover:bg-rose-600"
        >
          Try again
        </button>
      </div>
    );
  }
  if (!wall.hasMore) {
    return <p className="text-center text-neutral-400">That’s everything announced so far.</p>;
  }
  return (
    <div ref={sentinel} className="flex justify-center">
      <button
        type="button"
        onClick={loadMore}
        className="rounded-md border border-neutral-700 px-4 py-2 font-semibold hover:bg-neutral-800"
      >
        Load more
      </button>
    </div>
  );
}

function Empty({ genreName, reset }: { genreName: string | null; reset: () => void }) {
  if (genreName === null) {
    return (
      <section className="space-y-2 py-12 text-center">
        <h2 className="text-xl font-bold">Nothing announced yet</h2>
        <p className="text-neutral-400">New films appear here as their release dates are set.</p>
      </section>
    );
  }
  return (
    <section className="space-y-3 py-12 text-center">
      <h2 className="text-xl font-bold">No {genreName.toLowerCase()} coming soon</h2>
      <p className="text-neutral-400">Nothing in this genre is announced yet.</p>
      <button
        type="button"
        data-testid="W-SOON-01.show-all"
        onClick={reset}
        className="font-semibold text-rose-400 underline underline-offset-4"
      >
        Show all genres
      </button>
    </section>
  );
}
