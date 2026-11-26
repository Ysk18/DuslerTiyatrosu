import type { Schemas } from '@solaris/api-types';
import { useEffect, useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { failureText, paths, watchDate } from './data.ts';
import { Dialog } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

type Entry = Schemas['DiaryEntryDto'];

/** 0.5 to 5 in half-star steps (FR-08.2). */
const RATINGS = Array.from({ length: 10 }, (_, n) => (n + 1) / 2);

/** Today in the user's own time zone, as the server expects it (`YYYY-MM-DD`). */
function localToday(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, '0');
  const day = String(now.getDate()).padStart(2, '0');
  return `${now.getFullYear()}-${month}-${day}`;
}

function RatingSelect({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <label className="block space-y-1 text-sm">
      <span>Rating</span>
      <select value={value} onChange={(e) => onChange(e.target.value)} className={fieldStyle}>
        <option value="">Not rated</option>
        {RATINGS.map((stars) => (
          <option key={stars} value={String(stars)}>
            {'★'.repeat(Math.floor(stars))}
            {stars % 1 ? '½' : ''} ({stars})
          </option>
        ))}
      </select>
    </label>
  );
}

function ViewingFields({
  date,
  setDate,
  rating,
  setRating,
  rewatch,
  setRewatch,
}: {
  date: string;
  setDate: (value: string) => void;
  rating: string;
  setRating: (value: string) => void;
  rewatch: boolean;
  setRewatch: (value: boolean) => void;
}) {
  return (
    <>
      <label className="block space-y-1 text-sm">
        <span>Date watched</span>
        <input
          type="date"
          value={date}
          max={localToday()}
          required
          onChange={(e) => setDate(e.target.value)}
          className={fieldStyle}
        />
      </label>
      <RatingSelect value={rating} onChange={setRating} />
      <label className="flex items-center gap-2 text-sm">
        <input type="checkbox" checked={rewatch} onChange={(e) => setRewatch(e.target.checked)} />
        Rewatch
      </label>
    </>
  );
}

function Actions({ busy, onCancel, save }: { busy: boolean; onCancel: () => void; save: string }) {
  return (
    <div className="flex justify-end gap-2 pt-2">
      <button type="button" data-close onClick={onCancel} className={buttonStyles.quiet}>
        Cancel
      </button>
      <button type="submit" disabled={busy} className={buttonStyles.primary}>
        {busy ? 'Saving…' : save}
      </button>
    </div>
  );
}

function ErrorLine({ text }: { text: string | null }) {
  return text ? (
    <p role="alert" className="rounded bg-red-950 px-3 py-2 text-sm text-red-200">
      {text}
    </p>
  ) : null;
}

type FilmResult = Schemas['FilmCardDto'];

