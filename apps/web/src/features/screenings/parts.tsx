import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useId, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { filmFacts, posterUrl } from './format.ts';
import { buttonStyles, fieldStyle, messageOf } from './ui.ts';
import SafetyMenu from '../identity/SafetyMenu.tsx';

/** A red line that screen readers announce. */
export function ErrorLine({ message }: { message: string | null }) {
  if (!message) return null;
  return (
    <p role="alert" className="text-sm text-red-300">
      {message}
    </p>
  );
}

/** A username with the blue tick of a verified user (FR-03.4). */
export function UserName({ user }: { user: Schemas['ScreeningUser'] }) {
  return (
    <span className="inline-flex items-center gap-1">
      {user.username}
      {user.verified && (
        <span aria-label="Verified" role="img" className="text-sky-400">
          ✓
        </span>
      )}
    </span>
  );
}

/** A film poster, or a plain block with the title when there is none. */
export function Poster({
  film,
  size = 'w185',
  className = 'w-16',
}: {
  film: { title: string; poster_path?: string | null };
  size?: 'w92' | 'w185' | 'w342';
  className?: string;
}) {
  const src = posterUrl(film.poster_path, size);
  return src ? (
    <img src={src} alt="" className={`${className} aspect-[2/3] rounded object-cover`} />
  ) : (
    <div
      aria-hidden="true"
      className={`${className} flex aspect-[2/3] items-center justify-center rounded bg-neutral-800 p-1 text-center text-xs text-neutral-400`}
    >
      {film.title}
    </div>
  );
}

/** A confirmation for a destructive step; `Escape` keeps things as they are. */
export function ConfirmDialog({
  title,
  text,
  confirm,
  keep = 'Keep it',
  onConfirm,
  onClose,
  testId,
}: {
  title: string;
  text: string;
  confirm: string;
  keep?: string;
  onConfirm: () => void;
  onClose: () => void;
  testId: string;
}) {
  const titleId = useId();
  const keepRef = useRef<HTMLButtonElement>(null);
  useEffect(() => keepRef.current?.focus(), []);
  return (
    <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/60 p-4">
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        data-testid={testId}
        className="flex w-full max-w-sm flex-col gap-3 rounded-lg border border-neutral-700 bg-neutral-900 p-4"
        onKeyDown={(event) => event.key === 'Escape' && onClose()}
      >
        <h2 id={titleId} className="text-lg font-semibold">
          {title}
        </h2>
        <p className="text-neutral-300">{text}</p>
        <div className="flex justify-end gap-2">
          <button ref={keepRef} type="button" className={buttonStyles.secondary} onClick={onClose}>
            {keep}
          </button>
          <button
            type="button"
            className={buttonStyles.danger}
            data-testid={`${testId}.confirm`}
            onClick={onConfirm}
          >
            {confirm}
          </button>
        </div>
      </div>
    </div>
  );
}

type FilmCard = Schemas['FilmCardDto'];

/**
 * Searches the catalogue (T-05) and offers each result with `action` ("Add", "Choose"). The
 * search runs on submit, so typing sends no request per key.
 */
export function FilmSearch({
  label,
  action,
  onPick,
  testId,
}: {
  label: string;
  action: string;
  onPick: (film: FilmCard) => void;
  testId: string;
}) {
  const inputId = useId();
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<FilmCard[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function search() {
    const text = query.trim();
    if (!text) return;
    setError(null);
    try {
      const page = await api<Schemas['FilmCardsDto']>(`/api/films?q=${encodeURIComponent(text)}`);
      setResults(page.films);
    } catch (failure) {
      setError(messageOf(failure));
    }
  }

  return (
    <div className="flex flex-col gap-2" data-testid={testId}>
      <label htmlFor={inputId} className="text-sm text-neutral-300">
        {label}
      </label>
      <div className="flex gap-2">
        <input
          id={inputId}
          className={fieldStyle}
          value={query}
          maxLength={100}
          data-testid={`${testId}.query`}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter') {
              event.preventDefault();
              void search();
            }
          }}
        />
        <button
          type="button"
          className={buttonStyles.secondary}
          data-testid={`${testId}.search`}
          onClick={() => void search()}
        >
          Search
        </button>
      </div>
      <ErrorLine message={error} />
      {results !== null && results.length === 0 && (
        <p className="text-sm text-neutral-400">No films found.</p>
      )}
      {results !== null && results.length > 0 && (
        <ul className="flex flex-col gap-1" aria-label="Search results">
          {results.map((film) => {
            const name = film.release_year ? `${film.title} (${film.release_year})` : film.title;
            return (
              <li key={film.id} className="flex items-center gap-2">
                <Poster film={film} size="w92" className="w-8" />
                <span className="flex-1 text-sm">
                  {film.title}{' '}
                  <span className="text-neutral-400">{filmFacts(film.release_year, null)}</span>
                </span>
                <button
                  type="button"
                  className={buttonStyles.secondary}
                  aria-label={`${action} ${name}`}
                  data-testid={`${testId}.result-${film.id}`}
                  onClick={() => onPick(film)}
                >
                  {action}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

/** A page's frame: the root test id and a heading line. */
export function PageFrame({ testId, children }: { testId: string; children: ReactNode }) {
  return (
    <section
      data-testid={testId}
      className="mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-6"
    >
      {children}
    </section>
  );
}

/** What a signed-out visitor sees on a page that needs an account. */
export function NeedsLogin({ what }: { what: string }) {
  return <p className="px-4 py-6 text-neutral-300">Log in to see this {what}.</p>;
}

/**
 * The ⋯ menu with "Report Movie Night" or "Report Film Event" (FR-15.5, W-SAFETY-03), for a
 * member who does not manage it: never on one's own (FR-02.11), so the pages show it only with
 * `me.can_report`. Test ids: `id`, `<id>.report`.
 */
export function ReportMenu({
  id,
  target,
  context,
}: {
  id: string;
  target: { kind: 'movie_night' | 'film_event'; id: string };
  context: string;
}) {
  return (
    <SafetyMenu
      id={id}
      report={{ target, context }}
      reportLabel={target.kind === 'movie_night' ? 'Report Movie Night' : 'Report Film Event'}
      // No author to block here: the menu offers Report only.
      onBlocked={() => undefined}
    />
  );
}
