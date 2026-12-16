import type { Schemas } from '@solaris/api-types';
import { useId, useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import Button from '../../design/Button.tsx';
import Icon from '../../design/Icon.tsx';
import PosterArt from '../../design/PosterArt.tsx';
import { fieldClass } from '../../design/styles.ts';
import Dialog from '../identity/Dialog.tsx';
import { failureText, paths, posterUrl, usePaged, type FilmCard } from './data.ts';
import { ErrorLine, LoadMore, LoadState } from './parts.tsx';

type ListsPage = Schemas['ListsPageDto'];
type ListSummary = Schemas['ListSummaryDto'];
type ListName = Pick<ListSummary, 'id' | 'title'>;

const ID = 'W-LISTS-01';

/** What the dialog knows of a list after this visit's changes. */
type Change = { on: boolean; added: number };

const filmsText = (count: number) => (count === 1 ? '1 film' : `${count} films`);

/**
 * W-LISTS-01 (frame F10): puts a film on the viewer's own lists, from the film page or a poster
 * (FR-07.7). A tick or an untick is saved at once and told with a toast ("Added to {list}",
 * "Removed from {list}", copy.md); "New list" opens a field inline that makes a list with the film
 * on it (as M-LISTS-01.new-list-inline). The API does not say which lists hold a film, so a list
 * starts ticked only when the film is among its first films (the preview); adding it to a list
 * that holds it already just ticks it.
 */
export function AddToListDialog({
  film,
  username,
  onClose,
  showToast,
}: {
  film: Pick<FilmCard, 'id' | 'title' | 'release_year' | 'poster_path'>;
  username: string;
  onClose: () => void;
  showToast: (text: string) => void;
}) {
  const lists = usePaged(
    (page) => paths.lists(username, page),
    (answer: ListsPage) => answer.lists,
  );
  const [changes, setChanges] = useState<ReadonlyMap<string, Change>>(new Map());
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [naming, setNaming] = useState(false);
  const [title, setTitle] = useState('');
  const idPrefix = useId();

  function isOn(list: ListSummary): boolean {
    return changes.get(list.id)?.on ?? list.preview.some((shown) => shown.id === film.id);
  }

  function count(list: ListSummary): number {
    return list.film_count + (changes.get(list.id)?.added ?? 0);
  }

  function change(id: string, on: boolean, added: number) {
    setChanges((old) => {
      const next = new Map(old);
      next.set(id, { on, added: (old.get(id)?.added ?? 0) + added });
      return next;
    });
  }

  /** Runs one change; `work` answers the toast. */
  async function run(work: () => Promise<string>, generic: string) {
    setBusy(true);
    setError(null);
    try {
      showToast(await work());
    } catch (failure) {
      setError(failureText(failure, generic));
    } finally {
      setBusy(false);
    }
  }

  async function add(list: ListName): Promise<string> {
    try {
      await api(paths.listFilms(list.id), { method: 'POST', body: { film_id: film.id } });
      change(list.id, true, 1);
    } catch (failure) {
      // Already on the list: the end is the same, so the box is ticked and the count stays.
      if (!(failure instanceof ApiError && failure.code === 'conflict')) throw failure;
      change(list.id, true, 0);
    }
    return `Added to ${list.title}`;
  }

  async function remove(list: ListName): Promise<string> {
    await api(paths.listFilm(list.id, film.id), { method: 'DELETE' });
    change(list.id, false, -1);
    return `Removed from ${list.title}`;
  }

  function toggle(list: ListSummary) {
    const on = isOn(list);
    void run(
      () => (on ? remove(list) : add(list)),
      on ? "Couldn't remove the film. Try again." : "Couldn't add the film. Try again.",
    );
  }

  function create(event: FormEvent) {
    event.preventDefault();
    const name = title.trim();
    void run(async () => {
      const { id } = await api<Schemas['CreatedList']>(paths.newList, {
        method: 'POST',
        body: { title: name, description: null },
      });
      // From here on the list exists: it shows above, also when the film could not be added.
      setTitle('');
      setNaming(false);
      try {
        return await add({ id, title: name });
      } finally {
        lists.retry();
      }
    }, "Couldn't add the film. Try again.");
  }

  return (
    // `closable`: F10's close button in the top-right corner (C-DIALOG's own round button).
    <Dialog title="Add to list" testId={ID} onClose={onClose} closable>
      <div
        data-testid={`${ID}.film`}
        className="flex items-center gap-3 rounded-m bg-surface-2 p-2"
      >
        <PosterArt
          src={posterUrl(film.poster_path)}
          title={film.title}
          compact
          className="w-9 shrink-0 rounded-[3px]"
        />
        <p className="min-w-0 text-sm leading-[normal] font-semibold [overflow-wrap:anywhere]">
          {film.title}
          {film.release_year != null && (
            <span className="font-normal text-tertiary"> {film.release_year}</span>
          )}
        </p>
      </div>
      <LoadState
        loaded={lists.state}
        hiddenText="Your lists are not available."
        retry={lists.retry}
      >
        {({ items, hasMore }) => (
          <div role="group" aria-label="Your lists" className="flex flex-col">
            {items.length === 0 && (
              <p className="py-3 text-sm text-tertiary">You have no lists yet.</p>
            )}
            {items.map((list) => {
              const on = isOn(list);
              const countId = `${idPrefix}-${list.id}`;
              return (
                <label
                  key={list.id}
                  className="flex min-h-[53px] cursor-pointer items-center gap-3 border-b border-outline-subtle px-1"
                >
                  <input
                    type="checkbox"
                    data-testid={`${ID}.list.${list.id}`}
                    aria-label={list.title}
                    aria-describedby={countId}
                    checked={on}
                    disabled={busy}
                    onChange={() => toggle(list)}
                    className="peer sr-only"
                  />
                  <span
                    aria-hidden="true"
                    className="grid size-6 shrink-0 place-items-center rounded-[6px] border-2 border-outline-strong peer-checked:border-accent-fill peer-checked:bg-accent-fill peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent-text"
                  >
                    {on && <Icon name="check" className="size-[18px] text-accent-on-fill" />}
                  </span>
                  <span className="min-w-0 flex-1 truncate text-[15px] leading-[normal]">
                    {list.title}
                  </span>
                  <span
                    id={countId}
                    className="font-mono text-[11px] leading-[normal] font-medium text-tertiary"
                  >
                    <span aria-hidden="true">{count(list)}</span>
                    <span className="sr-only">{filmsText(count(list))}</span>
                  </span>
                </label>
              );
            })}
            {hasMore && <LoadMore onClick={lists.loadMore} busy={lists.loadingMore} />}
            {naming ? (
              <form onSubmit={create} className="flex gap-2 pt-3">
                <input
                  data-testid={`${ID}.new-title`}
                  aria-label="New list"
                  placeholder="List name"
                  value={title}
                  onChange={(event) => setTitle(event.target.value)}
                  maxLength={100}
                  // The field opens on the user's own click: taking the focus is expected.
                  autoFocus
                  className={`${fieldClass} min-w-0 flex-1`}
                />
                <Button type="submit" data-testid={`${ID}.create`} disabled={busy || !title.trim()}>
                  Create
                </Button>
              </form>
            ) : (
              <button
                type="button"
                data-testid={`${ID}.new-list`}
                onClick={() => setNaming(true)}
                disabled={busy}
                className="flex min-h-[52px] items-center gap-3 rounded-m px-1 text-base font-semibold text-accent-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
              >
                <Icon name="add" />
                New list
              </button>
            )}
          </div>
        )}
      </LoadState>
      <ErrorLine text={error} testId={`${ID}.error`} />
      <div className="flex justify-end">
        <Button data-testid={`${ID}.done`} onClick={onClose}>
          Done
        </Button>
      </div>
    </Dialog>
  );
}
