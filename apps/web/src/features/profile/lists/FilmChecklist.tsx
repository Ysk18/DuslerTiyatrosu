import { useRef, useState } from 'react';
import { Button, cx, Icon, TextField } from '../../../design/index.ts';
import { type FilmCard, filmCardOf } from '../data.ts';
import { resultLine, useFilmSearch } from '../hooks.ts';
import { Thumb } from '../parts.tsx';

/**
 * The "Add films" panel (W-LISTS-04.edit-list-drag-and-add): search, tick several films, then
 * "Add N films". Ticks survive a new search: a ticked film the search does not show stays above
 * the results, so it can be seen and unticked (WPR-029). Films already on the list are marked
 * and locked. The page holds the ticks, since saving it counts them too (WPR-010).
 */
export function FilmChecklist({
  id,
  onList,
  ticked,
  onTicked,
  busy = false,
  onAdd,
}: {
  /** The test-id prefix: `<id>.search`, `<id>.result-<film>`, `<id>.done`. */
  id: string;
  onList: Set<number>;
  ticked: FilmCard[];
  onTicked: (films: FilmCard[]) => void;
  busy?: boolean;
  onAdd: (films: FilmCard[]) => void;
}) {
  const [query, setQuery] = useState('');
  const search = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const { results, searching } = useFilmSearch(query);

  function toggle(film: FilmCard) {
    onTicked(isTicked(film.id) ? ticked.filter((f) => f.id !== film.id) : [...ticked, film]);
  }

  const isTicked = (film: number) => ticked.some((f) => f.id === film);
  const found = Array.isArray(results) ? results : [];
  const rows = [
    ...ticked
      .filter((film) => !found.some((result) => result.id === film.id))
      .map((film) => ({
        film,
        line: [film.release_year, film.directors[0]?.name].filter(Boolean).join(' · '),
      })),
    ...found.map((result) => ({ film: filmCardOf(result), line: resultLine(result) })),
  ];
  const count = ticked.length;
  return (
    <div className="flex flex-col gap-3">
      <TextField
        label="Search films to add"
        hideLabel
        icon="search"
        placeholder="Search films"
        value={query}
        onChange={setQuery}
        testId={`${id}.search`}
        inputRef={search}
      />
      {searching && <p className="type-body-m text-text-secondary">Searching…</p>}
      {results === 'failed' && (
        <p className="type-body-m text-danger-text">Couldn’t search right now. Try again.</p>
      )}
      {Array.isArray(results) && results.length === 0 && (
        <p className="type-body-m text-text-secondary">No films match “{query.trim()}”.</p>
      )}
      {rows.length > 0 && (
        <ul className="flex max-h-90 flex-col overflow-y-auto">
          {rows.map(({ film, line }) => {
            const already = onList.has(film.id);
            const checked = already || isTicked(film.id);
            return (
              <li key={film.id}>
                <label
                  data-testid={`${id}.result-${film.id}`}
                  className={cx(
                    'flex cursor-pointer items-center gap-3 rounded-m p-2 hover:bg-surface-2',
                    already && 'cursor-default opacity-70',
                  )}
                >
                  <Thumb film={film} className="w-10" />
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="type-title-m [overflow-wrap:anywhere]">{film.title}</span>
                    <span className="type-body-m text-text-tertiary">
                      {already ? 'Already on the list' : line}
                    </span>
                  </span>
                  <input
                    type="checkbox"
                    checked={checked}
                    disabled={already}
                    onChange={() => toggle(film)}
                    className="peer sr-only"
                  />
                  <span
                    aria-hidden="true"
                    className={cx(
                      'grid size-6 shrink-0 place-items-center rounded-xs border-2 peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent-text',
                      checked
                        ? 'border-accent-fill bg-accent-fill text-accent-on-fill'
                        : 'border-outline-strong',
                    )}
                  >
                    {checked && <Icon name="check" size={18} />}
                  </span>
                </label>
              </li>
            );
          })}
        </ul>
      )}
      <Button
        variant="primary"
        fullWidth
        testId={`${id}.done`}
        loading={busy}
        loadingLabel="Adding"
        disabledReason={count === 0 ? 'Tick the films to add' : undefined}
        onClick={() => {
          onAdd(ticked);
          onTicked([]);
          setQuery('');
          // The button is replaced by a disabled one: on to the next search (WPR-046).
          search.current?.focus();
        }}
      >
        {count === 0 ? 'Add films' : count === 1 ? 'Add 1 film' : `Add ${count} films`}
      </Button>
    </div>
  );
}
