import { useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { failureText, moved, paths, type FilmCard } from './data.ts';
import { FilmSearch, type FilmResult } from './FilmSearch.tsx';
import { Dialog } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

function ErrorLine({ text }: { text: string | null }) {
  return text ? (
    <p role="alert" className="rounded bg-red-950 px-3 py-2 text-sm text-red-200">
      {text}
    </p>
  ) : null;
}

/**
 * New list, or Edit list (W-LISTS-04): title and optional description (FR-07.7). Both pass the
 * content filter on the server; a refusal keeps the texts.
 */
export function ListTextsDialog({
  heading,
  initial,
  save,
  onClose,
}: {
  heading: 'New list' | 'Edit list';
  initial?: { title: string; description: string | null };
  save: (texts: { title: string; description: string | null }) => Promise<void>;
  onClose: () => void;
}) {
  const [title, setTitle] = useState(initial?.title ?? '');
  const [description, setDescription] = useState(initial?.description ?? '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function submit(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await save({ title, description: description.trim() ? description : null });
    } catch (failure) {
      setError(failureText(failure, "Couldn't save. Your changes are still here. Try again."));
      setBusy(false);
    }
  }

  return (
    <Dialog title={heading} onClose={onClose}>
      <form onSubmit={submit} className="space-y-4">
        <label className="block space-y-1 text-sm">
          <span>Title</span>
          <input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            maxLength={100}
            required
            className={fieldStyle}
          />
        </label>
        <label className="block space-y-1 text-sm">
          <span>Description · optional</span>
          <textarea
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            maxLength={1000}
            rows={3}
            className={fieldStyle}
          />
        </label>
        <ErrorLine text={error} />
        <div className="flex justify-end gap-2">
          <button type="button" data-close onClick={onClose} className={buttonStyles.quiet}>
            Cancel
          </button>
          <button type="submit" disabled={busy || !title.trim()} className={buttonStyles.primary}>
            {busy ? 'Saving…' : 'Save list'}
          </button>
        </div>
      </form>
    </Dialog>
  );
}

/** Add films (W-LISTS-04): each film picked is added at the end; a second add is refused. */
export function AddFilmsDialog({
  listId,
  onAdded,
  onClose,
}: {
  listId: string;
  onAdded: (film: FilmResult) => void;
  onClose: () => void;
}) {
  const [error, setError] = useState<string | null>(null);

  async function add(film: FilmResult) {
    setError(null);
    try {
      await api(`/api/lists/${encodeURIComponent(listId)}/films`, {
        method: 'POST',
        body: { film_id: film.id },
      });
      onAdded(film);
    } catch (failure) {
      setError(failureText(failure, "Couldn't add the film. Try again."));
    }
  }

  return (
    <Dialog title="Add films" onClose={onClose}>
      <div className="space-y-3">
        <FilmSearch onPick={add} />
        <ErrorLine text={error} />
        <div className="flex justify-end">
          <button type="button" data-close onClick={onClose} className={buttonStyles.quiet}>
            Done
          </button>
        </div>
      </div>
    </Dialog>
  );
}

/** "Delete this list?" (W-LISTS-04, copy.md). */
export function DeleteListDialog({
  title,
  remove,
  onClose,
}: {
  title: string;
  remove: () => Promise<void>;
  onClose: () => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <Dialog title="Delete this list?" onClose={onClose}>
      <p className="text-sm text-neutral-300">
        “{title}” and its order will be gone. The films stay in your diary and watchlist.
      </p>
      <ErrorLine text={error} />
      <div className="flex justify-end gap-2 pt-4">
        <button type="button" data-close onClick={onClose} className={buttonStyles.quiet}>
          Cancel
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => {
            setBusy(true);
            remove().catch((failure: unknown) => {
              setError(failureText(failure, "Couldn't delete the list. Try again."));
              setBusy(false);
            });
          }}
          className={buttonStyles.danger}
        >
          Delete list
        </button>
      </div>
    </Dialog>
  );
}

const FRAMES = 4;

/**
 * W-PROFILE-03: the four favorite films of the lobby (FR-07.2): add from a search, move with
 * buttons (keyboard friendly), remove, then save the whole list at once.
 */
export function FavoritesDialog({
  initial,
  onSaved,
  onClose,
}: {
  initial: FilmCard[];
  onSaved: () => void;
  onClose: () => void;
}) {
  const [films, setFilms] = useState<FilmCard[]>(initial);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const full = films.length >= FRAMES;

  async function save() {
    setBusy(true);
    setError(null);
    try {
      await api(paths.favorites, { method: 'PUT', body: { films: films.map((film) => film.id) } });
      onSaved();
    } catch (failure) {
      setError(failureText(failure, "Couldn't save. Your changes are still here. Try again."));
      setBusy(false);
    }
  }

  return (
    <Dialog title="Favorite films" onClose={onClose}>
      <div className="space-y-4">
        <ol className="space-y-2">
          {films.map((film, n) => (
            <li key={film.id} className="flex items-center gap-2 rounded bg-neutral-800 px-3 py-2">
              <span className="w-4 font-mono text-xs text-neutral-400">{n + 1}</span>
              <span className="flex-1 truncate text-sm">{film.title}</span>
              <button
                type="button"
                aria-label={`Move up: ${film.title}`}
                disabled={n === 0}
                onClick={() => setFilms((all) => moved(all, n, -1))}
                className={buttonStyles.quiet}
              >
                ↑
              </button>
              <button
                type="button"
                aria-label={`Move down: ${film.title}`}
                disabled={n === films.length - 1}
                onClick={() => setFilms((all) => moved(all, n, 1))}
                className={buttonStyles.quiet}
              >
                ↓
              </button>
              <button
                type="button"
                aria-label={`Remove favorite: ${film.title}`}
                onClick={() => setFilms((all) => all.filter((other) => other.id !== film.id))}
                className={buttonStyles.quiet}
              >
                ✕
              </button>
            </li>
          ))}
        </ol>
        {full ? (
          <p className="text-sm text-neutral-400">Your four are full. Remove one to add another.</p>
        ) : (
          <FilmSearch
            label="Add a favorite"
            onPick={(film) =>
              setFilms((all) =>
                all.some((other) => other.id === film.id) || all.length >= FRAMES
                  ? all
                  : [
                      ...all,
                      {
                        id: film.id,
                        title: film.title,
                        release_year: film.release_year,
                        poster_path: film.poster_path,
                      },
                    ],
              )
            }
          />
        )}
        <ErrorLine text={error} />
        <div className="flex justify-end gap-2">
          <button type="button" data-close onClick={onClose} className={buttonStyles.quiet}>
            Cancel
          </button>
          <button type="button" disabled={busy} onClick={save} className={buttonStyles.primary}>
            {busy ? 'Saving…' : 'Save'}
          </button>
        </div>
      </div>
    </Dialog>
  );
}
