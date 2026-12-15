import type { Schemas } from '@solaris/api-types';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { useCurrentUser } from '../../api/session.ts';
import { useCombobox } from './combobox.ts';
import { tmdbImage } from './data.ts';
import { roleOf, searchPeople, useTypedSearch } from './people.ts';
import { forgetSearch, recentSearches, rememberSearch } from './recentSearches.ts';

const TOP_PEOPLE = 3;
const TOP_FILMS = 5;

/** TMDB ids of the genres offered before typing: Drama, Comedy, Thriller, Animation, Documentary. */
const SUGGESTED_GENRES = [18, 35, 53, 16, 99];

interface Option {
  href: string;
  /** `W-SEARCH-01.person.<id>` or `W-SEARCH-01.film.<id>`. */
  testId: string;
  name: string;
  detail: string;
  picture: string | null;
  round: boolean;
}

async function suggest(text: string, signal: AbortSignal) {
  const [people, films] = await Promise.all([
    searchPeople(text, signal),
    api<Schemas['FilmCardsDto']>(`/api/films?q=${encodeURIComponent(text)}`, { signal }),
  ]);
  const options: { people: Option[]; films: Option[] } = {
    people: people.slice(0, TOP_PEOPLE).map((p) => ({
      href: `/person/${p.id}`,
      testId: `W-SEARCH-01.person.${p.id}`,
      name: p.name,
      detail: roleOf(p),
      picture: tmdbImage(p.profile_path, 'w185'),
      round: true,
    })),
    films: films.films.slice(0, TOP_FILMS).map((f) => ({
      href: `/film/${f.id}`,
      testId: `W-SEARCH-01.film.${f.id}`,
      name: f.title,
      detail: f.release_year == null ? '' : String(f.release_year),
      picture: tmdbImage(f.poster_path, 'w185'),
      round: false,
    })),
  };
  return options;
}

const searchPath = (text: string) => `/search?q=${encodeURIComponent(text)}`;

/** True where a typed "/" is text, or where a dialog is open over the page. */
function keepsSlash(target: EventTarget | null): boolean {
  return (
    (target instanceof Element &&
      target.closest('input, textarea, select, [contenteditable="true"]') !== null) ||
    document.querySelector('[aria-modal="true"]') !== null
  );
}

/**
 * W-SEARCH-01: the search field in the header (FR-05.5). Before typing it offers the recent
 * searches, Coming soon and some genres; while typing the top 3 people and top 5 films. Arrow
 * keys move, Enter opens the highlighted one or all results, Escape closes, and "/" focuses the
 * field from anywhere. On the results page it shows the search of the address.
 */
