import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import ReportDialog from '../identity/ReportDialog.tsx';
import { ListablePoster } from './AddToListPoster.tsx';
import { failureText, moved, paths, useMe, usePaged, useToast } from './data.ts';
import { AddFilmsDialog, DeleteListDialog, ListTextsDialog } from './ListDialogs.tsx';
import { EmptyState, FilmCaption, FilmLink, LoadMore, LoadState, Poster, Toast } from './parts.tsx';
import { buttonStyles } from './styles.ts';

type List = Schemas['ListDto'];
type Open = 'add' | 'edit' | 'delete' | null;

/**
 * W-LISTS-03 / W-LISTS-04: a list with its films in the owner's order, numbered (FR-07.7,
 * FR-07.8). Login is optional; a removed or hidden list is "not found". The owner adds, removes
 * and reorders films, renames and deletes the list.
 */
export default function ListPage() {
  const { listId = '' } = useParams();
  // The list's own fields come with every page; the first page's are shown.
  const list = usePaged(
    (page) => paths.list(listId, page),
    (answer: List) => [answer],
  );
  // Kept here, above the reload, so a confirmation outlives the reloaded list.
  const [toast, showToast] = useToast();

  if (list.state.status === 'hidden') {
    return (
      <section className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center">
        <h1 className="text-3xl font-bold">List not found</h1>
        <p className="text-neutral-400">This list does not exist, or its owner keeps it private.</p>
      </section>
    );
  }

  return (
    <>
      <LoadState loaded={list.state} hiddenText="" retry={list.retry}>
        {({ items: pages, hasMore }) =>
          pages[0] ? (
            <ListView
              list={pages[0]}
              films={pages.flatMap((page) => page.films)}
              hasMore={hasMore}
              loadMore={list.loadMore}
              loadingMore={list.loadingMore}
              reload={list.retry}
              showToast={showToast}
            />
          ) : null
        }
      </LoadState>
      <Toast toast={toast} />
    </>
  );
}

function ListView({
  list,
  films,
  hasMore,
  loadMore,
  loadingMore,
  reload,
  showToast,
}: {
  list: List;
  films: Schemas['ProfileFilmCard'][];
  hasMore: boolean;
  loadMore: () => void;
  loadingMore: boolean;
  reload: () => void;
  showToast: (text: string) => void;
}) {
  const navigate = useNavigate();
  const me = useMe();
  const own = me !== null && me.username.toLowerCase() === list.username.toLowerCase();
  const [open, setOpen] = useState<Open>(null);
  const [reporting, setReporting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function changed(message: string) {
    setOpen(null);
    showToast(message);
    reload();
  }

  async function write(run: () => Promise<unknown>, message: string) {
    setError(null);
    try {
      await run();
      changed(message);
    } catch (failure) {
      setError(failureText(failure, "Couldn't save the change. Try again."));
    }
  }

  function move(index: number, step: -1 | 1) {
    const order = moved(films, index, step).map((film) => film.id);
    void write(
      () => api(paths.listOrder(list.id), { method: 'PUT', body: { films: order } }),
      'Order saved',
    );
  }

  return (
    <article data-testid="W-LISTS-03" className="space-y-6 py-8">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-3xl font-bold">{list.title}</h1>
          <p className="text-sm text-neutral-400">
            A list by{' '}
            <Link
              to={`/u/${list.username}`}
              className="text-neutral-200 underline underline-offset-4"
            >
              {list.username}
            </Link>
          </p>
          {list.description && (
            <p className="max-w-2xl whitespace-pre-line text-neutral-300">{list.description}</p>
          )}
        </div>
        {me !== null && !own && (
          // FR-02.11: a signed-in visitor reports someone else's list (W-SAFETY-03).
          <button
            type="button"
            data-testid="W-LISTS-03.report"
            onClick={() => setReporting(true)}
            className={buttonStyles.quiet}
          >
            Report list
          </button>
        )}
        {reporting && (
          <ReportDialog
            target={{ kind: 'list', id: list.id }}
            context={`${list.title} by @${list.username}`}
            onClose={() => setReporting(false)}
          />
        )}
        {own && (
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              data-testid="W-LISTS-03.add-films"
              onClick={() => setOpen('add')}
              className={buttonStyles.primary}
            >
              Add films
            </button>
            <button
              type="button"
              data-testid="W-LISTS-03.edit"
              onClick={() => setOpen('edit')}
              className={buttonStyles.secondary}
            >
              Edit list
            </button>
            <button
              type="button"
              data-testid="W-LISTS-03.delete"
              onClick={() => setOpen('delete')}
              className={buttonStyles.quiet}
            >
              Delete list
            </button>
          </div>
        )}
      </header>

      {error && (
        <p role="alert" className="text-sm text-red-300">
          {error}
        </p>
      )}
      {own && hasMore && (
        <p className="text-sm text-neutral-400">Load every film to change the order.</p>
      )}

      {films.length === 0 ? (
        <EmptyState title="This list is empty" />
      ) : (
        <ol className="grid grid-cols-3 gap-3 sm:grid-cols-4 md:grid-cols-6">
          {films.map((film, n) => (
            <li key={film.id}>
              <span className="font-mono text-xs text-neutral-500">{n + 1}</span>
              <ListablePoster film={film}>
                <FilmLink film={film}>
                  <Poster film={film} />
                  <FilmCaption film={film} />
                </FilmLink>
              </ListablePoster>
              {own && (
                <div className="mt-1 flex justify-between">
                  {!hasMore && (
                    <>
                      <button
                        type="button"
                        aria-label={`Move up: ${film.title}`}
                        disabled={n === 0}
                        onClick={() => move(n, -1)}
                        className={buttonStyles.quiet}
                      >
                        ↑
                      </button>
                      <button
                        type="button"
                        aria-label={`Move down: ${film.title}`}
                        disabled={n === films.length - 1}
                        onClick={() => move(n, 1)}
                        className={buttonStyles.quiet}
                      >
                        ↓
                      </button>
                    </>
                  )}
                  <button
                    type="button"
                    aria-label={`Remove from list: ${film.title}`}
                    onClick={() =>
                      void write(
                        () => api(paths.listFilm(list.id, film.id), { method: 'DELETE' }),
                        `Removed from ${list.title}`,
                      )
                    }
                    className={buttonStyles.quiet}
                  >
                    ✕
                  </button>
                </div>
              )}
            </li>
          ))}
        </ol>
      )}
      {hasMore && <LoadMore onClick={loadMore} busy={loadingMore} />}

      {open === 'add' && (
        <AddFilmsDialog
          listId={list.id}
          onClose={() => setOpen(null)}
          onAdded={() => changed(`Added to ${list.title}`)}
        />
      )}
      {open === 'edit' && (
        <ListTextsDialog
          heading="Edit list"
          initial={{ title: list.title, description: list.description ?? null }}
          onClose={() => setOpen(null)}
          save={async (texts) => {
            await api(paths.listEdit(list.id), { method: 'PUT', body: texts });
            changed('List saved');
          }}
        />
      )}
      {open === 'delete' && (
        <DeleteListDialog
          title={list.title}
          onClose={() => setOpen(null)}
          remove={async () => {
            await api(paths.listEdit(list.id), { method: 'DELETE' });
            navigate(`/u/${list.username}?tab=lists`);
          }}
        />
      )}
    </article>
  );
}
