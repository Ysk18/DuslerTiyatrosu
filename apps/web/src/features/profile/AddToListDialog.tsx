import type { Schemas } from '@solaris/api-types';
import { useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { failureText, paths, usePaged } from './data.ts';
import { Dialog, ErrorLine, LoadMore, LoadState } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

type ListsPage = Schemas['ListsPageDto'];
type ListName = Pick<Schemas['ListSummaryDto'], 'id' | 'title'>;

const ID = 'W-LISTS-01';

/**
 * W-LISTS-01: puts a film on the viewer's own lists, or on a new one (FR-07.7). Each change is
 * saved at once. The API does not say which lists hold a film, so a list offers "Add" until the
 * film was added here or the server answered that it is already there.
 */
export function AddToListDialog({
  filmId,
  username,
  onClose,
}: {
  filmId: number;
  username: string;
  onClose: () => void;
}) {
  const lists = usePaged(
    (page) => paths.lists(username, page),
    (answer: ListsPage) => answer.lists,
  );
  const [holding, setHolding] = useState<ReadonlySet<string>>(new Set());
  const [title, setTitle] = useState('');
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Runs one change; `work` answers what to say when it is saved. */
  async function run(work: () => Promise<string>, generic: string) {
    setBusy(true);
    setDone(null);
    setError(null);
    try {
      setDone(await work());
    } catch (failure) {
      setError(failureText(failure, generic));
    } finally {
      setBusy(false);
    }
  }

  function mark(id: string, on: boolean) {
    setHolding((old) => {
      const next = new Set(old);
      if (on) next.add(id);
      else next.delete(id);
      return next;
    });
  }

  async function add(list: ListName): Promise<string> {
    try {
      await api(paths.listFilms(list.id), { method: 'POST', body: { film_id: filmId } });
    } catch (failure) {
      if (!(failure instanceof ApiError && failure.code === 'conflict')) throw failure;
      mark(list.id, true);
      return `Already on ${list.title}`;
    }
    mark(list.id, true);
    return `Added to ${list.title}`;
  }

  async function remove(list: ListName): Promise<string> {
    await api(paths.listFilm(list.id, filmId), { method: 'DELETE' });
    mark(list.id, false);
    return `Removed from ${list.title}`;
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
      try {
        return await add({ id, title: name });
      } finally {
        lists.retry();
      }
    }, "Couldn't add the film. Try again.");
  }

  return (
    <Dialog title="Add to list" testId={ID} onClose={onClose}>
      <div className="space-y-4">
        <LoadState
          loaded={lists.state}
          hiddenText="Your lists are not available."
          retry={lists.retry}
        >
          {({ items, hasMore }) => (
            <>
              {items.length === 0 && (
                <p className="text-sm text-neutral-400">You have no lists yet.</p>
              )}
              <ul className="space-y-2">
                {items.map((list) => {
                  const on = holding.has(list.id);
                  return (
                    <li
                      key={list.id}
                      className="flex items-center gap-3 rounded bg-neutral-800 px-3 py-2"
                    >
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-sm font-semibold">{list.title}</span>
                        <span className="text-xs text-neutral-400">
                          {list.film_count === 1 ? '1 film' : `${list.film_count} films`}
                        </span>
                      </span>
                      <button
                        type="button"
                        data-testid={`${ID}.list.${list.id}`}
                        aria-label={`${on ? 'Remove from' : 'Add to'} ${list.title}`}
                        disabled={busy}
                        onClick={() =>
                          void run(
                            () => (on ? remove(list) : add(list)),
                            on
                              ? "Couldn't remove the film. Try again."
                              : "Couldn't add the film. Try again.",
                          )
                        }
                        className={on ? buttonStyles.quiet : buttonStyles.secondary}
                      >
                        {on ? '✓ On this list · Remove' : 'Add'}
                      </button>
                    </li>
                  );
                })}
              </ul>
              {hasMore && <LoadMore onClick={lists.loadMore} busy={lists.loadingMore} />}
            </>
          )}
        </LoadState>
        <form onSubmit={create} className="flex flex-wrap items-end gap-2">
          <label className="min-w-0 flex-1 space-y-1 text-sm">
            <span>New list</span>
            <input
              data-testid={`${ID}.new-title`}
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              maxLength={100}
              className={fieldStyle}
            />
          </label>
          <button
            type="submit"
            data-testid={`${ID}.create`}
            disabled={busy || !title.trim()}
            className={buttonStyles.secondary}
          >
            Create and add
          </button>
        </form>
        {done && (
          <p role="status" className="text-sm text-neutral-200">
            {done}
          </p>
        )}
        <ErrorLine text={error} testId={`${ID}.error`} />
        <div className="flex justify-end">
          <button
            type="button"
            data-close
            data-testid={`${ID}.done`}
            onClick={onClose}
            className={buttonStyles.primary}
          >
            Done
          </button>
        </div>
      </div>
    </Dialog>
  );
}
