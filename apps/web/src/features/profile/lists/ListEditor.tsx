import type { Schemas } from '@solaris/api-types';
import { type DragEvent, useEffect, useRef, useState } from 'react';
import { useBlocker, useNavigate, useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { paths } from '../../../app/paths.ts';
import {
  Button,
  Confirmation,
  cx,
  ErrorState,
  Icon,
  NotFound,
  Skeleton,
  TextField,
  useToast,
  useLayout,
  useRetryWhenOnline,
} from '../../../design/index.ts';
import { countOf, endpoints, type FilmCard, moved, sameUser, useMe } from '../data.ts';
import { useFocusAfter } from '../hooks.ts';
import { BackLink, Caption, FilmTitle, RowMenu, Thumb } from '../parts.tsx';
import { FilmChecklist } from './FilmChecklist.tsx';

const ID = 'W-LISTS-04';
const TITLE_LIMIT = 100;
const DESCRIPTION_LIMIT = 500;

interface Original {
  title: string;
  description: string;
  films: FilmCard[];
  username: string;
}

type Load =
  | { status: 'loading' }
  | { status: 'hidden' }
  | { status: 'failed' }
  | { status: 'ready'; list: Original };

/** Reads every page of a list (500 films at most, 30 a page): the editor saves the whole order. */
async function readAll(id: string, signal: AbortSignal): Promise<Original> {
  let page = 1;
  let first: Schemas['ListDto'] | null = null;
  const films: FilmCard[] = [];
  for (;;) {
    const answer = await api<Schemas['ListDto']>(endpoints.list(id, page), { signal });
    first ??= answer;
    films.push(...answer.films);
    if (!answer.has_more || page >= 20) break;
    page += 1;
  }
  return {
    title: first.title,
    description: first.description ?? '',
    films,
    username: first.username,
  };
}

/**
 * W-LISTS-04 · a new list (`/lists/new`) or the owner's editor: title (1–100) and an optional
 * description, the films in order (drag, the arrow buttons or the keyboard on the handle),
 * Remove, the Add films panel, Delete list. Everything is saved once with Save list, the films
 * ticked in the panel too (WPR-010); leaving with changes asks first.
 */
export default function ListEditor() {
  const { listId } = useParams();
  const me = useMe();
  const [load, setLoad] = useState<Load>(
    listId
      ? { status: 'loading' }
      : { status: 'ready', list: { title: '', description: '', films: [], username: '' } },
  );
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!listId) return;
    const controller = new AbortController();
    readAll(listId, controller.signal)
      .then((list) => setLoad({ status: 'ready', list }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        setLoad(
          error instanceof ApiError && error.status === 404
            ? { status: 'hidden' }
            : { status: 'failed' },
        );
      });
    return () => controller.abort();
  }, [listId, attempt]);

  useRetryWhenOnline(load.status === 'failed', () => setAttempt((n) => n + 1));

  if (load.status === 'hidden') return <NotFound />;
  if (load.status === 'failed')
    return (
      <ErrorState
        variant="page"
        title="Couldn’t load this list"
        text="Check your connection and try again."
        onRetry={() => setAttempt((n) => n + 1)}
      />
    );
  if (load.status === 'loading' || !me)
    return (
      <div aria-busy="true" className="flex flex-col gap-3">
        {Array.from({ length: 5 }, (_, index) => (
          <Skeleton key={index} shape="row" />
        ))}
      </div>
    );
  if (listId && !sameUser(load.list.username, me.username)) return <NotFound />;
  return <Editor listId={listId ?? null} original={load.list} username={me.username} />;
}

