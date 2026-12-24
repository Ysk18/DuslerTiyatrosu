import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { Button, cx, Dialog, Icon, TextField, useToast } from '../../../design/index.ts';
import { countOf, endpoints, type FilmCard, failureText, type ListSummary } from '../data.ts';
import { Thumb } from '../parts.tsx';

const ID = 'W-LISTS-01';

/** Enough for 3,000 lists; a stop for an answer that always says there is more. */
const MAX_PAGES = 100;

type Membership = Record<string, boolean | undefined>;

/**
 * W-LISTS-01 · add a film to my lists: each list is a checkbox that saves at once (with a
 * toast), and "New list" creates one with the film in it. The ticks come from one read, the
 * film's state for me with the lists that hold it (BG-PROF-08); without that answer every box
 * starts unticked, and ticking a list that already holds the film answers 409 and ticks it.
 *
 * Exported for the film page and posters elsewhere (discovery, search).
 */
export default function AddToListDialog({
  film,
  username,
  onClose,
}: {
  film: FilmCard;
  /** The signed-in user. */
  username: string;
  onClose: () => void;
}) {
  const toast = useToast();
  const [lists, setLists] = useState<ListSummary[] | null | 'failed'>(null);
  // Some of my lists could not be read: the ones shown are not all.
  const [incomplete, setIncomplete] = useState(false);
  const [member, setMember] = useState<Membership>({});
  // The lists holding the film, from the film state; `null` until it answered.
  const [holding, setHolding] = useState<Set<string> | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [title, setTitle] = useState('');
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    const signal = controller.signal;
    // Every page: any of my lists can take the film (WPR-011).
    async function readLists() {
      for (let page = 1; page <= MAX_PAGES; page += 1) {
        const answer = await api<Schemas['ListsPageDto']>(endpoints.lists(username, page), {
          signal,
        });
        if (signal.aborted) return;
        setLists((now) => {
          const known = Array.isArray(now) ? now : [];
          const ids = new Set(known.map((list) => list.id));
          return [...known, ...answer.lists.filter((list) => !ids.has(list.id))];
        });
        if (!answer.has_more) return;
      }
    }
    readLists().catch(() => {
      if (signal.aborted) return;
      setLists((now) => (Array.isArray(now) ? now : 'failed'));
      setIncomplete(true);
    });
    api<Schemas['FilmStateDto']>(endpoints.filmState(film.id), { signal })
      .then((state) => setHolding(new Set(state.lists)))
      .catch(() => {
        if (!signal.aborted) setHolding(new Set());
      });
    return () => controller.abort();
  }, [username, film.id]);

  const holds = (id: string) => member[id] ?? holding?.has(id) ?? false;

  async function toggle(list: ListSummary) {
    const adding = !holds(list.id);
    setBusy(list.id);
    setError(null);
    try {
      if (adding) {
        await api(endpoints.listFilms(list.id), { method: 'POST', body: { film_id: film.id } });
      } else {
        await api(endpoints.listFilm(list.id, film.id), { method: 'DELETE' });
      }
      setMember({ ...member, [list.id]: adding });
      setLists((now) =>
        Array.isArray(now)
          ? now.map((item) =>
              item.id === list.id
                ? { ...item, film_count: Math.max(0, item.film_count + (adding ? 1 : -1)) }
                : item,
            )
          : now,
      );
      toast.show({
        message: `${adding ? 'Added to' : 'Removed from'} ${list.title}`,
        tone: 'success',
      });
    } catch (failure) {
      if (adding && failure instanceof ApiError && failure.status === 409) {
        setMember({ ...member, [list.id]: true });
      } else {
        setError(failureText(failure, 'Couldn’t change the list. Try again.'));
      }
    } finally {
      setBusy(null);
    }
  }

  async function create() {
    if (!title.trim()) return;
    setBusy('new');
    setError(null);
    try {
      const created = await api<{ id: string }>(endpoints.newList, {
        method: 'POST',
        body: { title: title.trim(), description: null },
      });
      await api(endpoints.listFilms(created.id), { method: 'POST', body: { film_id: film.id } });
      const list = {
        id: created.id,
        title: title.trim(),
        description: null,
        film_count: 1,
        preview: [film],
      };
      setLists((now) => (Array.isArray(now) ? [list, ...now] : [list]));
      setMember({ ...member, [created.id]: true });
      setTitle('');
      setCreating(false);
      toast.show({ message: `Added to ${list.title}`, tone: 'success' });
    } catch (failure) {
      setError(failureText(failure, 'Couldn’t create the list. Try again.'));
    } finally {
      setBusy(null);
    }
  }

  return (
    <Dialog
      title="Add to list"
      testId={ID}
      onClose={onClose}
      actions={
        <Button variant="primary" testId={`${ID}.done`} onClick={onClose}>
          Done
        </Button>
      }
    >
      <div className="flex items-center gap-3">
        <Thumb film={film} className="w-10" />
        <span className="flex min-w-0 flex-col">
          <span className="type-title-m [overflow-wrap:anywhere]">{film.title}</span>
          {film.release_year && (
            <span className="type-body-m text-text-tertiary">{film.release_year}</span>
          )}
        </span>
      </div>
      {lists === null && <p className="type-body-m text-text-secondary">Loading your lists…</p>}
      {lists === 'failed' && (
        <p className="type-body-m text-danger-text">
          Couldn’t load your lists. Close and try again.
        </p>
      )}
      {Array.isArray(lists) && (
        <ul className="flex max-h-80 flex-col overflow-y-auto" aria-label="Your lists">
          {lists.map((list) => {
            const checked = holds(list.id);
            const known = holding !== null || member[list.id] !== undefined;
            return (
              <li key={list.id}>
                <label
                  className={cx(
                    'flex min-h-12 cursor-pointer items-center gap-3 rounded-m px-2 hover:bg-surface-2',
                    (!known || busy === list.id) && 'opacity-60',
                  )}
                >
                  <input
                    type="checkbox"
                    checked={checked}
                    disabled={!known || busy !== null}
                    onChange={() => void toggle(list)}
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
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="type-title-m [overflow-wrap:anywhere]">{list.title}</span>
                    <span className="type-mono-s text-text-tertiary uppercase">
                      {countOf(list.film_count, false, 'film')}
                    </span>
                  </span>
                </label>
              </li>
            );
          })}
          {lists.length === 0 && !creating && (
            <li className="type-body-m text-text-secondary">You have no lists yet.</li>
          )}
        </ul>
      )}
      {Array.isArray(lists) && incomplete && (
        <p role="alert" className="type-body-m text-danger-text">
          Couldn’t load all your lists. Close and try again.
        </p>
      )}
      {creating ? (
        <div className="flex items-end gap-2">
          <div className="flex-1">
            <TextField
              label="New list title"
              value={title}
              onChange={setTitle}
              counterLimit={100}
              testId={`${ID}.new-title`}
              onKeyDown={(event) => {
                if (event.key === 'Enter') void create();
              }}
            />
          </div>
          <Button
            variant="secondary"
            loading={busy === 'new'}
            loadingLabel="Creating"
            disabledReason={title.trim() ? undefined : 'Write a title'}
            onClick={() => void create()}
          >
            Create
          </Button>
        </div>
      ) : (
        <Button
          variant="ghost"
          icon="add"
          testId={`${ID}.new-list`}
          className="self-start"
          onClick={() => setCreating(true)}
        >
          New list
        </Button>
      )}
      {error && (
        <p role="alert" className="type-body-m text-danger-text">
          {error}
        </p>
      )}
    </Dialog>
  );
}
