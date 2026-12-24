import type { Schemas } from '@solaris/api-types';
import {
  type FocusEvent,
  type FormEvent,
  type KeyboardEvent,
  type ReactNode,
  type Ref,
  useEffect,
  useId,
  useState,
} from 'react';
import { Link, useLocation, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import { cx, FilmLink, Icon, PersonLink, Skeleton, tmdbImage } from '../../design/index.ts';
import { roleOf, searchPeople, useTypedSearch } from './people.ts';
import {
  forgetSearch,
  type Genre,
  readQuery,
  recentSearches,
  rememberSearch,
  SUGGESTED_GENRES,
  searchFilms,
  searchFor,
} from './search/query.ts';

const PEOPLE_SHOWN = 3;
const FILMS_SHOWN = 5;

/** A row the arrow keys can reach: its key (for its element id) and where Enter takes it. */
interface Option {
  key: string;
  to: string;
}

/**
 * W-SEARCH-01 · the top bar's search field with its dropdown (FR-05.5). On focus (or `/`, which
 * the shell wires through `inputRef`) it shows recent searches and suggestions; while typing,
 * the top three people and five films, the matching part in bold. Arrow keys move a highlight
 * (`aria-selected`, a left bar); Enter opens the highlighted row or, without one, the results
 * page; Escape closes.
 */
export default function TopBarSearch({ inputRef }: { inputRef?: Ref<HTMLInputElement> }) {
  const navigate = useNavigate();
  const location = useLocation();
  const baseId = useId();
  // On the results page the field shows its words, also when the page is opened by its address.
  const shownWords =
    location.pathname === paths.search() ? readQuery(new URLSearchParams(location.search)).q : '';
  const [text, setText] = useState(shownWords);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);
  const [recent, setRecent] = useState<string[]>(recentSearches);
  const [genres, setGenres] = useState<Genre[] | null>(null);
  const [seen, setSeen] = useState(location.key);

  // A new page closes the dropdown.
  if (seen !== location.key) {
    setSeen(location.key);
    setOpen(false);
    setActive(-1);
    setText(shownWords);
  }

  const people = useTypedSearch(text, searchPeople);
  const films = useTypedSearch(text, searchFilms);
  const words = text.trim();

  useEffect(() => {
    if (!open || genres !== null) return;
    const controller = new AbortController();
    api<Genre[]>('/api/genres', { signal: controller.signal })
      .then(setGenres)
      .catch(() => {
        if (!controller.signal.aborted) setGenres([]);
      });
    return () => controller.abort();
  }, [open, genres]);

  const suggested = suggestedGenres(genres ?? []);
  const shownPeople = people.status === 'ok' ? people.data.slice(0, PEOPLE_SHOWN) : [];
  const shownFilms = films.status === 'ok' ? films.data.films.slice(0, FILMS_SHOWN) : [];

  const options: Option[] = words
    ? [
        ...shownPeople.map((person) => ({
          key: `person-${person.id}`,
          to: paths.person(person.id),
        })),
        ...shownFilms.map((film) => ({ key: `film-${film.id}`, to: paths.film(film.id) })),
        { key: 'see-all', to: searchFor(words) },
      ]
    : [
        ...recent.map((item, index) => ({ key: `recent-${index}`, to: searchFor(item) })),
        { key: 'soon', to: paths.soon() },
        ...suggested.map((genre) => ({ key: `genre-${genre.id}`, to: genrePath(genre) })),
      ];
  const optionId = (key: string) => `${baseId}-${key}`;
  const activeKey = open ? options[active]?.key : undefined;
  const isActive = (key: string) => activeKey === key;

  function submit(event: FormEvent) {
    event.preventDefault();
    go();
  }

  function go() {
    const chosen = open ? options[active] : undefined;
    if (words && (!chosen || chosen.key !== 'soon')) setRecent(rememberSearch(words));
    if (chosen) navigate(chosen.to);
    else navigate(words ? searchFor(words) : paths.search());
    setOpen(false);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === 'Enter') {
      event.preventDefault();
      go();
      return;
    }
    if (event.key === 'Escape') {
      if (open) {
        event.preventDefault();
        setOpen(false);
        setActive(-1);
      }
      return;
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    if (!open) {
      setOpen(true);
      return;
    }
    const count = options.length;
    const step = event.key === 'ArrowDown' ? 1 : -1;
    // -1 is the field itself: the highlight wraps through it.
    setActive((now) => {
      const next = now + step;
      if (next < -1) return count - 1;
      return next >= count ? -1 : next;
    });
  }

  function onBlur(event: FocusEvent<HTMLFormElement>) {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
      setOpen(false);
      setActive(-1);
    }
  }

  function chose() {
    if (words) setRecent(rememberSearch(words));
    setOpen(false);
  }

  const rowClass = (key: string) =>
    cx(
      'relative flex min-h-14 items-center gap-3 px-4 py-2 text-left hover:bg-surface-3',
      isActive(key) &&
        'bg-surface-3 before:absolute before:inset-y-0 before:left-0 before:w-1 before:bg-accent-text',
    );

  const listId = `${baseId}-list`;
  const bothLoading = people.status === 'loading' && films.status === 'loading';
  const nothing =
    people.status === 'ok' &&
    films.status === 'ok' &&
    shownPeople.length === 0 &&
    shownFilms.length === 0;
  return (
    <form
      role="search"
      onSubmit={submit}
      onBlur={onBlur}
      className="relative flex w-full max-w-140 min-w-0 items-center"
    >
      <Icon
        name="search"
        size={20}
        className="pointer-events-none absolute left-3.5 text-text-secondary"
      />
      <input
        ref={inputRef}
        type="search"
        // An ARIA combobox: the field controls the suggestions list box under it.
        role="combobox"
        aria-label="Search films and people"
        aria-expanded={open}
        aria-controls={open ? listId : undefined}
        aria-autocomplete="list"
        aria-activedescendant={activeKey ? optionId(activeKey) : undefined}
        data-testid="W-SEARCH-01.field"
        placeholder="Search films and people"
        autoComplete="off"
        enterKeyHint="search"
        maxLength={200}
        value={text}
        onFocus={() => setOpen(true)}
        onClick={() => setOpen(true)}
        onChange={(event) => {
          setText(event.target.value);
          setOpen(true);
          setActive(-1);
        }}
        onKeyDown={onKeyDown}
        className="h-11 w-full min-w-0 rounded-m border border-outline-subtle bg-surface-1 pr-11 pl-11 type-body-m text-text-primary placeholder:text-text-tertiary focus:border-accent-text focus:outline-none [&::-webkit-search-cancel-button]:hidden"
      />
      <kbd
        aria-hidden="true"
        className="pointer-events-none absolute right-3 grid h-5.5 min-w-5.5 place-items-center rounded-xs border border-outline-subtle px-1.5 type-mono-s text-text-tertiary"
      >
        /
      </kbd>
      {open && (
        <div
          data-testid="W-SEARCH-01.dropdown"
          // Keeps the focus in the field while a row is pressed.
          onMouseDown={(event) => event.preventDefault()}
          className="absolute top-full left-0 z-40 mt-1 flex max-h-[min(36rem,calc(100dvh-6rem))] w-full min-w-0 flex-col overflow-hidden rounded-l border border-outline-subtle bg-surface-2 shadow-3 laptop:w-[min(35rem,calc(100vw-20rem))]"
        >
          <div id={listId} role="listbox" aria-label="Suggestions" className="overflow-y-auto py-2">
            {words ? (
              <>
                {bothLoading && <LoadingRows />}
                {shownPeople.length > 0 && (
                  <Group title="People">
                    {shownPeople.map((person) => {
                      const key = `person-${person.id}`;
                      return (
                        // The option wraps the link: the shared links take no element id.
                        <div
                          key={person.id}
                          id={optionId(key)}
                          role="option"
                          aria-selected={isActive(key)}
                        >
                          <PersonLink
                            id={person.id}
                            tabIndex={-1}
                            testId={`W-SEARCH-01.person.${person.id}`}
                            className={rowClass(key)}
                            onClick={chose}
                          >
                            <PersonFace person={person} />
                            <span className="flex min-w-0 flex-col">
                              <span className="truncate type-body-l text-text-primary">
                                <Highlight text={person.name} words={words} />
                              </span>
                              <span className="type-body-m text-text-tertiary">
                                {roleOf(person)}
                              </span>
                            </span>
                          </PersonLink>
                        </div>
                      );
                    })}
                  </Group>
                )}
                {shownFilms.length > 0 && (
                  <Group title="Films">
                    {shownFilms.map((film) => {
                      const key = `film-${film.id}`;
                      const poster = tmdbImage(film.poster_path, 'w92');
                      return (
                        // The option wraps the link: the shared links take no element id.
                        <div
                          key={film.id}
                          id={optionId(key)}
                          role="option"
                          aria-selected={isActive(key)}
                        >
                          <FilmLink
                            id={film.id}
                            tabIndex={-1}
                            testId={`W-SEARCH-01.film.${film.id}`}
                            className={rowClass(key)}
                            onClick={chose}
                          >
                            <span className="block w-8 shrink-0 overflow-hidden rounded-xs bg-surface-1">
                              {poster ? (
                                <img
                                  src={poster}
                                  alt=""
                                  className="aspect-poster w-full object-cover"
                                />
                              ) : (
                                <span className="block aspect-poster w-full bg-[repeating-linear-gradient(135deg,var(--color-surface-1)_0_5px,var(--color-surface-3)_5px_10px)]" />
                              )}
                            </span>
                            <span className="flex min-w-0 flex-col">
                              <span className="truncate type-body-l text-text-primary">
                                <Highlight text={film.title} words={words} />
                              </span>
                              <span className="truncate type-body-m text-text-tertiary">
                                {[film.release_year, film.genres.slice(0, 2).join(', ')]
                                  .filter(Boolean)
                                  .join(' · ')}
                              </span>
                            </span>
                          </FilmLink>
                        </div>
                      );
                    })}
                  </Group>
                )}
                {nothing && (
                  <div
                    data-testid="W-SEARCH-01.no-results"
                    className="flex flex-col gap-1 px-4 py-4"
                  >
                    <p className="type-title-m text-text-primary">Nothing for “{words}”</p>
                    <p className="type-body-m text-text-secondary">
                      Check the spelling, or search for a director or actor.
                    </p>
                  </div>
                )}
                {(people.status === 'error' || films.status === 'error') && (
                  <p role="alert" className="px-4 py-3 type-body-m text-text-secondary">
                    Couldn't load suggestions. Press Enter to see all results.
                  </p>
                )}
              </>
            ) : (
              <>
                {recent.length > 0 && (
                  <Group title="Recent" testId="W-SEARCH-01.recent">
                    {recent.map((item, index) => {
                      const key = `recent-${index}`;
                      return (
                        <div key={item} className={cx(rowClass(key), 'py-0 pr-2 pl-0')}>
                          <Link
                            to={searchFor(item)}
                            id={optionId(key)}
                            role="option"
                            aria-selected={isActive(key)}
                            onClick={() => setOpen(false)}
                            className="flex min-h-14 min-w-0 flex-1 items-center gap-3 px-4"
                          >
                            <Icon name="history" size={20} className="text-text-secondary" />
                            <span className="truncate type-body-l text-text-primary">{item}</span>
                          </Link>
                          <button
                            type="button"
                            aria-label={`Remove ${item} from recent searches`}
                            title="Remove"
                            onClick={(event) => {
                              // The button goes away with its row: back to the field.
                              event.currentTarget.form?.querySelector('input')?.focus();
                              setRecent(forgetSearch(item));
                            }}
                            className="grid size-11 shrink-0 place-items-center rounded-full text-text-secondary hover:bg-surface-2"
                          >
                            <Icon name="close" size={18} />
                          </button>
                        </div>
                      );
                    })}
                  </Group>
                )}
                <Group title="Suggestions">
                  <div className="flex flex-wrap gap-2 px-4 pt-1 pb-2">
                    <SuggestionChip
                      id={optionId('soon')}
                      active={isActive('soon')}
                      to={paths.soon()}
                      icon="event_upcoming"
                      onPick={() => setOpen(false)}
                    >
                      Coming soon
                    </SuggestionChip>
                    {suggested.map((genre) => (
                      <SuggestionChip
                        key={genre.id}
                        id={optionId(`genre-${genre.id}`)}
                        active={isActive(`genre-${genre.id}`)}
                        to={genrePath(genre)}
                        onPick={() => setOpen(false)}
                      >
                        {genre.name}
                      </SuggestionChip>
                    ))}
                  </div>
                </Group>
              </>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-3 border-t border-outline-subtle px-4 py-3">
            {words && (
              <Link
                to={searchFor(words)}
                id={optionId('see-all')}
                role="option"
                aria-selected={isActive('see-all')}
                data-testid="W-SEARCH-01.see-all"
                onClick={chose}
                className={cx(
                  'flex min-h-11 min-w-0 items-center gap-2 rounded-s type-label-l text-accent-text',
                  isActive('see-all') && 'bg-surface-3 px-2',
                )}
              >
                <span className="truncate underline underline-offset-2">
                  See all results for “{words}”
                </span>
                <kbd
                  aria-hidden="true"
                  className="rounded-xs border border-accent-text px-1.5 type-mono-s"
                >
                  Enter
                </kbd>
              </Link>
            )}
            <p aria-hidden="true" className="ml-auto type-mono-s text-text-tertiary">
              ↑↓ Move · Enter open · Esc close
            </p>
          </div>
        </div>
      )}
    </form>
  );
}

const genrePath = (genre: Genre) => `${paths.search()}?genre=${genre.id}`;

function Group({
  title,
  testId,
  children,
}: {
  title: string;
  testId?: string;
  children: ReactNode;
}) {
  return (
    <div role="group" aria-label={title} data-testid={testId} className="flex flex-col">
      <p aria-hidden="true" className="px-4 pt-2 pb-1 type-mono-s text-text-tertiary">
        {title}
      </p>
      {children}
    </div>
  );
}

function SuggestionChip({
  id,
  to,
  icon,
  active,
  onPick,
  children,
}: {
  id: string;
  to: string;
  icon?: string;
  active: boolean;
  onPick: () => void;
  children: ReactNode;
}) {
  return (
    <Link
      to={to}
      id={id}
      role="option"
      aria-selected={active}
      onClick={onPick}
      className={cx(
        'inline-flex h-9 items-center gap-1.5 rounded-full border px-3.5 type-label-l text-text-primary hover:bg-surface-3',
        active ? 'border-accent-text bg-surface-3' : 'border-outline-subtle',
      )}
    >
      {icon && <Icon name={icon} size={18} className="text-accent-text" />}
      {children}
    </Link>
  );
}

/** The person's photo, or a person glyph on a plain disc. */
function PersonFace({ person }: { person: Schemas['PersonCardDto'] }) {
  const photo = tmdbImage(person.profile_path, 'w92');
  return photo ? (
    <img src={photo} alt="" className="size-9 shrink-0 rounded-full object-cover" />
  ) : (
    <span className="grid size-9 shrink-0 place-items-center rounded-full bg-surface-1 text-text-secondary">
      <Icon name="person" size={18} />
    </span>
  );
}

/** The text with the first match of the typed words in bold. */
function Highlight({ text, words }: { text: string; words: string }) {
  const at = words ? text.toLocaleLowerCase().indexOf(words.toLocaleLowerCase()) : -1;
  if (at < 0) return <>{text}</>;
  return (
    <>
      {text.slice(0, at)}
      <strong className="font-semibold text-accent-text">
        {text.slice(at, at + words.length)}
      </strong>
      {text.slice(at + words.length)}
    </>
  );
}

function LoadingRows() {
  return (
    <div aria-busy="true" className="flex flex-col gap-3 px-4 py-2">
      <p role="status" className="sr-only">
        Searching
      </p>
      <Skeleton shape="line" className="w-2/3" />
      <Skeleton shape="line" className="w-1/2" />
      <Skeleton shape="line" className="w-3/5" />
    </div>
  );
}

/** The suggested genres the catalogue has, in the designed order, else its first five. */
function suggestedGenres(all: Genre[]): Genre[] {
  const byName = new Map(all.map((genre) => [genre.name, genre]));
  const picked = SUGGESTED_GENRES.map((name) => byName.get(name)).filter(
    (genre): genre is Genre => genre !== undefined,
  );
  return picked.length ? picked : all.slice(0, 5);
}
