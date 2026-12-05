import type { Schemas } from '@solaris/api-types';
import { useEffect, useId, useState } from 'react';
import { Link, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { tmdbImage } from './data.ts';
import { roleOf, searchPeople, useTypedSearch } from './people.ts';
import { TmdbAttribution } from './parts.tsx';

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
  | { status: 'ok'; films: FilmCard[]; people: PersonCard[]; page: number; hasMore: boolean };

/**
 * W-SEARCH-02: results for a search, with the filters (FR-05.5, FR-05.6, UC-05.1). Everything
 * lives in the address (`/search?q=par&genre=18%2C35&year_from=2000&director=1`), so a result
 * can be shared and Back works. Genres must all match. Public.
 */
export default function SearchPage() {
  const [params, setParams] = useSearchParams();
  const q = params.get('q')?.trim() ?? '';
  const firstPage = filmsPath(params, 1);
  const [attempt, setAttempt] = useState(0);
  const key = `${firstPage}#${attempt}`;
  const [results, setResults] = useState<{ key: string; state: Results } | null>(null);

  useEffect(() => {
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
          },
        }),
      )
      .catch(() => {
        if (!signal.aborted) setResults({ key, state: { status: 'error' } });
      });
    return () => controller.abort();
  }, [firstPage, q, key]);

  const state: Results = results?.key === key ? results.state : { status: 'loading' };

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
        },
      });
    } catch {
      setResults({ key, state: { status: 'error' } });
    }
  }

  function update(change: (next: URLSearchParams) => void) {
    const next = new URLSearchParams(params);
    change(next);
    setParams(next);
  }

  const filtered = FILTERS.some((key) => params.get(key));

  return (
    <div data-testid="W-SEARCH-02" className="grid gap-8 py-8 lg:grid-cols-[16rem_minmax(0,1fr)]">
      <Filters params={params} update={update} />
      <div className="min-w-0 space-y-6">
        <h1 className="text-3xl font-black uppercase">
          {q ? `Results for “${q}”` : 'Browse films'}
        </h1>
        {state.status === 'loading' && (
          <p role="status" className="text-neutral-400">
            Loading…
          </p>
        )}
        {state.status === 'error' && (
          <section className="space-y-3">
            <h2 className="text-xl font-bold">Couldn’t load results</h2>
            <p className="text-neutral-400">Check your connection and try again.</p>
            <button
              type="button"
              onClick={() => setAttempt((n) => n + 1)}
              className="rounded-md bg-rose-700 px-4 py-2 font-semibold hover:bg-rose-600"
            >
              Try again
            </button>
          </section>
        )}
        {state.status === 'ok' && (
          <>
            {state.people.length > 0 && <People people={state.people} />}
            {state.films.length === 0 ? (
              filtered ? (
                <section data-testid="W-SEARCH-02.no-film-matches" className="space-y-3">
                  <h2 className="text-xl font-bold">No films match</h2>
                  <button
                    type="button"
                    onClick={() => update((next) => FILTERS.forEach((key) => next.delete(key)))}
                    className="font-semibold text-rose-400 underline underline-offset-4"
                  >
                    Clear filters
                  </button>
                </section>
              ) : (
                state.people.length === 0 && (
                  <section data-testid="W-SEARCH-02.no-results" className="space-y-2">
                    <h2 className="text-xl font-bold">Nothing for “{q}”</h2>
                    <p className="text-neutral-400">
                      Check the spelling, or search for a director or actor.
                    </p>
                  </section>
                )
              )
            ) : (
              <Films films={state.films} />
            )}
            {state.films.length > 0 && (
              <div className="flex items-center justify-between gap-4">
                <p className="font-mono text-xs text-neutral-400">
                  {state.films.length === 1 ? '1 film shown' : `${state.films.length} films shown`}
                </p>
                {state.hasMore && (
                  <button
                    type="button"
                    onClick={loadMore}
                    className="rounded-md border border-neutral-700 px-4 py-2 font-semibold hover:bg-neutral-800"
                  >
                    Load more
                  </button>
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

function People({ people }: { people: PersonCard[] }) {
  return (
    <section aria-labelledby="people-heading">
      <h2
        id="people-heading"
        className="mb-3 font-mono text-xs tracking-widest text-neutral-400 uppercase"
      >
        People
      </h2>
      <ul className="flex gap-4 overflow-x-auto pb-2">
        {people.map((p) => {
          const photo = tmdbImage(p.profile_path, 'w185');
          return (
            <li key={p.id} className="w-28 shrink-0 text-center">
              <Link
                to={`/person/${p.id}`}
                data-testid={`W-SEARCH-02.person.${p.id}`}
                className="group block space-y-1"
              >
                {photo ? (
                  <img
                    src={photo}
                    alt=""
                    className="mx-auto size-20 rounded-full object-cover group-hover:opacity-80"
                  />
                ) : (
                  <span className="mx-auto block size-20 rounded-full bg-neutral-800" />
                )}
                <span className="block text-sm font-semibold group-hover:underline">{p.name}</span>
                <span className="block font-mono text-xs text-neutral-400">{roleOf(p)}</span>
              </Link>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function Films({ films }: { films: FilmCard[] }) {
  return (
    <section aria-labelledby="films-heading">
      <h2
        id="films-heading"
        className="mb-3 font-mono text-xs tracking-widest text-neutral-400 uppercase"
      >
        Films
      </h2>
      <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
        {films.map((film) => {
          const poster = tmdbImage(film.poster_path, 'w342');
          return (
            <li key={film.id}>
              <Link
                to={`/film/${film.id}`}
                data-testid={`W-SEARCH-02.film.${film.id}`}
                className="group block space-y-1"
              >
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
                <span className="line-clamp-2 block font-semibold group-hover:underline">
                  {film.title}
                </span>
                {film.release_year != null && (
                  <span className="block text-sm text-neutral-400">{film.release_year}</span>
                )}
              </Link>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function Filters({
  params,
  update,
}: {
  params: URLSearchParams;
  update: (change: (next: URLSearchParams) => void) => void;
}) {
  const [genres, setGenres] = useState<Schemas['GenreDto'][]>([]);
  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['GenreDto'][]>('/api/genres', { signal: controller.signal })
      .then(setGenres)
      .catch(() => {});
    return () => controller.abort();
  }, []);

  const selected = (params.get('genre') ?? '').split(',').filter(Boolean);

  function toggle(id: string) {
    const next = selected.includes(id) ? selected.filter((g) => g !== id) : [...selected, id];
    update((p) => (next.length > 0 ? p.set('genre', next.join(',')) : p.delete('genre')));
  }

  return (
    <section aria-labelledby="filters-heading" className="space-y-6">
      <h2 id="filters-heading" className="text-2xl font-black uppercase">
        Filters
      </h2>
      <div className="space-y-2">
        <p className="font-mono text-xs tracking-widest text-neutral-400 uppercase">
          Genres · all of
        </p>
        <div className="flex flex-wrap gap-2">
          {genres.map((genre) => {
            const id = String(genre.id);
            const on = selected.includes(id);
            return (
              <button
                key={genre.id}
                type="button"
                data-testid={`W-SEARCH-02.genre.${genre.id}`}
                aria-pressed={on}
                onClick={() => toggle(id)}
                className={`rounded-full border px-3 py-1 text-sm ${
                  on
                    ? 'border-rose-400 bg-rose-950 text-rose-200'
                    : 'border-neutral-700 hover:bg-neutral-800'
                }`}
              >
                {genre.name}
              </button>
            );
          })}
        </div>
      </div>
      <Years params={params} update={update} />
      <PersonFilter role="director" label="Director" params={params} update={update} />
      <PersonFilter role="actor" label="Actor" params={params} update={update} />
    </section>
  );
}

function Years({
  params,
  update,
}: {
  params: URLSearchParams;
  update: (change: (next: URLSearchParams) => void) => void;
}) {
  const [from, setFrom] = useState(params.get('year_from') ?? '');
  const [to, setTo] = useState(params.get('year_to') ?? '');
  const input =
    'w-24 rounded-md border border-neutral-700 bg-neutral-900 px-2 py-1 focus:border-rose-400 focus:outline-none';
  return (
    <form
      className="space-y-2"
      onSubmit={(event) => {
        event.preventDefault();
        update((p) => {
          for (const [key, value] of [
            ['year_from', from],
            ['year_to', to],
          ] as const) {
            if (/^\d{4}$/.test(value)) p.set(key, value);
            else p.delete(key);
          }
        });
      }}
    >
      <p className="font-mono text-xs tracking-widest text-neutral-400 uppercase">Release year</p>
      <div className="flex items-center gap-2">
        <label className="sr-only" htmlFor="year-from">
          From year
        </label>
        <input
          id="year-from"
          inputMode="numeric"
          maxLength={4}
          placeholder="From"
          value={from}
          onChange={(e) => setFrom(e.target.value)}
          className={input}
        />
        <span aria-hidden="true">–</span>
        <label className="sr-only" htmlFor="year-to">
          To year
        </label>
        <input
          id="year-to"
          inputMode="numeric"
          maxLength={4}
          placeholder="To"
          value={to}
          onChange={(e) => setTo(e.target.value)}
          className={input}
        />
      </div>
      <button
        type="submit"
        className="rounded-md border border-neutral-700 px-3 py-1 text-sm hover:bg-neutral-800"
      >
        Apply years
      </button>
    </form>
  );
}

/** Names of people picked in this tab, so a chip does not ask the API again. */
const knownNames = new Map<string, string>();

function PersonFilter({
  role,
  label,
  params,
  update,
}: {
  role: 'director' | 'actor';
  label: string;
  params: URLSearchParams;
  update: (change: (next: URLSearchParams) => void) => void;
}) {
  const listId = useId();
  const inputId = useId();
  const chosen = params.get(role);
  const [text, setText] = useState('');
  const found = useTypedSearch(text, searchPeople);
  const [name, setName] = useState<{ id: string; name: string } | null>(null);

  useEffect(() => {
    if (!chosen || knownNames.has(chosen)) return;
    const controller = new AbortController();
    api<Schemas['PersonPageDto']>(`/api/people/${encodeURIComponent(chosen)}`, {
      signal: controller.signal,
    })
      .then((person) => {
        knownNames.set(chosen, person.name);
        setName({ id: chosen, name: person.name });
      })
      .catch(() => {});
    return () => controller.abort();
  }, [chosen]);

  if (chosen) {
    const shown =
      knownNames.get(chosen) ?? (name?.id === chosen ? name.name : `${label} #${chosen}`);
    return (
      <div className="space-y-2">
        <p className="font-mono text-xs tracking-widest text-neutral-400 uppercase">{label}</p>
        <button
          type="button"
          aria-label={`Remove ${role} ${shown}`}
          onClick={() => update((p) => p.delete(role))}
          className="rounded-full border border-rose-400 bg-rose-950 px-3 py-1 text-sm text-rose-200"
        >
          {shown} ×
        </button>
      </div>
    );
  }

  const people = found.status === 'ok' ? found.data : [];
  return (
    <div className="relative space-y-2">
      <label
        htmlFor={inputId}
        className="block font-mono text-xs tracking-widest text-neutral-400 uppercase"
      >
        {label}
      </label>
      <input
        id={inputId}
        type="search"
        role="combobox"
        aria-expanded={people.length > 0}
        aria-controls={listId}
        placeholder={`Search ${role}s`}
        value={text}
        maxLength={100}
        onChange={(e) => setText(e.target.value)}
        className="w-full rounded-md border border-neutral-700 bg-neutral-900 px-3 py-2 text-sm focus:border-rose-400 focus:outline-none"
      />
      {people.length > 0 && (
        <ul
          id={listId}
          role="listbox"
          aria-label={`${label} suggestions`}
          className="absolute z-10 w-full rounded-md border border-neutral-700 bg-neutral-900 py-1"
        >
          {people.slice(0, 8).map((p) => (
            <li
              key={p.id}
              role="option"
              aria-selected={false}
              onClick={() => {
                knownNames.set(String(p.id), p.name);
                setText('');
                update((next) => next.set(role, String(p.id)));
              }}
              className="flex cursor-pointer justify-between gap-2 px-3 py-2 text-sm hover:bg-neutral-800"
            >
              <span>{p.name}</span>
              <span className="text-xs text-neutral-400">{roleOf(p)}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
