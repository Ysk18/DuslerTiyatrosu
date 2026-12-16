import type { Schemas } from '@solaris/api-types';
import { useEffect, useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { failureText, paths, watchDate } from './data.ts';
import { FilmSearch, type FilmResult } from './FilmSearch.tsx';
import { DISCARD_CHANGES, DISCARD_REVIEW } from './discard.ts';
import { Dialog, ErrorLine } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

type Entry = Schemas['DiaryEntryDto'];

/** Test ids: the design IDs of the dialogs (apps/web/CLAUDE.md), named as the app's screens. */
const LOG_ID = 'W-DIARY-01';
const REVIEW_ID = 'W-DIARY-02';
const EDIT_ID = 'W-DIARY-03.edit-dialog';
const DELETE_ID = 'W-DIARY-03.delete-dialog';

/** 0.5 to 5 in half-star steps (FR-08.2). */
const RATINGS = Array.from({ length: 10 }, (_, n) => (n + 1) / 2);

/** Today in the user's own time zone, as the server expects it (`YYYY-MM-DD`). */
function localToday(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, '0');
  const day = String(now.getDate()).padStart(2, '0');
  return `${now.getFullYear()}-${month}-${day}`;
}

/**
 * The rating list. Test ids as the app's stars: `<id>.rating`, each choice `<id>.rating.stars-3-5`,
 * "Not rated" `<id>.rating.clear`.
 */
function RatingSelect({
  id,
  value,
  onChange,
}: {
  id: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="block space-y-1 text-sm">
      <span>Rating</span>
      <select
        data-testid={`${id}.rating`}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className={fieldStyle}
      >
        <option value="" data-testid={`${id}.rating.clear`}>
          Not rated
        </option>
        {RATINGS.map((stars) => (
          <option
            key={stars}
            value={String(stars)}
            data-testid={`${id}.rating.stars-${String(stars).replace('.', '-')}`}
          >
            {'★'.repeat(Math.floor(stars))}
            {stars % 1 ? '½' : ''} ({stars})
          </option>
        ))}
      </select>
    </label>
  );
}

function ViewingFields({
  id,
  date,
  setDate,
  rating,
  setRating,
  rewatch,
  setRewatch,
}: {
  id: string;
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
          data-testid={`${id}.date`}
          value={date}
          max={localToday()}
          required
          onChange={(e) => setDate(e.target.value)}
          className={fieldStyle}
        />
      </label>
      <RatingSelect id={id} value={rating} onChange={setRating} />
      <label className="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          data-testid={`${id}.rewatch`}
          checked={rewatch}
          onChange={(e) => setRewatch(e.target.checked)}
        />
        Rewatch
      </label>
    </>
  );
}

function Actions({
  id,
  busy,
  onCancel,
  save,
}: {
  id: string;
  busy: boolean;
  onCancel: () => void;
  save: string;
}) {
  return (
    <div className="flex justify-end gap-2 pt-2">
      <button
        type="button"
        data-testid={`${id}.close`}
        onClick={onCancel}
        className={buttonStyles.quiet}
      >
        Cancel
      </button>
      <button
        type="submit"
        data-testid={`${id}.save`}
        disabled={busy}
        className={buttonStyles.primary}
      >
        {busy ? 'Saving…' : save}
      </button>
    </div>
  );
}

/**
 * W-DIARY-01: find a film and log a viewing (FR-08.1, FR-08.2, FR-08.6). Opened from a film's
 * page, `initialFilm` is that film, already chosen. A film the user logged before starts as a
 * rewatch (UC-08.1 A2).
 */
