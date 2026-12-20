import { useState } from 'react';
import { Button, cx, Icon, TextField } from '../../../design/index.ts';
import { type FilmCard, filmCardOf } from '../data.ts';
import { resultLine, useFilmSearch } from '../hooks.ts';
import { Thumb } from '../parts.tsx';

/**
 * The "Add films" panel (W-LISTS-04.edit-list-drag-and-add): search, tick several films, then
 * "Add N films". Ticks survive a new search. Films already on the list are marked and locked.
 */
export function FilmChecklist({
  id,
  onList,
  busy = false,
  onAdd,
}: {
  /** The test-id prefix: `<id>.search`, `<id>.result-<film>`, `<id>.done`. */
  id: string;
  onList: Set<number>;
  busy?: boolean;
  onAdd: (films: FilmCard[]) => void;
}) {
  const [query, setQuery] = useState('');
  const [ticked, setTicked] = useState<Map<number, FilmCard>>(new Map());
  const { results, searching } = useFilmSearch(query);

  function toggle(film: FilmCard) {
    const next = new Map(ticked);
    if (next.has(film.id)) next.delete(film.id);
    else next.set(film.id, film);
    setTicked(next);
  }

  const count = ticked.size;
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
      />
      {searching && <p className="type-body-m text-text-secondary">Searching…</p>}
      {results === 'failed' && (
        <p className="type-body-m text-danger-text">Couldn’t search right now. Try again.</p>
      )}
      {Array.isArray(results) && results.length === 0 && (
        <p className="type-body-m text-text-secondary">No films match “{query.trim()}”.</p>
      )}
      {Array.isArray(results) && results.length > 0 && (
        <ul className="flex max-h-90 flex-col overflow-y-auto">
          {results.map((result) => {
            const film: FilmCard = filmCardOf(result);
            const already = onList.has(result.id);
            const checked = already || ticked.has(result.id);
            return (
              <li key={result.id}>
                <label
                  data-testid={`${id}.result-${result.id}`}
                  className={cx(
                    'flex cursor-pointer items-center gap-3 rounded-m p-2 hover:bg-surface-2',
                    already && 'cursor-default opacity-70',
                  )}
                >
                  <Thumb film={result} className="w-10" />
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="type-title-m [overflow-wrap:anywhere]">{result.title}</span>
                    <span className="type-body-m text-text-tertiary">
                      {already ? 'Already on the list' : resultLine(result)}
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
          onAdd([...ticked.values()]);
          setTicked(new Map());
          setQuery('');
        }}
      >
        {count === 0 ? 'Add films' : count === 1 ? 'Add 1 film' : `Add ${count} films`}
      </Button>
    </div>
  );
}
