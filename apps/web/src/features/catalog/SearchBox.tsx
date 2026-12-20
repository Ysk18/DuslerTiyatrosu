import type { Schemas } from '@solaris/api-types';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { useCurrentUser } from '../../api/session.ts';
import Icon from '../../design/Icon.tsx';
import { linkClass } from '../../design/styles.ts';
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
      ? 'bg-outline-subtle shadow-[inset_3px_0_0_var(--text-color-accent-text)]'
      : 'hover:bg-outline-subtle';

  const renderOption = (option: Option, n: number) => (
    <li
      key={option.href}
      {...optionProps(n)}
      data-testid={option.testId}
      className={`flex min-h-[52px] cursor-pointer items-center gap-3 py-1 pr-4 pl-4 ${highlight(n)}`}
    >
      <Picture option={option} />
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-[15px]">
          <Match text={option.name} query={query} />
        </span>
        {option.detail && <span className="text-xs text-tertiary">{option.detail}</span>}
      </span>
    </li>
  );

  const showList = list.open && (empty || found.status !== 'idle');

  return (
    <div data-testid="W-SEARCH-01" className="group/search relative w-full max-w-[440px]">
      <Icon
        name="search"
        className="pointer-events-none absolute top-3 left-3 size-5 text-secondary"
      />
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
        placeholder="Search films and people"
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
        className="h-11 w-full rounded-m border border-outline-strong bg-surface-1 pr-11 pl-[42px] text-[15px] placeholder:text-tertiary focus:border-accent-text focus:ring-1 focus:ring-accent-text focus:outline-none [&::-webkit-search-cancel-button]:hidden"
      />
      {text === '' ? (
        <kbd
          aria-hidden="true"
          className="pointer-events-none absolute top-[11px] right-3 grid size-[22px] place-items-center rounded-[5px] border border-outline-strong font-mono text-xs font-semibold text-secondary group-focus-within/search:hidden pointer-coarse:hidden"
        >
          /
        </kbd>
      ) : (
        <button
          type="button"
          aria-label="Clear search"
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => {
            setText('');
            field.current?.focus();
            list.show();
          }}
          className="absolute top-0 right-0 grid size-11 cursor-pointer place-items-center rounded-m text-secondary hover:text-primary focus-visible:outline-2 focus-visible:outline-accent-text"
        >
          <Icon name="close" className="size-5" />
        </button>
      )}
      {showList && (
        <div className="absolute top-full right-0 left-0 z-20 mt-1 max-h-[calc(100dvh-80px)] overflow-x-hidden overflow-y-auto rounded-ticket bg-surface-3 pt-2 shadow-[0_20px_50px_rgba(0,0,0,.65)] lg:w-[560px]">
          <ul id={listId} role="listbox" aria-label="Search suggestions">
            {empty && (
              <>
                {recent.length > 0 && <Heading>RECENT</Heading>}
                {recent.map((words, n) => (
                  <li key={words} role="presentation" className="flex items-center">
                    <span
                      {...optionProps(n)}
                      data-testid={`W-SEARCH-01.recent.${n}`}
                      className={`flex min-h-[52px] min-w-0 flex-1 cursor-pointer items-center gap-3 px-4 text-[15px] ${highlight(n)}`}
                    >
                      <Icon name="history" className="mx-1.5 size-5 text-secondary" />
                      <span className="truncate">{words}</span>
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
                      className="mr-2 grid size-10 shrink-0 cursor-pointer place-items-center text-tertiary hover:text-primary"
                    >
                      <Icon name="close" className="size-[18px]" />
                    </button>
                  </li>
                ))}
                <Heading>SUGGESTIONS</Heading>
                <li role="presentation" className="flex flex-wrap gap-2 px-4 pt-1.5 pb-2">
                  {['Coming soon', ...genres.map((genre) => genre.name)].map((label, n) => (
                    <span
                      key={label}
                      {...optionProps(recent.length + n)}
                      className={`flex h-9 cursor-pointer items-center gap-1.5 rounded-full border px-3 text-[13px] font-semibold ${
                        recent.length + n === list.active
                          ? 'border-accent-text bg-outline-subtle'
                          : 'border-outline-strong hover:bg-outline-subtle'
                      }`}
                    >
                      {n === 0 && (
                        <Icon name="event_upcoming" className="size-[18px] text-accent-text" />
                      )}
                      {label}
                    </span>
                  ))}
                </li>
              </>
            )}
            {found.status === 'loading' && <Searching />}
            {found.status === 'error' && <Notice>Couldn’t load results</Notice>}
            {found.status === 'ok' && actions.length === 0 && (
              <Notice testId="W-SEARCH-01.no-results">
                <span className="text-[15px] font-semibold text-primary">
                  Nothing for “{query}”
                </span>
                <span>Check the spelling, or search for a director or actor.</span>
              </Notice>
            )}
            {results.people.length > 0 && <Heading>PEOPLE</Heading>}
            {results.people.map(renderOption)}
            {results.films.length > 0 && <Heading>FILMS</Heading>}
            {results.films.map((film, n) => renderOption(film, results.people.length + n))}
            {!empty && (
              <li
                role="presentation"
                className="mt-1.5 flex min-h-12 items-center gap-3 border-t border-outline-subtle px-4"
              >
                <a
                  href={searchPath(query)}
                  data-testid="W-SEARCH-01.see-all"
                  onMouseDown={(event) => {
                    event.preventDefault();
                    search(query);
                  }}
                  className={`${linkClass} min-w-0 flex-1 truncate text-sm`}
                >
                  See all results for “{query}”
                </a>
                <Keys />
              </li>
            )}
          </ul>
          {empty && (
            <p className="mt-1.5 flex min-h-12 items-center border-t border-outline-subtle px-4 pointer-coarse:hidden">
              <Keys />
            </p>
          )}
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
    <li
      role="presentation"
      className="px-4 pt-2.5 pb-1 font-mono text-[10px] font-medium tracking-[.08em] text-tertiary"
    >
      {children}
    </li>
  );
}