export default function SearchBox() {
  const navigate = useNavigate();
  const location = useLocation();
  const owner = useCurrentUser()?.id;
  const listId = useId();
  const field = useRef<HTMLInputElement>(null);

  const searched =
    location.pathname === '/search' ? (new URLSearchParams(location.search).get('q') ?? '') : null;
  const [text, setText] = useState(searched ?? '');
  const [seen, setSeen] = useState(searched);
  if (seen !== searched) {
    setSeen(searched);
    if (searched !== null) setText(searched);
  }
  const query = text.trim();

  const list = useCombobox();
  const empty = list.open && query === '';
  // Nothing is asked for while the list is closed (a search shown from the address).
  const found = useTypedSearch(list.open ? text : '', suggest);
  const results = found.status === 'ok' ? found.data : { people: [], films: [] };
  const genres = useSuggestedGenres(empty);
  const [, setRemoved] = useState(0);
  const recent = empty ? recentSearches(owner) : [];

  function go(href: string) {
    list.close();
    navigate(href);
  }

  function search(words: string) {
    rememberSearch(owner, words);
    go(searchPath(words));
  }

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key !== '/' || event.ctrlKey || event.metaKey || event.altKey) return;
      if (event.defaultPrevented || keepsSlash(event.target)) return;
      event.preventDefault();
      field.current?.focus();
    }
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  // What Enter or a click does with each option, in the order they are shown.
  const actions: (() => void)[] = empty
    ? [
        ...recent.map((words) => () => search(words)),
        () => go('/coming-soon'),
        ...genres.map((genre) => () => go(`/search?genre=${genre.id}`)),
      ]
    : [...results.people, ...results.films].map((option) => () => go(option.href));

  /** What every option shares: its place in the list, the highlight and the click. */
  const optionProps = (n: number) => ({
    id: `${listId}-${n}`,
    role: 'option',
    'aria-selected': n === list.active,
    onMouseDown: (event: React.MouseEvent) => {
      // Before the field loses the focus and closes the list.
      event.preventDefault();
      actions[n]();
    },
  });
  const highlight = (n: number) =>
    n === list.active
      ? 'border-rose-400 bg-neutral-800'
      : 'border-transparent hover:bg-neutral-800';

  const renderOption = (option: Option, n: number) => (
    <li
      key={option.href}
      {...optionProps(n)}
      data-testid={option.testId}
      className={`flex cursor-pointer items-center gap-3 border-l-2 px-3 py-1.5 ${highlight(n)}`}
    >
      <Picture option={option} />
      <span className="min-w-0 flex-1 truncate">
        <Match text={option.name} query={query} />
      </span>
      <span className="shrink-0 text-xs text-neutral-400">{option.detail}</span>
    </li>
  );

  const showList = list.open && (empty || found.status !== 'idle');

  return (
    <div data-testid="W-SEARCH-01" className="relative w-full max-w-md">
      <input
        ref={field}
        type="search"
        data-testid="W-SEARCH-01.field"
        role="combobox"
        aria-label="Search films and people"
        aria-keyshortcuts="/"
        aria-expanded={showList}
        aria-controls={listId}
        aria-autocomplete="list"
        aria-activedescendant={
          list.active >= 0 && list.active < actions.length ? `${listId}-${list.active}` : undefined
        }
        placeholder="Films and people"
        value={text}
        maxLength={100}
        onChange={(event) => {
          setText(event.target.value);
          list.show();
        }}
        onFocus={list.show}
        onBlur={list.close}
        onKeyDown={(event) =>
          list.onKey(
            event,
            actions.length,
            (n) => actions[n](),
            () => query !== '' && search(query),
          )
        }
        className="w-full rounded-md border border-neutral-700 bg-neutral-900 px-3 py-2 text-sm placeholder:text-neutral-500 focus:border-rose-400 focus:outline-none"
      />
      {showList && (
        <div className="absolute top-full right-0 left-0 z-20 mt-1 overflow-hidden rounded-lg border border-neutral-700 bg-neutral-900 shadow-2xl">
          <ul id={listId} role="listbox" aria-label="Search suggestions" className="py-1">
            {empty && (
              <>
                {recent.length > 0 && <Heading>RECENT</Heading>}
                {recent.map((words, n) => (
                  <li key={words} role="presentation" className="flex items-center">
                    <span
                      {...optionProps(n)}
                      data-testid={`W-SEARCH-01.recent.${n}`}
                      className={`min-w-0 flex-1 cursor-pointer truncate border-l-2 px-3 py-2 ${highlight(n)}`}
                    >
                      {words}
                    </span>
                    <button
                      type="button"
                      tabIndex={-1}
                      aria-label={`Remove “${words}” from recent searches`}
                      onMouseDown={(event) => event.preventDefault()}
                      onClick={() => {
                        forgetSearch(owner, words);
                        setRemoved((count) => count + 1);
                      }}
                      className="size-9 shrink-0 text-neutral-400 hover:text-white"
                    >
                      ×
                    </button>
                  </li>
                ))}
                <Heading>SUGGESTIONS</Heading>
                <li role="presentation" className="flex flex-wrap gap-2 px-3 py-2">
                  {['Coming soon', ...genres.map((genre) => genre.name)].map((label, n) => (
                    <span
                      key={label}
                      {...optionProps(recent.length + n)}
                      className={`cursor-pointer rounded-full border px-3 py-1 text-sm ${
                        recent.length + n === list.active
                          ? 'border-rose-400 bg-neutral-800'
                          : 'border-neutral-600 hover:bg-neutral-800'
                      }`}
                    >
                      {label}
                    </span>
                  ))}
                </li>
              </>
            )}
            {found.status === 'loading' && <Notice>Searching…</Notice>}
            {found.status === 'error' && <Notice>Couldn’t load results</Notice>}
            {found.status === 'ok' && actions.length === 0 && (
              <Notice testId="W-SEARCH-01.no-results">Nothing for “{query}”</Notice>
            )}
            {results.people.length > 0 && <Heading>PEOPLE</Heading>}
            {results.people.map(renderOption)}
            {results.films.length > 0 && <Heading>FILMS</Heading>}
            {results.films.map((film, n) => renderOption(film, results.people.length + n))}
            {!empty && (
              <li role="presentation" className="border-t border-neutral-800 px-3 py-2">
                <a
                  href={searchPath(query)}
                  data-testid="W-SEARCH-01.see-all"
                  onMouseDown={(event) => {
                    event.preventDefault();
                    search(query);
                  }}
                  className="text-sm font-semibold text-rose-400 underline underline-offset-4"
                >
                  See all results for “{query}”
                </a>
              </li>
            )}
          </ul>
          <p
            aria-hidden="true"
            className="border-t border-neutral-800 px-3 py-2 font-mono text-xs text-neutral-400 pointer-coarse:hidden"
          >
            ↑↓ move · Enter open · Esc close
          </p>
        </div>
      )}
    </div>
  );
}

