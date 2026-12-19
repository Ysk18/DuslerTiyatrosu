import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useId, useState } from 'react';
import { Chip, cx, Icon, Segmented, Skeleton, tmdbImage } from '../../../design/index.ts';
import { useApi } from '../data.ts';
import { roleOf, searchActors, searchDirectors, useTypedSearch } from '../people.ts';
import { type Genre, type SearchQuery, yearProblem } from './query.ts';

const LABEL = 'type-mono-s text-text-tertiary';

/**
 * The filter controls (W-SEARCH-02), the same in the side panel (1280 px and wider) and in the
 * Filters sheet: genres, release year (one year or a range), director and actor. Every change
 * applies at once through `onChange`.
 */
export function Filters({
  query,
  genres,
  onChange,
}: {
  query: SearchQuery;
  genres: Genre[] | null;
  onChange: (query: SearchQuery) => void;
}) {
  return (
    <div className="flex flex-col gap-6">
      <fieldset className="flex flex-col gap-2">
        {/* The API keeps films with every chosen genre (see the backend gaps). */}
        <legend className={cx(LABEL, 'mb-2')}>Genre · any of</legend>
        {genres === null ? (
          <div className="flex flex-wrap gap-2">
            {[0, 1, 2, 3, 4].map((n) => (
              <Skeleton key={n} shape="line" className="h-9 w-20 rounded-full" />
            ))}
          </div>
        ) : (
          <div className="flex flex-wrap gap-2">
            {genres.map((genre) => {
              const selected = query.genres.includes(genre.id);
              return (
                <Chip
                  key={genre.id}
                  label={genre.name}
                  selected={selected}
                  testId={`W-SEARCH-02.genre.${genre.id}`}
                  onToggle={(on) =>
                    onChange({
                      ...query,
                      genres: on
                        ? [...query.genres, genre.id]
                        : query.genres.filter((id) => id !== genre.id),
                    })
                  }
                />
              );
            })}
          </div>
        )}
      </fieldset>
      <YearFilter
        from={query.yearFrom}
        to={query.yearTo}
        onChange={(yearFrom, yearTo) => onChange({ ...query, yearFrom, yearTo })}
      />
      <PersonFilter
        label="Director"
        placeholder="Search directors"
        chosen={query.director}
        onChange={(director) => onChange({ ...query, director })}
        testId="W-SEARCH-02.director"
      />
      <PersonFilter
        label="Actor"
        placeholder="Search actors"
        chosen={query.actor}
        onChange={(actor) => onChange({ ...query, actor })}
        testId="W-SEARCH-02.actor"
      />
    </div>
  );
}

const yearOf = (text: string) => (/^\d{4}$/.test(text.trim()) ? Number(text.trim()) : null);

/** Single year or a range; applied when a field is left or Enter is pressed, if valid. */
function YearFilter({
  from,
  to,
  onChange,
}: {
  from: number | null;
  to: number | null;
  onChange: (from: number | null, to: number | null) => void;
}) {
  const [mode, setMode] = useState<'single' | 'range'>(
    from !== null && from === to ? 'single' : 'range',
  );
  const [draftFrom, setDraftFrom] = useState(from === null ? '' : String(from));
  const [draftTo, setDraftTo] = useState(to === null ? '' : String(to));
  const [problem, setProblem] = useState<string | null>(null);
  const errorId = useId();
  // A new range in the address (applied here, or a removed chip) refreshes the drafts in place:
  // remounting the fields would drop the focus while a range is typed (RR-006).
  const [shown, setShown] = useState({ from, to });
  if (shown.from !== from || shown.to !== to) {
    setShown({ from, to });
    setDraftFrom(from === null ? '' : String(from));
    setDraftTo(to === null ? '' : String(to));
    setProblem(null);
  }

  function apply(event?: FormEvent) {
    event?.preventDefault();
    const typedFrom = draftFrom.trim();
    const typedTo = mode === 'single' ? typedFrom : draftTo.trim();
    const nextFrom = yearOf(typedFrom);
    const nextTo = yearOf(typedTo);
    if ((typedFrom && nextFrom === null) || (typedTo && nextTo === null)) {
      setProblem('Write a year with four digits.');
      return;
    }
    const wrong = yearProblem(nextFrom, nextTo);
    setProblem(wrong);
    if (wrong) return;
    if (nextFrom !== from || nextTo !== to) onChange(nextFrom, nextTo);
  }

  const field =
    'h-11 w-full min-w-0 rounded-m border bg-surface-1 px-3 type-body-l text-text-primary placeholder:text-text-tertiary focus:border-accent-text focus:outline-none';
  const border = problem ? 'border-danger-text' : 'border-outline-subtle';
  return (
    <form onSubmit={apply} className="flex flex-col gap-3" noValidate>
      <p className={LABEL} id={`${errorId}-label`}>
        Release year
      </p>
      <Segmented
        label="Release year"
        hideLabel
        size="s"
        options={[
          { value: 'single', label: 'Single year' },
          { value: 'range', label: 'Range' },
        ]}
        value={mode}
        onChange={setMode}
        testId="W-SEARCH-02.year-mode"
      />
      <div className="flex items-center gap-2">
        <input
          type="number"
          inputMode="numeric"
          aria-label={mode === 'single' ? 'Year' : 'From'}
          aria-invalid={problem ? true : undefined}
          aria-describedby={problem ? errorId : undefined}
          placeholder={mode === 'single' ? 'Year' : 'From'}
          value={draftFrom}
          onChange={(event) => setDraftFrom(event.target.value.slice(0, 4))}
          onBlur={() => apply()}
          className={cx(field, border)}
          data-testid="W-SEARCH-02.year-from"
        />
        {mode === 'range' && (
          <>
            <span aria-hidden="true" className="text-text-tertiary">
              –
            </span>
            <input
              type="number"
              inputMode="numeric"
              aria-label="To"
              aria-invalid={problem ? true : undefined}
              aria-describedby={problem ? errorId : undefined}
              placeholder="To"
              value={draftTo}
              onChange={(event) => setDraftTo(event.target.value.slice(0, 4))}
              onBlur={() => apply()}
              className={cx(field, border)}
              data-testid="W-SEARCH-02.year-to"
            />
          </>
        )}
      </div>
      {problem && (
        <p id={errorId} role="alert" className="type-body-m text-danger-text">
          {problem}
        </p>
      )}
      {/* Enter in a field applies the years. */}
      <button type="submit" hidden tabIndex={-1} aria-hidden="true" />
    </form>
  );
}

