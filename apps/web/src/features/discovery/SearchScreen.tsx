import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useRef, useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router';
import { useKeptPlace } from '../../app/kept.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  Button,
  Chip,
  cx,
  Dialog,
  EmptyState,
  ErrorState,
  FilmLink,
  Icon,
  Menu,
  PersonLink,
  PosterCard,
  PosterSkeleton,
  Segmented,
  Skeleton,
  tmdbImage,
  useLayout,
  useMediaQuery,
} from '../../design/index.ts';
import {
  type FilmStateItem,
  type FilmStates,
  useFilmStates,
  watchedLabel,
} from '../profile/filmStates.ts';
import { personInitials, useApi, useMember } from './data.ts';
import { FilmMenu, QuickActions } from './film/QuickActions.tsx';
import { useFocusNew } from './focus.ts';
import { roleOf } from './people.ts';
import { Filters, PersonChip } from './search/Filters.tsx';
import {
  filterCount,
  type Genre,
  readQuery,
  rememberSearch,
  type SearchQuery,
  SORTS,
  withoutFilters,
  writeQuery,
  yearLabel,
} from './search/query.ts';
import { type FilmPages, useFilmPages } from './search/useFilmPages.ts';

type Card = Schemas['FilmCardDto'];

const BLEED = { bleed: true } as const;
const PLAIN = {} as const;

/**
 * W-SEARCH-02 · Search results (FR-05.5, FR-05.6), open to guests. The words and filters live in
 * the address, so a result can be shared; Back shows the same films at the same place. From
 * 1280 px the filters are a side panel; below, a "Filters · n" button opens them in a sheet and
 * the active ones show as removable chips. People match by name only; filters narrow the films.
 */