/** W-DIARY-01: find a film and log a viewing (FR-08.1, FR-08.2, FR-08.6). */
export function LogDialog({ onClose, onLogged }: { onClose: () => void; onLogged: () => void }) {
  const [query, setQuery] = useState('');
  const [found, setFound] = useState<{ query: string; films: FilmResult[] } | null>(null);
  const [film, setFilm] = useState<FilmResult | null>(null);
  const [date, setDate] = useState(localToday);
  const [rating, setRating] = useState('');
  const [rewatch, setRewatch] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Search once typing pauses; an answer for an older query is dropped.
  useEffect(() => {
    const text = query.trim();
    if (!text || film) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      api<Schemas['FilmCardsDto']>(paths.filmSearch(text), { signal: controller.signal })
        .then((answer) => setFound({ query: text, films: answer.films.slice(0, 8) }))
        .catch(() => {
          if (!controller.signal.aborted) setFound({ query: text, films: [] });
        });
    }, 250);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [query, film]);

  const results = found && found.query === query.trim() ? found.films : [];

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!film) {
      setError('Choose the film you watched.');
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await api(paths.log, {
        method: 'POST',
        body: {
          film_id: film.id,
          watched_on: date,
          rating: rating ? Number(rating) : null,
          rewatch,
        },
      });
      onLogged();
    } catch (failure) {
      setError(failureText(failure, "Couldn't save. Your log is still here. Try again."));
      setBusy(false);
    }
  }

  return (
    <Dialog title="Log a film" onClose={onClose}>
      <form onSubmit={save} className="space-y-4">
        {film ? (
          <p className="flex items-center justify-between rounded bg-neutral-800 px-3 py-2 text-sm">
            <span>
              {film.title}
              {film.release_year != null && ` · ${film.release_year}`}
            </span>
            <button type="button" onClick={() => setFilm(null)} className={buttonStyles.quiet}>
              Change
            </button>
          </p>
        ) : (
          <div className="space-y-2">
            <label className="block space-y-1 text-sm">
              <span>Film</span>
              <input
                type="search"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Search films"
                className={fieldStyle}
              />
            </label>
            {results.length > 0 && (
              <ul className="max-h-56 overflow-y-auto rounded border border-neutral-800">
                {results.map((result) => (
                  <li key={result.id}>
                    <button
                      type="button"
                      onClick={() => setFilm(result)}
                      className="w-full px-3 py-2 text-left text-sm hover:bg-neutral-800"
                    >
                      {result.title}
                      {result.release_year != null && ` · ${result.release_year}`}
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
        )}
        <ViewingFields
          date={date}
          setDate={setDate}
          rating={rating}
          setRating={setRating}
          rewatch={rewatch}
          setRewatch={setRewatch}
        />
        <ErrorLine text={error} />
        <Actions busy={busy} onCancel={onClose} save="Save" />
      </form>
    </Dialog>
  );
}

/** Edit the date, rating and rewatch mark of an entry (FR-08.4). */
export function EntryDialog({
  entry,
  onClose,
  onSaved,
}: {
  entry: Entry;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [date, setDate] = useState(entry.watched_on);
  const [rating, setRating] = useState(entry.rating != null ? String(entry.rating) : '');
  const [rewatch, setRewatch] = useState(entry.rewatch);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function save(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await api(paths.entry(entry.id), {
        method: 'PUT',
        body: { watched_on: date, rating: rating ? Number(rating) : null, rewatch },
      });
      onSaved();
    } catch (failure) {
      setError(failureText(failure, "Couldn't save. Your changes are still here. Try again."));
      setBusy(false);
    }
  }

  return (
    <Dialog title="Edit entry" onClose={onClose}>
      <form onSubmit={save} className="space-y-4">
        <p className="text-sm text-neutral-400">{entry.film.title}</p>
        <ViewingFields
          date={date}
          setDate={setDate}
          rating={rating}
          setRating={setRating}
          rewatch={rewatch}
          setRewatch={setRewatch}
        />
        <ErrorLine text={error} />
        <Actions busy={busy} onCancel={onClose} save="Save" />
      </form>
    </Dialog>
  );
}

/** "Delete this entry?" (W-DIARY-03, copy.md); the rating of the film stays. */
export function DeleteEntryDialog({
  entry,
  onClose,
  onDeleted,
}: {
  entry: Entry;
  onClose: () => void;
  onDeleted: () => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function remove() {
    setBusy(true);
    setError(null);
    try {
      await api(paths.entry(entry.id), { method: 'DELETE' });
      onDeleted();
    } catch (failure) {
      setError(failureText(failure, "Couldn't delete the entry. Try again."));
      setBusy(false);
    }
  }

  return (
    <Dialog title="Delete this entry?" onClose={onClose}>
      <p className="text-sm text-neutral-300">
        {entry.film.title}, watched {watchDate(entry.watched_on)}, and its review will be removed
        from your diary. Your rating for the film stays.
      </p>
      <ErrorLine text={error} />
      <div className="flex justify-end gap-2 pt-4">
        <button type="button" data-close onClick={onClose} className={buttonStyles.quiet}>
          Cancel
        </button>
        <button type="button" disabled={busy} onClick={remove} className={buttonStyles.danger}>
          Delete
        </button>
      </div>
    </Dialog>
  );
}

const MAX_REVIEW = 5000;

/** W-DIARY-02: write, change or delete the review of an entry (FR-08.3, FR-15.1). */
export function ReviewDialog({
  entry,
  onClose,
  onSaved,
}: {
  entry: Entry;
  onClose: () => void;
  onSaved: (message: string) => void;
}) {
  const [text, setText] = useState(entry.review?.text ?? '');
  const [spoiler, setSpoiler] = useState(entry.review?.spoiler ?? false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const length = [...text].length;

  async function save(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await api(paths.review(entry.id), { method: 'PUT', body: { text, spoiler } });
      onSaved('Review saved');
    } catch (failure) {
      const reason = failureText(failure, '');
      setError(
        reason
          ? `This review can't be saved yet: ${reason.endsWith('.') ? reason : `${reason}.`} Your text is still here.`
          : "Couldn't save. Your text is still here. Try again.",
      );
      setBusy(false);
    }
  }

  async function remove() {
    setBusy(true);
    setError(null);
    try {
      await api(paths.review(entry.id), { method: 'DELETE' });
      onSaved('Review deleted');
    } catch (failure) {
      setError(failureText(failure, "Couldn't delete the review. Try again."));
      setBusy(false);
    }
  }

  return (
    <Dialog title={`Review of ${entry.film.title}`} onClose={onClose}>
      <form onSubmit={save} className="space-y-3">
        <label className="block space-y-1 text-sm">
          <span>Review</span>
          <textarea
            value={text}
            onChange={(e) => setText(e.target.value)}
            rows={8}
            className={fieldStyle}
          />
        </label>
        <p
          className={`text-right font-mono text-xs ${length > MAX_REVIEW ? 'text-red-300' : 'text-neutral-400'}`}
        >
          {length} / {MAX_REVIEW}
        </p>
        <label className="flex items-center gap-2 text-sm">
          <input type="checkbox" checked={spoiler} onChange={(e) => setSpoiler(e.target.checked)} />
          Contains spoilers
        </label>
        <ErrorLine text={error} />
        <div className="flex flex-wrap justify-end gap-2 pt-2">
          {entry.review && (
            <button type="button" disabled={busy} onClick={remove} className={buttonStyles.quiet}>
              Delete review
            </button>
          )}
          <button type="button" data-close onClick={onClose} className={buttonStyles.quiet}>
            Cancel
          </button>
          <button
            type="submit"
            disabled={busy || length === 0 || length > MAX_REVIEW}
            className={buttonStyles.primary}
          >
            {busy ? 'Saving…' : 'Save review'}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
