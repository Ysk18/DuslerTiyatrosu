import type { Schemas } from '@solaris/api-types';
import { type FormEvent, type ReactNode, useId, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { Button, cx, Icon, Spinner, TextField, tmdbImage } from '../../design/index.ts';
import { messageOf } from './data.ts';
import { PosterFill } from './parts.tsx';

type FilmCard = Schemas['FilmCardDto'];

/**
 * The create forms' frame (W-NIGHT-03, W-EVENT-01 draw a centred dialog over the room): the
 * room line and title, ✕ back to the room, the fields, then Cancel and the verb.
 */
export function FormPanel({
  testId,
  eyebrow,
  title,
  closeTo,
  onSubmit,
  children,
  actions,
}: {
  testId: string;
  eyebrow: string;
  title: string;
  closeTo: string;
  onSubmit: () => void;
  children: ReactNode;
  actions: ReactNode;
}) {
  const titleId = useId();
  function submit(event: FormEvent) {
    event.preventDefault();
    onSubmit();
  }
  return (
    <div className="flex w-full justify-center py-4 tablet:py-10">
      <form
        noValidate
        data-testid={testId}
        aria-labelledby={titleId}
        onSubmit={submit}
        className="flex w-full max-w-140 flex-col gap-5 rounded-sheet border border-outline-subtle bg-surface-2 p-5 tablet:p-7"
      >
        <header className="flex items-start justify-between gap-4">
          <div className="flex min-w-0 flex-col gap-1">
            <p className="type-mono-s font-semibold text-accent-text [overflow-wrap:anywhere]">
              {eyebrow}
            </p>
            <h1 id={titleId} className="type-display-m text-text-primary">
              {title}
            </h1>
          </div>
          <Link
            to={closeTo}
            aria-label="Close"
            title="Close"
            data-testid={`${testId}.close`}
            className="grid size-10 shrink-0 place-items-center rounded-full text-text-secondary hover:bg-surface-3"
          >
            <Icon name="close" size={22} />
          </Link>
        </header>
        {children}
        <div className="flex flex-wrap justify-end gap-3 border-t border-outline-subtle pt-5">
          {actions}
        </div>
      </form>
    </div>
  );
}

/**
 * Film search for the forms (C-SEARCH-FIELD, then results): the query, Search, and each result
 * with `action(film)`: choose it (W-EVENT-01) or add it (Add a film, W-NIGHT-04).
 */
export function FilmSearch({
  testId,
  label = 'Search films',
  action,
  error,
}: {
  testId: string;
  label?: string;
  action: (film: FilmCard) => ReactNode;
  error?: string | null;
}) {
  const [query, setQuery] = useState('');
  const [state, setState] = useState<
    | { kind: 'idle' }
    | { kind: 'busy' }
    | { kind: 'ready'; films: FilmCard[]; query: string }
    | { kind: 'failed'; message: string }
  >({ kind: 'idle' });

  async function search() {
    const q = query.trim();
    if (!q) return;
    setState({ kind: 'busy' });
    try {
      const answer = await api<Schemas['FilmCardsDto']>(`/api/films?q=${encodeURIComponent(q)}`);
      setState({ kind: 'ready', films: answer.films.slice(0, 8), query: q });
    } catch (failure) {
      setState({ kind: 'failed', message: messageOf(failure) });
    }
  }

  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-end gap-2">
        <div className="min-w-0 flex-1">
          <TextField
            label={label}
            hideLabel
            type="search"
            icon="search"
            placeholder="Search films"
            value={query}
            onChange={setQuery}
            error={error}
            testId={`${testId}.query`}
            errorTestId={`${testId}-error`}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault();
                void search();
              }
            }}
          />
        </div>
        <Button
          variant="secondary"
          type="button"
          testId={`${testId}.search`}
          loading={state.kind === 'busy'}
          loadingLabel="Searching"
          onClick={() => void search()}
          className={cx(error && 'mb-7')}
        >
          Search
        </Button>
      </div>
      <div aria-live="polite">
        {state.kind === 'busy' && (
          <p className="flex items-center gap-2 type-body-m text-text-secondary">
            <Spinner className="size-4" /> Searching…
          </p>
        )}
        {state.kind === 'failed' && (
          <p role="alert" className="type-body-m text-danger-text">
            {state.message}
          </p>
        )}
        {state.kind === 'ready' && state.films.length === 0 && (
          <p className="type-body-m text-text-secondary">No films match “{state.query}”.</p>
        )}
        {state.kind === 'ready' && state.films.length > 0 && (
          <ul className="flex max-h-80 flex-col gap-1 overflow-y-auto" aria-label="Films">
            {state.films.map((film) => (
              <li key={film.id}>{action(film)}</li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

/** A film result's thumbnail, title and year, as the pickers list them. */
export function FilmLine({
  film,
  note,
  children,
}: {
  film: FilmCard;
  /** A word after the year ("already a candidate"), in the warning colour. */
  note?: string;
  children?: ReactNode;
}) {
  const poster = tmdbImage(film.poster_path, 'w92');
  return (
    <span className="flex min-w-0 flex-1 items-center gap-3">
      <span className="w-9 shrink-0 overflow-hidden rounded-xs aspect-poster">
        <PosterFill src={poster} />
      </span>
      <span className="flex min-w-0 flex-col">
        <span className="type-title-m text-text-primary [overflow-wrap:anywhere]">
          {film.title}
        </span>
        <span className={cx('type-body-m', note ? 'text-warning-text' : 'text-text-tertiary')}>
          {[film.release_year, note ?? film.genres.slice(0, 2).join(', ')]
            .filter(Boolean)
            .join(' · ')}
        </span>
      </span>
      {children}
    </span>
  );
}