export default function SearchScreen() {
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const layout = useLayout();
  const member = useMember();
  const query = readQuery(params);
  const [sheet, setSheet] = useState(false);
  const [genres] = useApi<Genre[]>('/api/genres', { keep: true });
  const genreList = genres.status === 'ok' ? genres.data : genres.status === 'loading' ? null : [];

  const filters = filterCount(query);
  const searching = query.q !== '' || filters > 0;
  const { state: films, loadMore, retry } = useFilmPages(query, searching);
  const [people] = useApi<Schemas['PersonCardDto'][]>(
    query.q ? `/api/people?q=${encodeURIComponent(query.q)}` : null,
    { keep: true },
  );
  const shownPeople = query.q && people.status === 'ok' ? people.data : [];
  // BG-PROF-09: watched marks for every page of results, in one call per page.
  const states = useFilmStates(
    member,
    films.status === 'ok' ? films.films.map((film) => film.id) : [],
  );

  useKeptPlace();

  // For a control that goes away with its press (a chip, Try again, Clear filters).
  const heading = useRef<HTMLHeadingElement>(null);
  const focusHeading = () => heading.current?.focus({ preventScroll: true });

  const go = (next: SearchQuery) => navigate(writeQuery(next), { replace: true });
  const wide = layout === 'wide';
  const desktop = wide || layout === 'compact';
  // From 1280 px the filter panel runs from the top bar to the bottom, flush with the sidebar.
  useShellOptions(wide ? BLEED : PLAIN);

  const filtersPanel = <Filters query={query} genres={genreList} onChange={go} />;
  const phone = layout === 'phone';
  // The toolbar row: below 1280 px it always holds Filters; from 1280 px only active chips.
  const toolbar = !wide || filters > 0;
  const sortLabel = SORTS.find((sort) => sort.value === query.sort)?.label ?? 'Relevance';
  const sortMenu = (
    <Menu
      label={`Sort: ${sortLabel}`}
      testId="W-SEARCH-02.sort"
      align="end"
      buttonClassName="flex min-h-11 items-center gap-1.5 rounded-full border border-outline-subtle px-4 type-label-l text-text-primary hover:bg-surface-2"
      button={
        <>
          <Icon name="sort" size={18} />
          {sortLabel}
          <Icon name="expand_more" size={18} />
        </>
      }
      entries={SORTS.map((sort) => ({
        kind: 'button' as const,
        label: sort.label,
        icon: sort.value === query.sort ? 'check' : undefined,
        testId: `W-SEARCH-02.sort.${sort.value}`,
        onSelect: () => go({ ...query, sort: sort.value }),
      }))}
    />
  );
  const viewToggle = (
    <div className="w-24">
      <Segmented
        label="View"
        hideLabel
        iconOnly
        size="s"
        options={[
          { value: 'grid', label: 'Grid', icon: 'grid_view' },
          { value: 'list', label: 'List', icon: 'view_list' },
        ]}
        value={query.view}
        onChange={(view) => go({ ...query, view })}
        testId="W-SEARCH-02.view"
      />
    </div>
  );

  return (
    <div
      data-testid="W-SEARCH-02"
      className={cx('grid min-w-0 gap-6', wide && 'grid-cols-[17rem_minmax(0,1fr)] gap-0')}
    >
      <title>{query.q ? `${query.q} · Search · Solaris` : 'Search · Solaris'}</title>
      {wide && (
        <aside aria-labelledby="filters-heading" className="border-r border-surface-2 bg-surface-1">
          <div className="sticky top-16 flex max-h-[calc(100dvh-4rem)] flex-col gap-5 overflow-y-auto px-5 py-6">
            <div className="flex items-center justify-between gap-3">
              <h2 id="filters-heading" className="type-display-s text-text-primary">
                Filters
              </h2>
              {filters > 0 && (
                <button
                  type="button"
                  onClick={() => {
                    focusHeading();
                    go(withoutFilters(query));
                  }}
                  className="min-h-11 type-label-l text-accent-text underline underline-offset-2"
                >
                  Clear all
                </button>
              )}
            </div>
            {filtersPanel}
          </div>
        </aside>
      )}

      <section
        aria-labelledby="results-heading"
        className={cx('flex min-w-0 flex-col gap-5', wide && 'px-10 py-6')}
      >
        {/* Phones and tablets have no search in the bar on this page (RR-001). */}
        {!desktop && <PhoneField query={query} onSearch={go} />}
        <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
          <h1
            id="results-heading"
            ref={heading}
            tabIndex={-1}
            className={cx(
              'min-w-0 outline-none type-display-m text-text-primary [overflow-wrap:anywhere] laptop-compact:type-display-l',
              phone && 'sr-only',
            )}
          >
            {query.q ? `Results for “${query.q}”` : 'Search'}
          </h1>
          {searching && !phone && <Counts films={films} people={shownPeople.length} />}
          {/* From 1280 px without chips the toggle has no toolbar to sit in (RR-030). */}
          {searching && !toolbar && (
            <div className="ml-auto flex items-center gap-3 self-center">
              {sortMenu}
              {viewToggle}
            </div>
          )}
        </div>

        {toolbar && (
          // Filters, the chips, the count (phones) and the view share one row (RR-030).
          <div data-testid="W-SEARCH-02.toolbar" className="flex flex-wrap items-center gap-2">
            {!wide && (
              <Button
                variant="secondary"
                size="s"
                icon="tune"
                onClick={() => setSheet(true)}
                testId="W-SEARCH-02.filters"
                className={cx(filters > 0 && 'border-accent-text bg-accent-container')}
              >
                {filters > 0 ? `Filters · ${filters}` : 'Filters'}
              </Button>
            )}
            <ActiveChips
              query={query}
              genres={genreList ?? []}
              onChange={(next) => {
                focusHeading();
                go(next);
              }}
            />
            {searching && (
              <div className="ml-auto flex items-center gap-3">
                {phone && <Counts films={films} people={shownPeople.length} />}
                {sortMenu}
                {viewToggle}
              </div>
            )}
          </div>
        )}

        {!searching ? (
          <EmptyState
            icon="search"
            title="Search films and people"
            text="Type a title or a name, or choose a genre."
            testId="W-SEARCH-02.start"
          />
        ) : (
          <>
            {query.q && people.status === 'loading' && <PeopleSkeleton />}
            {shownPeople.length > 0 && <PeopleRow people={shownPeople} />}
            <FilmResults
              films={films}
              query={query}
              genres={genreList ?? []}
              noPeople={!query.q || (people.status === 'ok' && people.data.length === 0)}
              phone={phone}
              member={member}
              states={states}
              onClear={() => {
                focusHeading();
                go(withoutFilters(query));
              }}
              onMore={loadMore}
              onRetry={() => {
                focusHeading();
                retry();
              }}
            />
          </>
        )}
      </section>

      {sheet && !wide && (
        <Dialog
          title="Filters"
          onClose={() => setSheet(false)}
          size="l"
          testId="W-SEARCH-02.filter-sheet"
          actionsInRow
          actions={
            <>
              <Button variant="secondary" onClick={() => go(withoutFilters(query))}>
                Clear all
              </Button>
              <Button variant="primary" onClick={() => setSheet(false)}>
                {films.status === 'ok'
                  ? `Show ${filmTotal(films).text} ${filmTotal(films).one ? 'film' : 'films'}`
                  : 'Show films'}
              </Button>
            </>
          }
        >
          {filtersPanel}
        </Dialog>
      )}
    </div>
  );
}