function Editor({
  listId,
  original,
  username,
}: {
  listId: string | null;
  original: Original;
  username: string;
}) {
  const navigate = useNavigate();
  const toast = useToast();
  const [title, setTitle] = useState(original.title);
  const [description, setDescription] = useState(original.description);
  const [films, setFilms] = useState(original.films);
  // Films ticked in the Add films panel; Save list adds them as "Add N films" does.
  const [ticked, setTicked] = useState<FilmCard[]>([]);
  const focusAfter = useFocusAfter();
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [done, setDone] = useState(false);
  const [dragged, setDragged] = useState<number | null>(null);
  const [announcement, setAnnouncement] = useState('');
  const phone = useLayout() === 'phone';

  function takeOut(film: (typeof films)[number]) {
    const at = films.findIndex((f) => f.id === film.id);
    const next = films[at + 1] ?? films[at - 1];
    // The pressed button is gone with its row: on to the next film's (WPR-046).
    focusAfter(() =>
      document.querySelector<HTMLElement>(
        next ? `[data-testid="${ID}.handle-${next.id}"]` : `[data-testid="${ID}.add.search"]`,
      ),
    );
    setFilms(films.filter((f) => f.id !== film.id));
    setAnnouncement(`${film.title} removed.`);
  }

  const textsChanged = title !== original.title || description !== original.description;
  const filmsChanged =
    ticked.length > 0 ||
    films.length !== original.films.length ||
    films.some((film, index) => film.id !== original.films[index].id);
  const dirty = !done && (textsChanged || filmsChanged);
  const allowLeaving = useRef(false);
  // A new list created by a save whose films then failed: trying again saves to it, not a second.
  const created = useRef<string | null>(null);
  const blocker = useBlocker(() => dirty && !allowLeaving.current);

  function move(index: number, step: number) {
    if (index + step < 0 || index + step >= films.length) return;
    setFilms(moved(films, index, step));
    setAnnouncement(
      `${films[index].title} moved to position ${index + step + 1} of ${films.length}.`,
    );
  }

  function onDrop(event: DragEvent, index: number) {
    event.preventDefault();
    if (dragged === null || dragged === index) return;
    move(dragged, index - dragged);
    setDragged(null);
  }

  async function save() {
    if (!title.trim()) return;
    setSaving(true);
    setError(null);
    try {
      const body = { title: title.trim(), description: description.trim() ? description : null };
      let id = listId ?? created.current;
      if (!id) {
        id = (await api<{ id: string }>(endpoints.newList, { method: 'POST', body })).id;
        created.current = id;
      } else if (textsChanged) {
        await api(endpoints.listEdit(id), { method: 'PUT', body });
      }
      // The whole list in its new order, in one call: added, removed and moved films at once
      // (BG-PROF-11, UI-075).
      if (filmsChanged) {
        await api(endpoints.listFilms(id), {
          method: 'PUT',
          body: { films: [...films, ...ticked].map((film) => film.id) },
        });
      }
      setDone(true);
      allowLeaving.current = true;
      toast.show({ message: listId ? 'List saved' : 'List created', tone: 'success' });
      navigate(`/lists/${encodeURIComponent(id)}`, { replace: true });
    } catch (failure) {
      if (
        failure instanceof ApiError &&
        (failure.code === 'validation' || failure.code === 'conflict')
      ) {
        setError(failure.message);
      } else {
        setError('Couldn’t save. Your changes are still here.');
      }
    } finally {
      setSaving(false);
    }
  }

  async function remove() {
    if (!listId) return;
    setDeleteBusy(true);
    try {
      await api(endpoints.listEdit(listId), { method: 'DELETE' });
      setDone(true);
      allowLeaving.current = true;
      toast.show({ message: 'List deleted', tone: 'success' });
      navigate(paths.cinema(username), { replace: true });
    } catch {
      setDeleting(false);
      setError('Couldn’t delete the list. Try again.');
    } finally {
      setDeleteBusy(false);
    }
  }

  return (
    <div data-testid={ID} className="flex flex-col gap-6">
      <BackLink
        to={listId ? `/lists/${encodeURIComponent(listId)}` : paths.cinema(username, 'lists')}
      >
        {listId ? original.title : 'Your lists'}
      </BackLink>
      <h1 className="sr-only">{listId ? 'Edit list' : 'New list'}</h1>
      <div className="flex flex-col gap-6 laptop-compact:flex-row laptop-compact:items-start">
        <div className="flex min-w-0 flex-1 flex-col gap-5">
          <div className="flex flex-col gap-3 rounded-l bg-surface-1 p-4">
            <TextField
              label="Title"
              value={title}
              onChange={(value) => {
                setTitle(value);
                setError(null);
              }}
              counterLimit={TITLE_LIMIT}
              alwaysCount
              testId={`${ID}.title`}
            />
            <TextField
              label="Description · optional"
              multiline
              rows={2}
              value={description}
              onChange={(value) => {
                setDescription(value);
                setError(null);
              }}
              counterLimit={DESCRIPTION_LIMIT}
              alwaysCount
              testId={`${ID}.description`}
            />
            {error && (
              <p role="alert" className="flex items-start gap-2 type-body-m text-danger-text">
                <Icon name="error" size={18} className="mt-0.5 shrink-0" />
                {error}
              </p>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <Caption>
              {countOf(films.length, false, 'film')}
              {films.length > 1 ? ' · Drag to reorder' : ''}
            </Caption>
            {listId && (
              <Button
                variant="destructive"
                size="s"
                icon="delete"
                testId={`${ID}.delete`}
                className="ml-auto"
                onClick={() => setDeleting(true)}
              >
                Delete list
              </Button>
            )}
          </div>
          {films.length === 0 ? (
            <p className="rounded-l border border-dashed border-outline-subtle p-5 type-body-m text-text-secondary">
              No films yet. Add some with the search{' '}
              <span className="laptop-compact:hidden">below</span>
              <span className="hidden laptop-compact:inline">on the right</span>.
            </p>
          ) : (
            <ol className="flex flex-col" aria-label="Films in this list">
              {films.map((film, index) => (
                <li
                  key={film.id}
                  draggable
                  onDragStart={() => setDragged(index)}
                  onDragOver={(event) => event.preventDefault()}
                  onDrop={(event) => onDrop(event, index)}
                  onDragEnd={() => setDragged(null)}
                  className={cx(
                    'flex items-center gap-2 border-b border-outline-subtle py-2 tablet:gap-3',
                    dragged === index && 'rounded-m bg-surface-2 outline-2 outline-accent-text',
                  )}
                >
                  <button
                    type="button"
                    aria-label={`Reorder: ${film.title}. Use the up and down arrow keys.`}
                    data-testid={`${ID}.handle-${film.id}`}
                    onKeyDown={(event) => {
                      if (event.key === 'ArrowUp') {
                        event.preventDefault();
                        move(index, -1);
                      } else if (event.key === 'ArrowDown') {
                        event.preventDefault();
                        move(index, 1);
                      }
                    }}
                    className="grid size-11 shrink-0 cursor-grab place-items-center rounded-full text-text-tertiary hover:bg-surface-2"
                  >
                    <Icon name="drag_indicator" size={22} />
                  </button>
                  <span className="w-8 shrink-0 text-center type-display-s text-text-secondary">
                    {index + 1}
                  </span>
                  <Thumb film={film} className="hidden w-11 phone:block" />
                  <div className="min-w-0 flex-1">
                    <FilmTitle film={film} />
                  </div>
                  {phone ? (
                    <RowMenu
                      title={film.title}
                      entries={[
                        ...(index > 0
                          ? [
                              {
                                kind: 'button' as const,
                                label: 'Move up',
                                icon: 'arrow_upward',
                                onSelect: () => move(index, -1),
                              },
                            ]
                          : []),
                        ...(index < films.length - 1
                          ? [
                              {
                                kind: 'button' as const,
                                label: 'Move down',
                                icon: 'arrow_downward',
                                onSelect: () => move(index, 1),
                              },
                            ]
                          : []),
                        {
                          kind: 'button',
                          label: 'Remove from list',
                          icon: 'do_not_disturb_on',
                          danger: true,
                          onSelect: () => takeOut(film),
                        },
                      ]}
                    />
                  ) : (
                    <>
                      <Button
                        size="s"
                        variant="ghost"
                        icon="arrow_upward"
                        label={`Move up: ${film.title}`}
                        disabled={index === 0}
                        onClick={() => move(index, -1)}
                      />
                      <Button
                        size="s"
                        variant="ghost"
                        icon="arrow_downward"
                        label={`Move down: ${film.title}`}
                        disabled={index === films.length - 1}
                        onClick={() => move(index, 1)}
                      />
                      <Button
                        size="s"
                        variant="ghost"
                        icon="close"
                        label={`Remove from list: ${film.title}`}
                        onClick={() => takeOut(film)}
                      />
                    </>
                  )}
                </li>
              ))}
            </ol>
          )}
          <p aria-live="polite" className="sr-only">
            {announcement}
          </p>
        </div>
        <aside
          aria-labelledby="add-films-heading"
          className="flex flex-col gap-3 rounded-l bg-surface-1 p-4 laptop-compact:sticky laptop-compact:top-6 laptop-compact:w-90 laptop-compact:shrink-0"
        >
          <h2 id="add-films-heading" className="type-display-s uppercase">
            Add films
          </h2>
          <FilmChecklist
            id={`${ID}.add`}
            onList={new Set(films.map((film) => film.id))}
            ticked={ticked}
            onTicked={setTicked}
            onAdd={(picked) => {
              setFilms([...films, ...picked]);
              setAnnouncement(`${picked.length} ${picked.length === 1 ? 'film' : 'films'} added.`);
            }}
          />
        </aside>
      </div>

      <div className="sticky bottom-(--spacing-bottom-nav) z-10 -mx-4 flex items-center gap-3 border-t border-outline-subtle bg-surface-2 px-4 py-3 laptop-compact:bottom-0 laptop-compact:-mx-8 laptop-compact:px-8">
        <p
          className="flex flex-1 items-center gap-2 type-body-m text-text-secondary"
          aria-live="polite"
        >
          {dirty && <Icon name="edit_note" size={20} className="text-warning-text" />}
          {saving
            ? 'Saving the list…'
            : dirty
              ? 'Unsaved changes'
              : listId
                ? 'No changes yet'
                : 'A new list'}
        </p>
        <Button
          variant="secondary"
          testId={`${ID}.cancel`}
          onClick={() =>
            navigate(
              listId ? `/lists/${encodeURIComponent(listId)}` : paths.cinema(username, 'lists'),
            )
          }
        >
          Cancel
        </Button>
        <Button
          variant="primary"
          testId={`${ID}.save`}
          loading={saving}
          loadingLabel="Saving"
          disabledReason={title.trim() ? undefined : 'Write a title first'}
          onClick={() => void save()}
        >
          Save list
        </Button>
      </div>

      {blocker.state === 'blocked' && (
        <Confirmation
          title="Leave without saving?"
          text="Your changes to this list will be lost."
          cancelLabel="Keep editing"
          confirmLabel="Leave"
          destructive
          onCancel={() => blocker.reset()}
          onConfirm={() => blocker.proceed()}
        />
      )}
      {deleting && (
        <Confirmation
          title="Delete this list?"
          text={`“${original.title}” and its order will be gone. The films stay in your diary and watchlist.`}
          confirmLabel="Delete list"
          destructive
          busy={deleteBusy}
          testId={`${ID}.delete-dialog`}
          cancelTestId={`${ID}.delete-dialog.cancel`}
          confirm={{ testId: `${ID}.delete-dialog.confirm` }}
          onCancel={() => setDeleting(false)}
          onConfirm={() => void remove()}
        />
      )}
    </div>
  );
}
