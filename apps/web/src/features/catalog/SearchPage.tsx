import type { Schemas } from '@solaris/api-types';
import { useEffect, useId, useRef, useState } from 'react';
import { Link, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import Dialog from '../identity/Dialog.tsx';
import { ApiError } from '../../api/errors.ts';
import Icon from '../../design/Icon.tsx';
import PersonArt from '../../design/PersonArt.tsx';
import PosterArt from '../../design/PosterArt.tsx';
import { buttonClass, chipClass, linkClass } from '../../design/styles.ts';
import { useCombobox } from './combobox.ts';
import { tmdbImage } from './data.ts';
import { useKeep, useKept } from './kept.ts';
import { roleOf, searchByRole, searchPeople, useTypedSearch } from './people.ts';
import { Message, TmdbAttribution } from './parts.tsx';

/** The small labels over a group: "FILMS", "GENRES · ANY OF". */
const labelClass = 'font-mono text-[10px] font-medium tracking-[.08em] text-tertiary uppercase';
const fieldClass =
  'h-11 w-full rounded-[10px] border border-outline-strong bg-surface-1 px-3 text-[15px] placeholder:text-sm placeholder:text-tertiary focus:border-accent-text focus:ring-1 focus:ring-accent-text focus:outline-none aria-invalid:border-danger-text';

type FilmCard = Schemas['FilmCardDto'];
type PersonCard = Schemas['PersonCardDto'];

/** The filters the address carries, in the order the API requests use. */
const FILTERS = ['genre', 'year_from', 'year_to', 'director', 'actor'] as const;

/** `GET /api/films` for the address' search and filters, at `page` (1 is left out). */
function filmsPath(params: URLSearchParams, page: number): string {
  const query = new URLSearchParams();
  for (const key of ['q', ...FILTERS]) {
    const value = params.get(key);
    if (value) query.set(key, value);
  }
  if (page > 1) query.set('page', String(page));
  const text = query.toString();
  return text ? `/api/films?${text}` : '/api/films';
}

type Results =
  | { status: 'loading' }
  | { status: 'error' }
  /** The server refused the filters (422): trying again cannot help. */
  | { status: 'invalid' }
  | {
      status: 'ok';
      films: FilmCard[];
      people: PersonCard[];
      page: number;
      hasMore: boolean;
      moreFailed: boolean;
    };

/**
 * W-SEARCH-02: results for a search, with the filters (FR-05.5, FR-05.6, UC-05.1). Everything
 * lives in the address (`/search?q=par&genre=18%2C35&year_from=2000&director=1`), so a result
 * can be shared and Back works. A film has any of the genres. From 1280 px the filters are a panel beside
 * the results; below, a button opens them in a dialog and the active ones show as chips. Public.
 */
export default function SearchPage() {
  const [params, setParams] = useSearchParams();
  const q = params.get('q')?.trim() ?? '';
  const firstPage = filmsPath(params, 1);
  const [attempt, setAttempt] = useState(0);
  const key = `${firstPage}#${attempt}`;
  const [results, setResults] = useState<{ key: string; state: Results } | null>(null);

  const kept = useKept<Results>(firstPage);
  const known = results?.key === key || (attempt === 0 && kept !== null);

  useEffect(() => {
    if (known) return;
    const controller = new AbortController();
    const signal = controller.signal;
    Promise.all([
      api<Schemas['FilmCardsDto']>(firstPage, { signal }),
      q ? searchPeople(q, signal) : Promise.resolve([]),
    ])
      .then(([films, people]) =>
        setResults({
          key,
          state: {
            status: 'ok',
            films: films.films,
            people,
            page: films.page,
            hasMore: films.has_more,
            moreFailed: false,
          },
        }),
      )
      .catch((failure: unknown) => {
        if (signal.aborted) return;
        const refused = failure instanceof ApiError && failure.code === 'validation';
        setResults({ key, state: { status: refused ? 'invalid' : 'error' } });
      });
    return () => controller.abort();
  }, [firstPage, q, key, known]);

  const state: Results =
    results?.key === key ? results.state : ((attempt === 0 ? kept : null) ?? { status: 'loading' });
  useKeep(firstPage, state.status === 'ok' ? state : null);

  async function loadMore() {
    if (state.status !== 'ok') return;
    try {
      const next = await api<Schemas['FilmCardsDto']>(filmsPath(params, state.page + 1));
      setResults({
        key,
        state: {
          ...state,
          films: [...state.films, ...next.films],
          page: next.page,
          hasMore: next.has_more,
          moreFailed: false,
        },
      });
    } catch {
      // The films already shown stay.
      setResults({ key, state: { ...state, moreFailed: true } });
    }
  }

  function update(change: (next: URLSearchParams) => void) {
    const next = new URLSearchParams(params);
    change(next);
    setParams(next);
  }

  const clearFilters = () => update((next) => FILTERS.forEach((key) => next.delete(key)));
  const filtered = FILTERS.some((key) => params.get(key));
  const genres = useGenres();
  const names = {
    director: usePersonName(params.get('director'), 'Director'),
    actor: usePersonName(params.get('actor'), 'Actor'),
  };
  const filters = { params, update, genres, names };

  return (
    <div
      data-testid="W-SEARCH-02"
      className="-mx-4 flex flex-1 flex-col lg:-mx-8 xl:grid xl:grid-cols-[272px_minmax(0,1fr)]"
    >
      <section
        aria-labelledby="filters-heading"
        className="hidden flex-col gap-[18px] border-r border-surface-2 p-5 xl:flex"
      >
        <div className="flex h-10 items-center justify-between">
          <h2 id="filters-heading" className="text-2xl">
            Filters
          </h2>
          {filtered && (
            <button
              type="button"
              aria-label="Clear all filters"
              onClick={clearFilters}
              className={`${linkClass} h-10 cursor-pointer text-sm`}
            >
              Clear all
            </button>
          )}
        </div>
        <Filters {...filters} />
      </section>
      <div className="flex min-w-0 flex-1 flex-col gap-[18px] px-4 pt-2 pb-6 lg:p-6">
        <h1 className="text-4xl [overflow-wrap:anywhere] max-lg:sr-only">
          {q ? `Results for “${q}”` : 'Browse films'}
        </h1>
        <FilterBar {...filters} clear={clearFilters} showText={showText(state)} />
        {state.status === 'loading' && <Skeleton />}
        {state.status === 'invalid' && (
          <Message icon="error" title="These filters cannot be used.">
            {filtered && <ClearFilters clear={clearFilters} />}
          </Message>
        )}
        {state.status === 'error' && (
          <Message
            icon="cloud_off"
            title="Couldn’t load results"
            text="Check your connection and try again."
          >
            {filtered && <ClearFilters clear={clearFilters} />}
            <button
              type="button"
              onClick={() => setAttempt((n) => n + 1)}
              className={buttonClass()}
            >
              Try again
            </button>
          </Message>
        )}
        {state.status === 'ok' && (
          <>
            {state.people.length > 0 && <People people={state.people} />}
            {state.films.length > 0 ? (
              <Films films={state.films} />
            ) : filtered ? (
              <Message
                icon="search_off"
                title="No films match"
                testId="W-SEARCH-02.no-film-matches"
              >
                <ClearFilters clear={clearFilters} />
              </Message>
            ) : (
              state.people.length === 0 && (
                <Message
                  icon="search_off"
                  title={`Nothing for “${q}”`}
                  text="Check the spelling, or search for a director or actor."
                  testId="W-SEARCH-02.no-results"
                />
              )
            )}
            {state.films.length > 0 && (
              <div className="flex flex-col items-center gap-2 pt-2 pb-6">
                <p className="font-mono text-[11px] font-medium text-tertiary uppercase">
                  {state.films.length === 1 ? '1 film shown' : `${state.films.length} films shown`}
                </p>
                {state.hasMore && (
                  <>
                    {state.moreFailed && (
                      <p role="status" className="text-sm text-secondary">
                        Couldn’t load more films.
                      </p>
                    )}
                    <button
                      type="button"
                      onClick={loadMore}
                      className={`${buttonClass('secondary', 'small')} h-11`}
                    >
                      {state.moreFailed ? 'Try again' : 'Load more'}
                    </button>
                  </>
                )}
              </div>
            )}
          </>
        )}
        <TmdbAttribution screenId="W-SEARCH-02" />
      </div>
    </div>
  );
}

const gridClass = 'grid grid-cols-3 gap-x-3.5 gap-y-[18px] md:grid-cols-5';

/** Cards in the shape of the films to come. */
function Skeleton() {
  return (
    <div role="status">
      <span className="sr-only">Loading…</span>
      <div aria-hidden="true" className={gridClass}>
        {Array.from({ length: 10 }, (_, n) => (
          <span key={n} className="flex flex-col gap-1.5">
            <span className="aspect-[2/3] rounded-[6px] bg-surface-2" />
            <span className="h-3 w-4/5 rounded-xs bg-surface-2" />
            <span className="h-2.5 w-2/5 rounded-xs bg-surface-2" />
          </span>
        ))}
      </div>
    </div>
  );
}

function ClearFilters({ clear }: { clear: () => void }) {
  return (
    <button type="button" onClick={clear} className={buttonClass('secondary')}>
      Clear filters
    </button>
  );
}

function People({ people }: { people: PersonCard[] }) {
  return (
    <section aria-labelledby="people-heading" className="flex flex-col gap-2.5">
      <h2 id="people-heading" className={`${labelClass} text-[11px]`}>
        People
      </h2>
      <ul className="-m-1 no-scrollbar flex gap-4 overflow-x-auto p-1">
        {people.map((p) => (
          <li key={p.id} className="w-24 shrink-0">
            <Link
              to={`/person/${p.id}`}
              data-testid={`W-SEARCH-02.person.${p.id}`}
              className="group flex flex-col items-center gap-1.5 rounded-s text-center focus-visible:outline-2 focus-visible:outline-accent-text"
            >
              <PersonArt
                src={tmdbImage(p.profile_path, 'w185')}
                name={p.name}
                className="size-20 rounded-full"
                iconClass="size-[26px]"
                textClass="text-xs"
              />
              <span className="text-[13px] leading-[17px] font-semibold group-hover:underline">
                {p.name}
              </span>
              <span className="font-mono text-[10px] font-medium tracking-[.06em] text-secondary uppercase">
                {roleOf(p)}
              </span>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Films({ films }: { films: FilmCard[] }) {
  return (
    <section aria-labelledby="films-heading" className="flex flex-col gap-2.5">
      <h2 id="films-heading" className={`${labelClass} text-[11px]`}>
        Films
      </h2>
      <ul className={gridClass}>
        {films.map((film) => (
          <li key={film.id} className="min-w-0">
            <Link
              to={`/film/${film.id}`}
              data-testid={`W-SEARCH-02.film.${film.id}`}
              className="group flex flex-col gap-[5px] rounded-[6px] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
            >
              <PosterArt
                src={tmdbImage(film.poster_path, 'w342')}
                title={film.title}
                year={film.release_year}
              />
              <span
                title={film.title}
                className="line-clamp-2 text-sm leading-[18px] font-semibold group-hover:underline"
              >
                {film.title}
              </span>
              {film.release_year != null && (
                <span className="text-xs text-tertiary">{film.release_year}</span>
              )}
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}

interface FiltersProps {
  params: URLSearchParams;
  update: (change: (next: URLSearchParams) => void) => void;
  genres: Schemas['GenreDto'][];
  /** The chosen people's names, for their chips. */
  names: { director: string; actor: string };
}

/** Every genre; empty while loading or when it failed. */
function useGenres(): Schemas['GenreDto'][] {
  const [genres, setGenres] = useState<Schemas['GenreDto'][]>([]);
  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['GenreDto'][]>('/api/genres', { signal: controller.signal })
      .then(setGenres)
      .catch(() => {});
    return () => controller.abort();
  }, []);
  return genres;
}

const selectedGenres = (params: URLSearchParams) =>
  (params.get('genre') ?? '').split(',').filter(Boolean);

function toggleGenre(params: URLSearchParams, id: string) {
  const selected = selectedGenres(params);
  const next = selected.includes(id) ? selected.filter((g) => g !== id) : [...selected, id];
  if (next.length > 0) params.set('genre', next.join(','));
  else params.delete('genre');
}

/** What the button that closes the filter dialog says about the results behind it. */
function showText(state: Results): string {
  if (state.status !== 'ok') return 'Show films';
  const count = state.films.length;
  // The API gives no total, only that there are more.
  if (state.hasMore) return `Show ${count}+ films`;
  return count === 1 ? 'Show 1 film' : `Show ${count} films`;
}

/** The active filters as chips: the years are one filter, each genre is its own. */
function activeFilters({ params, genres, names }: FiltersProps) {
  const chips = selectedGenres(params).map((id) => ({
    key: `genre-${id}`,
    text: genres.find((genre) => String(genre.id) === id)?.name ?? `Genre ${id}`,
    remove: (next: URLSearchParams) => toggleGenre(next, id),
  }));
  const from = params.get('year_from');
  const to = params.get('year_to');
  if (from || to) {
    chips.push({
      key: 'years',
      text: from && to ? `${from}–${to}` : from ? `From ${from}` : `Until ${to}`,
      remove: (next) => {
        next.delete('year_from');
        next.delete('year_to');
      },
    });
  }
  for (const role of ['director', 'actor'] as const) {
    if (params.get(role)) {
      chips.push({ key: role, text: names[role], remove: (next) => next.delete(role) });
    }
  }
  return chips;
}

/** Below 1280 px: the button that opens the filters, and the active ones as removable chips. */
function FilterBar({
  clear,
  showText,
  ...filters
}: FiltersProps & { clear: () => void; showText: string }) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const chips = activeFilters(filters);

  return (
    <div className="flex flex-wrap items-center gap-2 xl:hidden">
      <button
        ref={button}
        type="button"
        data-testid="W-SEARCH-02.filters"
        aria-haspopup="dialog"
        aria-label={chips.length > 0 ? `Filters, ${chips.length} active` : 'Filters'}
        onClick={() => setOpen(true)}
        className={`${chipClass(chips.length > 0)} h-10 cursor-pointer px-3`}
      >
        <Icon name="tune" className="size-[18px]" />
        {chips.length > 0 ? `Filters · ${chips.length}` : 'Filters'}
      </button>
      {chips.length > 0 && (
        <>
          <ul aria-label="Active filters" className="contents">
            {chips.map((chip) => (
              <li key={chip.key} className="max-w-full">
                <button
                  type="button"
                  aria-label={`Remove filter ${chip.text}`}
                  onClick={() => {
                    filters.update(chip.remove);
                    // The chip is gone: the focus stays in the bar.
                    button.current?.focus();
                  }}
                  className="flex h-10 max-w-full cursor-pointer items-center gap-1.5 rounded-full border border-outline-strong bg-surface-2 pr-2.5 pl-3 text-sm font-semibold hover:bg-surface-3 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
                >
                  <span className="truncate">{chip.text}</span>
                  <Icon name="close" className="size-[18px] text-secondary" />
                </button>
              </li>
            ))}
          </ul>
          <button
            type="button"
            data-testid="W-SEARCH-02.clear-filters"
            onClick={() => {
              clear();
              button.current?.focus();
            }}
            className={`${linkClass} h-10 cursor-pointer px-2 text-sm`}
          >
            Clear all
          </button>
        </>
      )}
      {open && (
        <Dialog
          title="Filters"
          testId="W-SEARCH-02.filter-dialog"
          onClose={() => setOpen(false)}
          closable
          drawer
        >
          <div className="-mx-2 flex min-h-0 flex-1 flex-col gap-[18px] overflow-y-auto px-2 pb-2">
            <Filters {...filters} />
          </div>
          <div className="flex gap-2">
            {chips.length > 0 && (
              <button
                type="button"
                data-testid="W-SEARCH-02.filter-dialog.clear"
                onClick={(event) => {
                  clear();
                  // This button is gone with the last filter: the focus stays in the dialog.
                  (event.currentTarget.nextElementSibling as HTMLElement | null)?.focus();
                }}
                className={buttonClass('secondary')}
              >
                Clear all
              </button>
            )}
            <button
              type="button"
              data-testid="W-SEARCH-02.filter-dialog.show"
              onClick={() => setOpen(false)}
              className={`${buttonClass()} flex-1`}
            >
              {showText}
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}

function Filters({ params, update, genres, names }: FiltersProps) {
  const selected = selectedGenres(params);

  return (
    <>
      <div className="flex flex-col gap-2">
        <p className={labelClass}>Genres · any of</p>
        <div className="flex flex-wrap gap-1.5">
          {genres.map((genre) => {
            const id = String(genre.id);
            const on = selected.includes(id);
            return (
              <button
                key={genre.id}
                type="button"
                data-testid={`W-SEARCH-02.genre.${genre.id}`}
                aria-pressed={on}
                onClick={() => update((next) => toggleGenre(next, id))}
                className={`${chipClass(on)} cursor-pointer gap-1 px-3 text-[13px]`}
              >
                {on && <Icon name="check" className="-ml-1 size-4" />}
                {genre.name}
              </button>
            );
          })}
        </div>
      </div>
      <Years params={params} update={update} />
      <PersonFilter
        role="director"
        label="Director"
        name={names.director}
        params={params}
        update={update}
      />
      <PersonFilter role="actor" label="Actor" name={names.actor} params={params} update={update} />
    </>
  );
}

/** The years the API takes: `FILTER_YEARS` in `crates/catalog/src/domain.rs`. */
const FIRST_YEAR = 1870;
const LAST_YEAR = 2100;

/** What is wrong with a typed range; `null` for a good one. An empty field is no limit. */
function yearsError(from: string, to: string): string | null {
  const good = (year: string) =>
    year === '' || (/^\d{4}$/.test(year) && +year >= FIRST_YEAR && +year <= LAST_YEAR);
  if (!good(from) || !good(to)) return `Enter years between ${FIRST_YEAR} and ${LAST_YEAR}.`;
  return from !== '' && to !== '' && +from > +to ? 'From must not be after To.' : null;
}

/**
 * The release year range. Typed years count on "Apply years", on Enter and when the focus leaves
 * the fields, so closing the filter dialog does not lose them. A range that cannot be is refused
 * here and not sent.
 */
function Years({ params, update }: Pick<FiltersProps, 'params' | 'update'>) {
  const id = useId();
  const active = { from: params.get('year_from') ?? '', to: params.get('year_to') ?? '' };
  const [from, setFrom] = useState(active.from);
  const [to, setTo] = useState(active.to);
  const [error, setError] = useState<string | null>(null);
  // The fields follow the address: a removed chip, "Clear all", or Back.
  const [seen, setSeen] = useState(active);
  if (seen.from !== active.from || seen.to !== active.to) {
    setSeen(active);
    setFrom(active.from);
    setTo(active.to);
    setError(null);
  }

  function apply() {
    const typed = { from: from.trim(), to: to.trim() };
    const wrong = yearsError(typed.from, typed.to);
    setError(wrong);
    if (wrong || (typed.from === active.from && typed.to === active.to)) return;
    update((p) => {
      for (const [key, value] of [
        ['year_from', typed.from],
        ['year_to', typed.to],
      ] as const) {
        if (value) p.set(key, value);
        else p.delete(key);
      }
    });
  }

  return (
    <form
      className="flex flex-col gap-2.5"
      onSubmit={(event) => {
        event.preventDefault();
        apply();
      }}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) apply();
      }}
    >
      <p className={labelClass}>Release year</p>
      <div className="flex items-center gap-2">
        <label className="sr-only" htmlFor={`${id}-from`}>
          From year
        </label>
        <input
          id={`${id}-from`}
          inputMode="numeric"
          maxLength={4}
          placeholder="From"
          value={from}
          onChange={(e) => setFrom(e.target.value)}
          aria-invalid={error !== null}
          aria-describedby={error ? `${id}-error` : undefined}
          className={fieldClass}
        />
        <span aria-hidden="true" className="text-tertiary">
          –
        </span>
        <label className="sr-only" htmlFor={`${id}-to`}>
          To year
        </label>
        <input
          id={`${id}-to`}
          inputMode="numeric"
          maxLength={4}
          placeholder="To"
          value={to}
          onChange={(e) => setTo(e.target.value)}
          aria-invalid={error !== null}
          aria-describedby={error ? `${id}-error` : undefined}
          className={fieldClass}
        />
      </div>
      {error && (
        <p id={`${id}-error`} role="alert" className="text-sm text-danger-text">
          {error}
        </p>
      )}
      <button
        type="submit"
        className={`${buttonClass('secondary', 'small')} h-9 self-start px-3 text-[13px]`}
      >
        Apply years
      </button>
    </form>
  );
}

/** Names of people picked in this tab, so a chip does not ask the API again. */
const knownNames = new Map<string, string>();

/** The name of the person in a filter: `label #id` until it is known. */
function usePersonName(chosen: string | null, label: string): string {
  const [loaded, setLoaded] = useState<{ id: string; name: string } | null>(null);

  useEffect(() => {
    if (!chosen || knownNames.has(chosen)) return;
    const controller = new AbortController();
    api<Schemas['PersonPageDto']>(`/api/people/${encodeURIComponent(chosen)}`, {
      signal: controller.signal,
    })
      .then((person) => {
        knownNames.set(chosen, person.name);
        setLoaded({ id: chosen, name: person.name });
      })
      .catch(() => {});
    return () => controller.abort();
  }, [chosen]);

  if (!chosen) return '';
  return knownNames.get(chosen) ?? (loaded?.id === chosen ? loaded.name : `${label} #${chosen}`);
}

function PersonFilter({
  role,
  label,
  name,
  params,
  update,
}: {
  role: 'director' | 'actor';
  label: string;
  name: string;
  params: URLSearchParams;
  update: (change: (next: URLSearchParams) => void) => void;
}) {
  const listId = useId();
  const inputId = useId();
  const chosen = params.get(role);
  const [text, setText] = useState('');
  const found = useTypedSearch(text, searchByRole[role]);
  const list = useCombobox();
  const picked = useRef(false);

  if (chosen) {
    return (
      <div className="flex flex-col gap-2">
        <p className={labelClass}>{label}</p>
        <button
          type="button"
          aria-label={`Remove ${role} ${name}`}
          ref={(chip) => {
            // The field just picked from is gone: the focus goes on to its chip.
            if (chip && picked.current) chip.focus();
            picked.current = false;
          }}
          onClick={() => update((p) => p.delete(role))}
          className="flex h-9 max-w-full cursor-pointer items-center gap-1.5 self-start rounded-full border border-outline-strong bg-surface-2 pr-2.5 pl-1.5 text-[13px] font-semibold hover:bg-surface-3 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
        >
          <span className="grid size-6 shrink-0 place-items-center rounded-full bg-surface-3 text-secondary">
            <Icon name="person" className="size-4" />
          </span>
          <span className="truncate">{name}</span>
          <Icon name="close" className="size-4 text-secondary" />
        </button>
      </div>
    );
  }

  const people = found.status === 'ok' ? found.data.slice(0, 8) : [];
  const open = list.open && found.status === 'ok';

  function pick(person: PersonCard) {
    picked.current = true;
    knownNames.set(String(person.id), person.name);
    setText('');
    list.close();
    update((next) => next.set(role, String(person.id)));
  }

  return (
    <div className="relative flex flex-col gap-2">
      <label htmlFor={inputId} className={labelClass}>
        {label}
      </label>
      <Icon
        name="search"
        className="pointer-events-none absolute top-[35px] left-3 size-5 text-secondary"
      />
      <input
        id={inputId}
        type="search"
        role="combobox"
        aria-expanded={open}
        aria-controls={listId}
        aria-autocomplete="list"
        aria-activedescendant={
          open && list.active >= 0 && list.active < people.length
            ? `${listId}-${list.active}`
            : undefined
        }
        placeholder={`Search ${role}s`}
        value={text}
        maxLength={100}
        onChange={(e) => {
          setText(e.target.value);
          list.show();
        }}
        onFocus={list.show}
        onBlur={list.close}
        onKeyDown={(event) => list.onKey(event, people.length, (n) => pick(people[n]))}
        className={`${fieldClass} pl-10`}
      />
      {open && people.length === 0 && (
        <p role="status" className="text-sm text-secondary">
          Nobody found for “{text.trim()}”
        </p>
      )}
      {open && people.length > 0 && (
        <ul
          id={listId}
          role="listbox"
          aria-label={`${label} suggestions`}
          className="absolute top-full z-10 mt-1 w-full overflow-hidden rounded-m bg-surface-3 py-1 shadow-[0_20px_50px_rgba(0,0,0,.65)]"
        >
          {people.map((p, n) => (
            <li
              key={p.id}
              id={`${listId}-${n}`}
              role="option"
              aria-selected={n === list.active}
              onMouseDown={(event) => {
                // Before the field loses the focus and closes the list.
                event.preventDefault();
                pick(p);
              }}
              className={`flex min-h-11 cursor-pointer items-center justify-between gap-2 px-3 text-sm ${
                n === list.active ? 'bg-outline-subtle' : 'hover:bg-outline-subtle'
              }`}
            >
              <span>{p.name}</span>
              <span className="text-xs text-tertiary">{roleOf(p)}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