/** The page's own field on phones and tablets (W-SEARCH-02.tablet-list-view: field with ×). */
function PhoneField({
  query,
  onSearch,
}: {
  query: SearchQuery;
  onSearch: (query: SearchQuery) => void;
}) {
  const [text, setText] = useState(query.q);
  const [shown, setShown] = useState(query.q);
  const field = useRef<HTMLInputElement>(null);
  if (shown !== query.q) {
    setShown(query.q);
    setText(query.q);
  }
  function submit(event: FormEvent) {
    event.preventDefault();
    const words = text.trim();
    if (words) rememberSearch(words);
    onSearch({ ...query, q: words });
  }
  return (
    <form role="search" onSubmit={submit} className="relative flex items-center">
      <Icon
        name="search"
        size={20}
        className="pointer-events-none absolute left-3.5 text-text-secondary"
      />
      <input
        ref={field}
        type="search"
        aria-label="Search films and people"
        placeholder="Search films and people"
        enterKeyHint="search"
        autoComplete="off"
        maxLength={200}
        value={text}
        onChange={(event) => setText(event.target.value)}
        data-testid="W-SEARCH-02.field"
        className="h-12 w-full min-w-0 rounded-m border border-outline-subtle bg-surface-1 pr-12 pl-11 type-body-l text-text-primary placeholder:text-text-tertiary focus:border-accent-text focus:outline-none [&::-webkit-search-cancel-button]:hidden"
      />
      {text && (
        <button
          type="button"
          aria-label="Clear search"
          onClick={() => {
            // The search goes with its words (WDI-010); chosen filters stay.
            setText('');
            field.current?.focus();
            if (query.q) onSearch({ ...query, q: '' });
          }}
          className="absolute right-0.5 grid size-11 place-items-center rounded-full text-text-secondary"
        >
          <Icon name="close" size={20} />
        </button>
      )}
    </form>
  );
}

/** How many films the query has, counted by the server (BG-CAT-03); else what is shown so far. */
function filmTotal(films: FilmPages & { status: 'ok' }): { text: string; one: boolean } {
  if (films.total >= films.films.length && films.total > 0) {
    return { text: String(films.total), one: films.total === 1 };
  }
  return {
    text: `${films.films.length}${films.hasMore ? '+' : ''}`,
    one: films.films.length === 1 && !films.hasMore,
  };
}

function Counts({ films, people }: { films: FilmPages; people: number }) {
  if (films.status === 'loading') {
    return (
      <p data-testid="W-SEARCH-02.count" className="type-mono-s text-text-tertiary">
        Searching…
      </p>
    );
  }
  if (films.status !== 'ok') return null;
  const count = filmTotal(films);
  return (
    <p data-testid="W-SEARCH-02.count" className="type-mono-s text-text-tertiary">
      {count.text} {count.one ? 'film' : 'films'}
      {people > 0 && ` · ${people} ${people === 1 ? 'person' : 'people'}`}
    </p>
  );
}

/** The active filters as removable chips. */
function ActiveChips({
  query,
  genres,
  onChange,
}: {
  query: SearchQuery;
  genres: Genre[];
  onChange: (query: SearchQuery) => void;
}) {
  const years = yearLabel(query.yearFrom, query.yearTo);
  return (
    <>
      {query.genres.map((id) => (
        <Chip
          key={id}
          variant="removable"
          label={genres.find((genre) => genre.id === id)?.name ?? 'Genre'}
          onRemove={() => onChange({ ...query, genres: query.genres.filter((g) => g !== id) })}
        />
      ))}
      {years && (
        <Chip
          variant="removable"
          label={years}
          onRemove={() => onChange({ ...query, yearFrom: null, yearTo: null })}
        />
      )}
      {query.director !== null && (
        <PersonChip
          id={query.director}
          role="Director"
          onRemove={() => onChange({ ...query, director: null })}
        />
      )}
      {query.actor !== null && (
        <PersonChip
          id={query.actor}
          role="Actor"
          onRemove={() => onChange({ ...query, actor: null })}
        />
      )}
    </>
  );
}

/** The people's places while they load (W-SEARCH-02.loading). */
function PeopleSkeleton() {
  return (
    <div aria-hidden="true" className="flex flex-col gap-3">
      <p className="type-mono-s text-text-tertiary">People</p>
      <div className="flex gap-4 overflow-hidden pb-2">
        {[0, 1, 2, 3].map((n) => (
          <span key={n} className="flex w-24 shrink-0 justify-center">
            <Skeleton shape="circle" className="size-20" />
          </span>
        ))}
      </div>
    </div>
  );
}