/** The genres to suggest, asked for once, when the empty list opens for the first time. */
function useSuggestedGenres(wanted: boolean): Schemas['GenreDto'][] {
  const [genres, setGenres] = useState<Schemas['GenreDto'][] | null>(null);
  const needed = wanted && genres === null;
  useEffect(() => {
    if (!needed) return;
    const controller = new AbortController();
    api<Schemas['GenreDto'][]>('/api/genres', { signal: controller.signal })
      .then((all) =>
        setGenres(SUGGESTED_GENRES.flatMap((id) => all.find((genre) => genre.id === id) ?? [])),
      )
      .catch(() => {
        // Coming soon is still offered.
      });
    return () => controller.abort();
  }, [needed]);
  return genres ?? [];
}

function Heading({ children }: { children: ReactNode }) {
  return (
    <li role="presentation" className="px-3 pt-2 font-mono text-xs text-neutral-400">
      {children}
    </li>
  );
}

function Notice({ children, testId }: { children: ReactNode; testId?: string }) {
  return (
    <li role="presentation" data-testid={testId} className="px-3 py-2 text-sm text-neutral-400">
      {children}
    </li>
  );
}

function Picture({ option }: { option: Option }) {
  const shape = option.round ? 'size-9 rounded-full' : 'h-12 w-8 rounded-sm';
  return option.picture ? (
    <img src={option.picture} alt="" className={`${shape} shrink-0 object-cover`} />
  ) : (
    <span className={`${shape} shrink-0 bg-neutral-700`} />
  );
}

/** `text` with the first part that matches `query` in bold. */
function Match({ text, query }: { text: string; query: string }) {
  const folded = text.toLowerCase();
  // Folding can change the length ("İ"): then the places do not line up, so nothing is marked.
  const at = folded.length === text.length ? folded.indexOf(query.toLowerCase()) : -1;
  if (at < 0) return text;
  const end = at + query.length;
  return (
    <>
      {text.slice(0, at)}
      <strong className="font-bold text-white">{text.slice(at, end)}</strong>
      {text.slice(end)}
    </>
  );
}