export function LogDialog({
  initialFilm = null,
  onClose,
  onLogged,
}: {
  initialFilm?: FilmResult | null;
  onClose: () => void;
  onLogged: () => void;
}) {
  const [film, setFilm] = useState<FilmResult | null>(initialFilm);
  const [date, setDate] = useState(localToday);
  const [rating, setRating] = useState('');
  const [rewatch, setRewatch] = useState(false);
  // Once the user sets "Rewatch" themselves, the film's state no longer changes it.
  const [rewatchChosen, setRewatchChosen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // What the user chose themselves; the rewatch mark the film's state sets does not count.
  const dirty =
    film?.id !== initialFilm?.id || date !== localToday() || rating !== '' || rewatchChosen;

  // A film logged before is a rewatch (UC-08.1 A2): pre-select the mark.
  const filmId = film?.id;
  useEffect(() => {
    if (filmId === undefined || rewatchChosen) return;
    const controller = new AbortController();
    api<Schemas['FilmStateDto']>(paths.filmState(filmId), { signal: controller.signal })
      .then((state) => setRewatch(state.logged))
      .catch(() => {
        // Without it the mark stays as it is; the user can still set it.
      });
    return () => controller.abort();
  }, [filmId, rewatchChosen]);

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
    <Dialog
      title="Log a film"
      testId={LOG_ID}
      onClose={onClose}
      discard={dirty && !busy ? DISCARD_CHANGES : null}
    >
      {(leave) => (
        <form onSubmit={save} className="space-y-4">
          {film ? (
            <p className="flex items-center justify-between rounded bg-neutral-800 px-3 py-2 text-sm">
              <span>
                {film.title}
                {film.release_year != null && ` · ${film.release_year}`}
              </span>
              <button
                type="button"
                data-testid={`${LOG_ID}.change-film`}
                onClick={() => setFilm(null)}
                className={buttonStyles.quiet}
              >
                Change
              </button>
            </p>
          ) : (
            <FilmSearch id={LOG_ID} onPick={setFilm} />
          )}
          <ViewingFields
            id={LOG_ID}
            date={date}
            setDate={setDate}
            rating={rating}
            setRating={setRating}
            rewatch={rewatch}
            setRewatch={(value) => {
              setRewatchChosen(true);
              setRewatch(value);
            }}
          />
          <ErrorLine text={error} testId={`${LOG_ID}.error`} />
          <Actions id={LOG_ID} busy={busy} onCancel={leave} save="Save" />
        </form>
      )}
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
  const dirty =
    date !== entry.watched_on ||
    rating !== (entry.rating != null ? String(entry.rating) : '') ||
    rewatch !== entry.rewatch;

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
    <Dialog
      title="Edit entry"
      testId={EDIT_ID}
      onClose={onClose}
      discard={dirty && !busy ? DISCARD_CHANGES : null}
    >
      {(leave) => (
        <form onSubmit={save} className="space-y-4">
          <p className="text-sm text-neutral-400">{entry.film.title}</p>
          <ViewingFields
            id={EDIT_ID}
            date={date}
            setDate={setDate}
            rating={rating}
            setRating={setRating}
            rewatch={rewatch}
            setRewatch={setRewatch}
          />
          <ErrorLine text={error} testId={`${EDIT_ID}.error`} />
          <Actions id={EDIT_ID} busy={busy} onCancel={leave} save="Save" />
        </form>
      )}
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
    <Dialog title="Delete this entry?" testId={DELETE_ID} onClose={onClose}>
      <p className="text-sm text-neutral-300">
        {entry.film.title}, watched {watchDate(entry.watched_on)}, and its review will be removed
        from your diary. Your rating for the film stays.
      </p>
      <ErrorLine text={error} testId={`${DELETE_ID}.error`} />
      <div className="flex justify-end gap-2 pt-4">
        <button
          type="button"
          data-testid={`${DELETE_ID}.cancel`}
          onClick={onClose}
          className={buttonStyles.quiet}
        >
          Cancel
        </button>
        <button
          type="button"
          data-testid={`${DELETE_ID}.confirm`}
          disabled={busy}
          onClick={remove}
          className={buttonStyles.danger}
        >
          Delete
        </button>
      </div>
    </Dialog>
  );
}

const MAX_REVIEW = 5000;

/**
 * W-DIARY-02: write, change or delete the review of an entry (FR-08.3, FR-15.1). Leaving with
 * changed text asks "Discard this review?"; "Delete review" asks before it deletes (copy.md).
 */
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
  const [deleting, setDeleting] = useState(false);
  const length = [...text].length;
  const dirty = text !== (entry.review?.text ?? '') || spoiler !== (entry.review?.spoiler ?? false);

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

  if (deleting) {
    const id = `${REVIEW_ID}.delete-dialog`;
    return (
      <Dialog title="Delete this review?" testId={id} onClose={() => !busy && setDeleting(false)}>
        <p className="text-sm text-neutral-300">
          Your review of {entry.film.title} will be removed. The diary entry and your rating stay.
        </p>
        <ErrorLine text={error} testId={`${id}.error`} />
        <div className="flex flex-wrap justify-end gap-2 pt-2">
          <button
            type="button"
            data-testid={`${id}.cancel`}
            disabled={busy}
            onClick={() => {
              setError(null);
              setDeleting(false);
            }}
            className={buttonStyles.secondary}
          >
            Cancel
          </button>
          <button
            type="button"
            data-testid={`${id}.confirm`}
            disabled={busy}
            onClick={remove}
            className={buttonStyles.danger}
          >
            {busy ? 'Deleting…' : 'Delete'}
          </button>
        </div>
      </Dialog>
    );
  }

  return (
    <Dialog
      title={`Review of ${entry.film.title}`}
      testId={REVIEW_ID}
      onClose={onClose}
      discard={dirty && !busy ? DISCARD_REVIEW : null}
    >
      {(leave) => (
        <form onSubmit={save} className="space-y-3">
          <label className="block space-y-1 text-sm">
            <span>Review</span>
            <textarea
              data-testid={`${REVIEW_ID}.text`}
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
            <input
              type="checkbox"
              data-testid={`${REVIEW_ID}.spoiler`}
              checked={spoiler}
              onChange={(e) => setSpoiler(e.target.checked)}
            />
            Contains spoilers
          </label>
          <ErrorLine text={error} testId={`${REVIEW_ID}.error`} />
          <div className="flex flex-wrap justify-end gap-2 pt-2">
            {entry.review && (
              <button
                type="button"
                data-testid={`${REVIEW_ID}.delete`}
                disabled={busy}
                onClick={() => {
                  setError(null);
                  setDeleting(true);
                }}
                className={buttonStyles.quiet}
              >
                Delete review
              </button>
            )}
            <button
              type="button"
              data-testid={`${REVIEW_ID}.close`}
              onClick={leave}
              className={buttonStyles.quiet}
            >
              Cancel
            </button>
            <button
              type="submit"
              data-testid={`${REVIEW_ID}.save`}
              disabled={busy || length === 0 || length > MAX_REVIEW}
              className={buttonStyles.primary}
            >
              {busy ? 'Saving…' : 'Save review'}
            </button>
          </div>
        </form>
      )}
    </Dialog>
  );
}