function PeopleRow({ people }: { people: Schemas['PersonCardDto'][] }) {
  return (
    <section aria-labelledby="people-heading" className="flex flex-col gap-3">
      <h2 id="people-heading" className="type-mono-s text-text-tertiary">
        People
      </h2>
      <ul className="-mx-1 flex gap-4 overflow-x-auto px-1 pb-2">
        {people.map((person) => {
          const photo = tmdbImage(person.profile_path, 'w185');
          return (
            <li key={person.id} className="w-24 shrink-0">
              <PersonLink
                id={person.id}
                testId={`W-SEARCH-02.person.${person.id}`}
                className="group flex flex-col items-center gap-2 text-center"
              >
                {photo ? (
                  <img src={photo} alt="" className="size-20 rounded-full object-cover" />
                ) : (
                  <span className="flex size-20 flex-col items-center justify-center rounded-full border border-outline-subtle bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_6px,var(--color-surface-1)_6px_12px)] type-mono-s text-text-secondary">
                    <Icon name="person" size={24} className="text-text-tertiary" />
                    {personInitials(person.name)}
                  </span>
                )}
                <span className="line-clamp-2 type-label-l text-text-primary group-hover:underline [overflow-wrap:anywhere]">
                  {person.name}
                </span>
                <span className="type-mono-s text-text-tertiary">{roleOf(person)}</span>
              </PersonLink>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function FilmResults({
  films,
  query,
  genres,
  noPeople,
  member,
  states,
  onClear,
  onMore,
  onRetry,
  phone,
}: {
  phone: boolean;
  films: FilmPages;
  query: SearchQuery;
  genres: Genre[];
  noPeople: boolean;
  member: string | null;
  states: FilmStates;
  onClear: () => void;
  onMore: () => void;
  onRetry: () => void;
}) {
  // Phones: three posters a row, as in the app (W-SEARCH-02.phone, RR-030).
  const grid = cx(
    'grid gap-y-6',
    phone ? 'grid-cols-3 gap-x-3' : 'grid-cols-[repeat(auto-fill,minmax(7.5rem,1fr))] gap-x-3.5',
  );
  // The poster actions show on hover and focus; a touch screen would tap them unseen.
  const hover = !useMediaQuery('(pointer: coarse)');
  const list = useRef<HTMLUListElement>(null);
  const newFrom = useFocusNew(
    list,
    films.status === 'ok' ? films.films.length : 0,
    films.status === 'ok' && films.hasMore,
  );
  if (films.status === 'idle') return null;
  if (films.status === 'loading') {
    return (
      <div aria-busy="true" className="flex flex-col gap-3">
        <p role="status" className="sr-only">
          Loading results
        </p>
        {query.view === 'list' ? (
          [0, 1, 2, 3].map((n) => <Skeleton key={n} shape="row" />)
        ) : (
          // Two full rows at every width: the posters after them are cut off.
          <div className={cx(grid, 'auto-rows-[0] grid-rows-[auto_auto] gap-y-0 overflow-hidden')}>
            {Array.from({ length: phone ? 6 : 24 }, (_, n) => (
              <span key={n} className="flex min-h-0 flex-col gap-2 overflow-hidden pb-6">
                <PosterSkeleton size="grid" />
                <Skeleton shape="line" className="w-4/5" />
                <Skeleton shape="line" className="w-2/5" />
              </span>
            ))}
          </div>
        )}
      </div>
    );
  }
  if (films.status === 'error') {
    return (
      <div data-testid="W-SEARCH-02.error">
        <ErrorState
          title="Couldn't load results"
          text="Check your connection and try again."
          onRetry={onRetry}
        />
      </div>
    );
  }
  if (films.films.length === 0) {
    const filters = filterCount(query);
    if (filters > 0) {
      const names = [
        ...query.genres.map((id) => genres.find((genre) => genre.id === id)?.name),
        yearLabel(query.yearFrom, query.yearTo),
      ].filter(Boolean);
      return (
        <EmptyState
          icon="search_off"
          title="No films match"
          text={`Nothing${query.q ? ` for “${query.q}”` : ''}${names.length ? ` with ${names.join(' and ')}` : ''}. Try removing a filter.`}
          action={
            <Button variant="primary" onClick={onClear}>
              Clear filters
            </Button>
          }
          testId="W-SEARCH-02.no-film-matches"
        />
      );
    }
    if (noPeople) {
      return (
        <EmptyState
          icon="search_off"
          title={`Nothing for “${query.q}”`}
          text="Check the spelling, or search for a director or actor."
          testId="W-SEARCH-02.no-results"
        />
      );
    }
    return null;
  }
  const change = (id: number) => (next: Partial<FilmStateItem>) => states.set(id, next);
  return (
    <section aria-labelledby="films-heading" className="flex flex-col gap-3">
      <h2 id="films-heading" className="type-mono-s text-text-tertiary">
        Films
      </h2>
      {query.view === 'list' ? (
        <ul ref={list} className="flex flex-col">
          {films.films.map((film) => (
            <FilmRow
              key={film.id}
              film={film}
              member={member}
              state={states.get(film.id)}
              onChange={change(film.id)}
            />
          ))}
        </ul>
      ) : (
        <ul ref={list} className={grid}>
          {films.films.map((film) => (
            <li key={film.id} className="min-w-0">
              <PosterCard
                film={{ ...film, year: film.release_year }}
                size="grid"
                showTitle
                watched={Boolean(states.get(film.id)?.watched)}
                myRating={states.get(film.id)?.rating ?? undefined}
                testId={`W-SEARCH-02.film.${film.id}`}
                quickActions={
                  hover && (
                    <QuickActions
                      film={{ ...film, year: film.release_year }}
                      member={member}
                      state={states.get(film.id)}
                      onChange={change(film.id)}
                    />
                  )
                }
              />
            </li>
          ))}
        </ul>
      )}
      <div className="flex flex-col items-center gap-3 pt-4">
        <p data-testid="W-SEARCH-02.showing" className="type-mono-s text-text-tertiary uppercase">
          Showing {films.films.length}
          {films.total > films.films.length && ` of ${films.total}`}
        </p>
        {films.more === 'failed' && (
          <p role="alert" className="type-body-m text-danger-text">
            Couldn't load more. Try again.
          </p>
        )}
        {films.hasMore && (
          <Button
            variant="secondary"
            loading={films.more === 'loading'}
            onClick={() => {
              newFrom();
              onMore();
            }}
          >
            Load more
          </Button>
        )}
      </div>
    </section>
  );
}

/**
 * A film in the list view: poster, title and year, the first director (BG-CAT-02, left out when
 * unknown) and genres, and "Watched" / "Watched 2×" (BG-PROF-09); the row opens the film, its ⋮
 * holds Log, the watchlist and Rate.
 */
function FilmRow({
  film,
  member,
  state,
  onChange,
}: {
  film: Card;
  member: string | null;
  state: FilmStateItem | undefined;
  onChange: (change: Partial<FilmStateItem>) => void;
}) {
  const watched = watchedLabel(state);
  const director = film.directors[0]?.name;
  const poster = tmdbImage(film.poster_path, 'w92');
  return (
    <li className="flex items-center gap-1 border-b border-outline-subtle">
      <FilmLink
        id={film.id}
        testId={`W-SEARCH-02.film.${film.id}`}
        className="group flex min-h-24 min-w-0 flex-1 items-center gap-4 py-3"
      >
        <span className="block w-14 shrink-0 overflow-hidden rounded-poster bg-surface-2">
          {poster ? (
            <img src={poster} alt="" loading="lazy" className="aspect-poster w-full object-cover" />
          ) : (
            <span className="grid aspect-poster w-full place-items-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_6px,var(--color-surface-1)_6px_12px)] text-text-tertiary">
              <Icon name="movie" size={18} />
            </span>
          )}
        </span>
        <span className="flex min-w-0 flex-col gap-0.5">
          <span className="type-title-m text-text-primary group-hover:underline [overflow-wrap:anywhere]">
            {film.title}{' '}
            {film.release_year && (
              <span className="type-body-l text-text-tertiary">{film.release_year}</span>
            )}
          </span>
          <span className="truncate type-body-m text-text-secondary">
            {director && (
              <span data-testid={`W-SEARCH-02.film.${film.id}.director`}>{director} · </span>
            )}
            {film.genres.join(', ') || 'No genre listed'}
          </span>
        </span>
        {watched && (
          <span
            data-testid={`W-SEARCH-02.film.${film.id}.watched`}
            className="ml-auto flex shrink-0 items-center gap-1 type-label-m text-success-text"
          >
            <Icon name="check_circle" size={18} />
            {watched}
          </span>
        )}
      </FilmLink>
      <FilmMenu
        film={{ ...film, year: film.release_year }}
        member={member}
        state={state}
        onChange={onChange}
        testId={`W-SEARCH-02.film.${film.id}.more`}
      />
    </li>
  );
}