function Notice({ children, testId }: { children: ReactNode; testId?: string }) {
  return (
    <li
      role="presentation"
      data-testid={testId}
      className="flex flex-col gap-1 px-4 py-5 text-[13px] text-secondary"
    >
      {children}
    </li>
  );
}

/** The keys of the list, where there is a keyboard. */
function Keys() {
  return (
    <span
      aria-hidden="true"
      className="shrink-0 font-mono text-[11px] font-medium text-tertiary max-sm:hidden pointer-coarse:hidden"
    >
      ↑↓ MOVE · ENTER OPEN · ESC CLOSE
    </span>
  );
}

/** Rows in the shape of the results to come. */
function Searching() {
  return (
    <li role="presentation">
      <span className="sr-only">Searching…</span>
      {['w-3/5', 'w-2/5', 'w-1/2'].map((width) => (
        <span key={width} aria-hidden="true" className="flex h-[52px] items-center gap-3 px-4">
          <span className="size-9 rounded-full bg-outline-subtle" />
          <span className="flex flex-1 flex-col gap-1.5">
            <span className={`h-[11px] rounded-xs bg-outline-subtle ${width}`} />
            <span className="h-[9px] w-[30%] rounded-xs bg-outline-subtle" />
          </span>
        </span>
      ))}
    </li>
  );
}

function Picture({ option }: { option: Option }) {
  const shape = option.round ? 'size-9 rounded-full' : 'mx-0.5 h-12 w-8 rounded-[3px]';
  return option.picture ? (
    <img src={option.picture} alt="" className={`${shape} shrink-0 object-cover`} />
  ) : (
    <span
      className={`${shape} grid shrink-0 place-items-center border border-outline-subtle stripes text-outline-strong`}
    >
      <Icon name={option.round ? 'person' : 'movie'} className="size-5" />
    </span>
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
      <strong className="font-bold text-accent-text">{text.slice(at, end)}</strong>
      {text.slice(end)}
    </>
  );
}
