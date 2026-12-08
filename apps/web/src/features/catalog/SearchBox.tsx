import type { Schemas } from '@solaris/api-types';
import { useId, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { roleOf, searchPeople, useTypedSearch } from './people.ts';

const TOP_PEOPLE = 3;
const TOP_FILMS = 5;

interface Option {
  href: string;
  /** `W-SEARCH-01.person.<id>` or `W-SEARCH-01.film.<id>`. */
  testId: string;
  name: string;
  detail: string;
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
    })),
    films: films.films.slice(0, TOP_FILMS).map((f) => ({
      href: `/film/${f.id}`,
      testId: `W-SEARCH-01.film.${f.id}`,
      name: f.title,
      detail: f.release_year == null ? '' : String(f.release_year),
    })),
  };
  return options;
}

/**
 * W-SEARCH-01: the search field in the header with suggestions while typing (FR-05.5): the top
 * 3 people and top 5 films. Arrow keys move, Enter opens the highlighted one or all results,
 * Escape closes.
 */
export default function SearchBox() {
  const navigate = useNavigate();
  const listId = useId();
  const [text, setText] = useState('');
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);
  const found = useTypedSearch(text, suggest);
  const query = text.trim();

  const options = found.status === 'ok' ? [...found.data.people, ...found.data.films] : [];
  const showList = open && query !== '' && found.status !== 'idle';

  function go(href: string) {
    setOpen(false);
    setActive(-1);
    navigate(href);
  }

  function onKeyDown(event: React.KeyboardEvent<HTMLInputElement>) {
    if (event.key === 'ArrowDown' && options.length > 0) {
      event.preventDefault();
      setOpen(true);
      setActive((n) => (n + 1) % options.length);
    } else if (event.key === 'ArrowUp' && options.length > 0) {
      event.preventDefault();
      setActive((n) => (n <= 0 ? options.length - 1 : n - 1));
    } else if (event.key === 'Enter') {
      event.preventDefault();
      if (active >= 0 && active < options.length) go(options[active].href);
      else if (query !== '') go(`/search?q=${encodeURIComponent(query)}`);
    } else if (event.key === 'Escape') {
      setOpen(false);
      setActive(-1);
    }
  }

  const optionId = (n: number) => `${listId}-${n}`;
  let index = -1;
  const renderOption = (option: Option) => {
    index += 1;
    const n = index;
    return (
      <li
        key={option.href}
        id={optionId(n)}
        data-testid={option.testId}
        role="option"
        aria-selected={n === active}
        onMouseDown={(event) => {
          event.preventDefault();
          go(option.href);
        }}
        className={`flex cursor-pointer items-baseline justify-between gap-3 border-l-2 px-3 py-2 ${
          n === active
            ? 'border-rose-400 bg-neutral-800'
            : 'border-transparent hover:bg-neutral-800'
        }`}
      >
        <span className="font-semibold">{option.name}</span>
        <span className="text-xs text-neutral-400">{option.detail}</span>
      </li>
    );
  };

  return (
    <div data-testid="W-SEARCH-01" className="relative w-full max-w-md">
      <input
        type="search"
        data-testid="W-SEARCH-01.field"
        role="combobox"
        aria-label="Search films and people"
        aria-expanded={showList}
        aria-controls={listId}
        aria-autocomplete="list"
        aria-activedescendant={active >= 0 ? optionId(active) : undefined}
        placeholder="Films and people"
        value={text}
        maxLength={100}
        onChange={(event) => {
          setText(event.target.value);
          setOpen(true);
          setActive(-1);
        }}
        onFocus={() => setOpen(true)}
        onBlur={() => setOpen(false)}
        onKeyDown={onKeyDown}
        className="w-full rounded-md border border-neutral-700 bg-neutral-900 px-3 py-2 text-sm placeholder:text-neutral-500 focus:border-rose-400 focus:outline-none"
      />
      {showList && (
        <div className="absolute top-full right-0 left-0 z-20 mt-1 overflow-hidden rounded-lg border border-neutral-700 bg-neutral-900 shadow-2xl">
          <ul id={listId} role="listbox" aria-label="Search suggestions" className="py-1">
            {found.status === 'loading' && (
              <li role="presentation" className="px-3 py-2 text-sm text-neutral-400">
                Searching…
              </li>
            )}
            {found.status === 'error' && (
              <li role="presentation" className="px-3 py-2 text-sm text-neutral-400">
                Couldn’t load results
              </li>
            )}
            {found.status === 'ok' && options.length === 0 && (
              <li
                role="presentation"
                data-testid="W-SEARCH-01.no-results"
                className="px-3 py-2 text-sm text-neutral-400"
              >
                Nothing for “{query}”
              </li>
            )}
            {found.status === 'ok' && found.data.people.length > 0 && (
              <li role="presentation" className="px-3 pt-2 font-mono text-xs text-neutral-500">
                PEOPLE
              </li>
            )}
            {found.status === 'ok' && found.data.people.map(renderOption)}
            {found.status === 'ok' && found.data.films.length > 0 && (
              <li role="presentation" className="px-3 pt-2 font-mono text-xs text-neutral-500">
                FILMS
              </li>
            )}
            {found.status === 'ok' && found.data.films.map(renderOption)}
            <li role="presentation" className="border-t border-neutral-800 px-3 py-2">
              <a
                href={`/search?q=${encodeURIComponent(query)}`}
                data-testid="W-SEARCH-01.see-all"
                onMouseDown={(event) => {
                  event.preventDefault();
                  go(`/search?q=${encodeURIComponent(query)}`);
                }}
                className="text-sm font-semibold text-rose-400 underline underline-offset-4"
              >
                See all results for “{query}”
              </a>
            </li>
          </ul>
        </div>
      )}
    </div>
  );
}