/** A director or actor: a search field while none is chosen, the chosen person as a chip. */
function PersonFilter({
  label,
  placeholder,
  chosen,
  onChange,
  testId,
}: {
  label: string;
  placeholder: string;
  chosen: number | null;
  onChange: (id: number | null) => void;
  testId: string;
}) {
  const [text, setText] = useState('');
  const people = useTypedSearch(text, label === 'Director' ? searchDirectors : searchActors);
  const listId = useId();
  return (
    <div className="flex flex-col gap-2">
      <p className={LABEL}>{label}</p>
      {chosen !== null ? (
        <PersonChip id={chosen} role={label} onRemove={() => onChange(null)} />
      ) : (
        <div className="relative">
          <Icon
            name="search"
            size={20}
            className="pointer-events-none absolute top-3 left-3 text-text-secondary"
          />
          <input
            type="search"
            aria-label={placeholder}
            aria-controls={listId}
            placeholder={placeholder}
            autoComplete="off"
            maxLength={100}
            value={text}
            onChange={(event) => setText(event.target.value)}
            data-testid={`${testId}.field`}
            className="h-11 w-full min-w-0 rounded-m border border-outline-subtle bg-surface-1 pr-3 pl-10 type-body-m text-text-primary placeholder:text-text-tertiary focus:border-accent-text focus:outline-none [&::-webkit-search-cancel-button]:hidden"
          />
          {text.trim() && (
            <ul
              id={listId}
              aria-label={`${label} suggestions`}
              className="mt-1 flex flex-col overflow-hidden rounded-m border border-outline-subtle bg-surface-2"
            >
              {people.status === 'loading' && (
                <li className="px-3 py-3">
                  <Skeleton shape="line" className="w-1/2" />
                </li>
              )}
              {people.status === 'ok' && people.data.length === 0 && (
                <li className="px-3 py-3 type-body-m text-text-secondary">No one by that name.</li>
              )}
              {people.status === 'error' && (
                <li className="px-3 py-3 type-body-m text-text-secondary">
                  Couldn't search people. Try again.
                </li>
              )}
              {people.status === 'ok' &&
                people.data.slice(0, 5).map((person) => (
                  <li key={person.id}>
                    <button
                      type="button"
                      onClick={() => {
                        setText('');
                        onChange(person.id);
                      }}
                      data-testid={`${testId}.option.${person.id}`}
                      className="flex min-h-11 w-full items-center gap-3 px-3 py-1.5 text-left hover:bg-surface-3"
                    >
                      <Face person={person} />
                      <span className="flex min-w-0 flex-col">
                        <span className="truncate type-label-l text-text-primary">
                          {person.name}
                        </span>
                        <span className="type-body-m text-text-tertiary">{roleOf(person)}</span>
                      </span>
                    </button>
                  </li>
                ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}

function Face({ person }: { person: Schemas['PersonCardDto'] }) {
  const photo = tmdbImage(person.profile_path, 'w92');
  return photo ? (
    <img src={photo} alt="" className="size-8 shrink-0 rounded-full object-cover" />
  ) : (
    <span className="grid size-8 shrink-0 place-items-center rounded-full bg-surface-1 text-text-secondary">
      <Icon name="person" size={16} />
    </span>
  );
}

/** A chosen person as a removable chip; the name comes from their page. */
export function PersonChip({
  id,
  role,
  onRemove,
}: {
  id: number;
  role: string;
  onRemove: () => void;
}) {
  const [person] = useApi<Schemas['PersonPageDto']>(`/api/people/${id}`);
  const name = person.status === 'ok' ? person.data.name : `${role} ${id}`;
  return <Chip variant="removable" label={name} onRemove={onRemove} />;
}
