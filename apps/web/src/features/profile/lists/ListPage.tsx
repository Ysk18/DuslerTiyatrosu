import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { paths } from '../../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../../app/shellOptions.ts';
import {
  Avatar,
  BlueTick,
  Button,
  ButtonLink,
  Dialog,
  EmptyState,
  ErrorState,
  NotFound,
  PosterCard,
  Segmented,
  Skeleton,
  type MenuEntry,
  UserLink,
  useLayout,
  useToast,
} from '../../../design/index.ts';
import SafetyMenu from '../../../safety/SafetyMenu.tsx';
import { blockedToast } from '../../../safety/safety.ts';
import {
  cinemaOf,
  countOf,
  endpoints,
  type FilmCard,
  sameUser,
  toPoster,
  useMe,
  usePaged,
  useResource,
  type Lobby,
  shownName,
} from '../data.ts';
import { BackLink, Caption, Directors, FilmTitle, LoadMore, RowMenu, Thumb } from '../parts.tsx';
import AddToListDialog from './AddToListDialog.tsx';
import { useListSize } from './listSize.ts';
import { FilmChecklist } from './FilmChecklist.tsx';

const ID = 'W-LISTS-03';
type View = 'list' | 'grid';
/** My own list belongs to Profile in the main navigation (WPR-055); another's to nothing. */
const MINE: ShellOptions = { section: 'profile' };
const THEIRS: ShellOptions = {};

/**
 * W-LISTS-03 · one list: its numbered films (or a grid), the owner's Edit list (and Add films
 * while the list is empty), and for a signed-in visitor "Add to my watchlist" on each film and the ⋯ menu with Share list
 * and Report list. A list the API hides is not found.
 */
export default function ListPage() {
  const { listId = '' } = useParams();
  const me = useMe();
  const toast = useToast();
  const list = usePaged<Schemas['ListDto'], FilmCard>(
    (page) => endpoints.list(listId, page),
    (page) => page.films,
  );
  const first = list.state.status === 'ready' ? list.state.data.first : null;
  // The list names its owner (BG-PROF-10). Without a display name there (none set, or the
  // contract placeholder) the lobby is read for the name, tick and photo as before.
  const [lobby] = useResource<Lobby>(
    first && !first.owner.display_name ? endpoints.lobby(first.username) : null,
  );
  const [view, setView] = useState<View>('list');
  const [adding, setAdding] = useState(false);
  const [addBusy, setAddBusy] = useState(false);
  const [ticked, setTicked] = useState<FilmCard[]>([]);
  const [toList, setToList] = useState<FilmCard | null>(null);
  const [gone, setGone] = useState(false);
  const phone = useLayout() === 'phone';
  const owner = me !== null && first !== null && sameUser(me.username, first.username);
  useShellOptions(owner ? MINE : THEIRS);
  // The list answers no total: a list of several pages reads its size from its card.
  const size = useListSize(
    first?.username ?? null,
    listId,
    list.state.status === 'ready' && list.state.data.hasMore,
  );

  if (list.state.status === 'hidden' || gone) return <NotFound />;
  if (list.state.status === 'failed')
    return (
      <ErrorState
        variant="page"
        title="Couldn’t load this list"
        text="Check your connection and try again."
        onRetry={list.reload}
      />
    );
  if (list.state.status === 'loading' || !first)
    return (
      <div aria-busy="true" className="flex flex-col gap-4">
        <Skeleton shape="line" />
        {Array.from({ length: 4 }, (_, index) => (
          <Skeleton key={index} shape="row" />
        ))}
      </div>
    );

  const films = list.state.data.items;
  const fromLobby = lobby.status === 'ready' ? lobby.data : null;
  const ownerName =
    first.owner.display_name?.trim() || (fromLobby ? shownName(fromLobby) : first.username);
  const ownerVerified = first.owner.verified || (fromLobby?.verified ?? false);
  const photoVersion = first.owner.photo_version ?? fromLobby?.photo_version ?? null;
  const updated = updatedDay(first.updated_at);
  const onList = new Set(films.map((film) => film.id));

  async function share() {
    try {
      await navigator.clipboard.writeText(
        `${window.location.origin}/lists/${encodeURIComponent(listId)}`,
      );
      toast.show({ message: 'Link copied', tone: 'success' });
    } catch {
      toast.show({ message: 'Couldn’t copy the link.', tone: 'error' });
    }
  }

  async function addFilms(picked: FilmCard[]) {
    setAddBusy(true);
    let added = 0;
    for (const film of picked) {
      try {
        await api(endpoints.listFilms(listId), { method: 'POST', body: { film_id: film.id } });
        added += 1;
      } catch {
        // Counted below: the toast says how many made it.
      }
    }
    setAddBusy(false);
    setAdding(false);
    list.reload();
    toast.show(
      added === picked.length
        ? {
            message: `Added ${added} ${added === 1 ? 'film' : 'films'} to ${first?.title}`,
            tone: 'success',
          }
        : {
            message: `Added ${added} of ${picked.length} films. Try the rest again.`,
            tone: 'error',
          },
    );
  }

  return (
    <article data-testid={ID} className="flex flex-col gap-6">
      <BackLink to={paths.cinema(first.username)}>{cinemaOf(ownerName)}</BackLink>
      <header className="flex flex-col gap-2">
        <span className="type-mono-s text-accent-text uppercase">List</span>
        <h1 className="type-display-xl text-text-primary uppercase [overflow-wrap:anywhere]">
          {first.title}
        </h1>
        {first.description && (
          <p className="max-w-3xl type-body-l whitespace-pre-line text-text-secondary [overflow-wrap:anywhere]">
            {first.description}
          </p>
        )}
        <p
          data-testid={`${ID}.owner`}
          className="flex flex-wrap items-center gap-x-2 gap-y-1 type-body-m text-text-secondary"
        >
          <Avatar
            name={ownerName}
            size="xs"
            src={photoVersion ? endpoints.photo(first.username, photoVersion) : null}
          />
          <span>
            by{' '}
            <UserLink
              username={first.username}
              // A 44 px target without moving the line (RR-045).
              className="-mx-1 -my-3 inline-block px-1 py-3 text-text-primary hover:underline"
            >
              {ownerName}
            </UserLink>
          </span>
          {ownerVerified && <BlueTick size={14} />}
          {updated && <span>· updated {updated}</span>}
        </p>
      </header>
      <div className="flex flex-wrap items-center gap-3">
        <Caption>
          {size !== null && size >= films.length
            ? countOf(size, false, 'film')
            : countOf(films.length, list.state.data.hasMore, 'film')}
        </Caption>
        <div className="ml-auto flex flex-wrap items-center gap-2">
          {films.length > 0 && (
            <Segmented<View>
              label="View"
              hideLabel
              iconOnly
              size="s"
              value={view}
              onChange={setView}
              options={[
                { value: 'list', label: 'List', icon: 'format_list_numbered' },
                { value: 'grid', label: 'Grid', icon: 'grid_view' },
              ]}
            />
          )}
          {owner && (
            <ButtonLink
              to={paths.editList(listId)}
              variant="secondary"
              size="s"
              icon="edit"
              testId={`${ID}.edit`}
            >
              Edit list
            </ButtonLink>
          )}
          {!owner && me && (
            <SafetyMenu
              id={`${ID}.more`}
              report={{
                target: { kind: 'list', id: listId },
                username: first.username,
                // Says what is reported, as for a review (WID-017, WID-035).
                context: `List by @${first.username}: ${first.title}`,
              }}
              reportLabel="Report list"
              blockable={{ id: first.owner.id, username: first.username }}
              items={[
                {
                  name: 'share',
                  label: 'Share list',
                  icon: 'ios_share',
                  onSelect: () => void share(),
                },
              ]}
              onBlocked={(username) => {
                toast.show({ message: blockedToast(username), tone: 'success' });
                setGone(true);
              }}
            />
          )}
        </div>
      </div>

      {films.length === 0 ? (
        <EmptyState
          icon="playlist_add"
          title="This list is empty"
          text={
            owner
              ? 'Add films from search, a film page or any poster.'
              : 'No films on this list yet.'
          }
          action={
            owner ? (
              <Button
                variant="primary"
                icon="add"
                testId={`${ID}.add-films`}
                onClick={() => setAdding(true)}
              >
                Add films
              </Button>
            ) : undefined
          }
        />
      ) : view === 'grid' ? (
        <ol className="grid grid-cols-3 gap-x-4 gap-y-6 tablet:grid-cols-4 laptop-compact:grid-cols-5 laptop:grid-cols-6">
          {films.map((film, index) => (
            <li key={film.id} className="flex flex-col gap-1">
              <span className="type-mono-s text-text-tertiary">NO. {index + 1}</span>
              <PosterCard film={toPoster(film)} size="grid" showTitle />
            </li>
          ))}
        </ol>
      ) : (
        <ol className="flex flex-col">
          {films.map((film, index) => (
            <li
              key={film.id}
              className="flex items-center gap-3 border-b border-outline-subtle py-3 tablet:gap-4"
            >
              <span className="w-8 shrink-0 text-center type-display-s text-text-secondary tablet:w-10">
                {index + 1}
              </span>
              <Thumb film={film} className="w-12" />
              <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <FilmTitle film={film} />
                <Directors film={film} />
              </div>
              {me && !owner && !phone && <WatchlistToggle film={film} />}
              {me &&
                (phone && !owner ? (
                  <PhoneRowActions film={film} onAddToList={() => setToList(film)} />
                ) : (
                  <RowMenu
                    title={film.title}
                    entries={[
                      {
                        kind: 'button',
                        label: 'Add to a list',
                        icon: 'playlist_add',
                        onSelect: () => setToList(film),
                      },
                    ]}
                  />
                ))}
            </li>
          ))}
        </ol>
      )}
      {list.state.data.hasMore && (
        <LoadMore loading={list.loadingMore} failed={list.moreFailed} onClick={list.loadMore} />
      )}

      {adding && (
        <Dialog title="Add films" testId={`${ID}.add-dialog`} onClose={() => setAdding(false)}>
          <FilmChecklist
            id={`${ID}.add-dialog`}
            onList={onList}
            ticked={ticked}
            onTicked={setTicked}
            busy={addBusy}
            onAdd={(picked) => void addFilms(picked)}
          />
        </Dialog>
      )}
      {toList && me && (
        <AddToListDialog film={toList} username={me.username} onClose={() => setToList(null)} />
      )}
    </article>
  );
}

/**
 * "3 Nov 2026": the day a list last changed (BG-PROF-10), or `null` when the time is not known
 * (the contract placeholder answers the Unix epoch).
 */
function updatedDay(time: string): string | null {
  const at = Date.parse(time);
  if (Number.isNaN(at) || at <= 0) return null;
  return new Date(at).toLocaleDateString('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  });
}

/**
 * A visitor's row actions on a phone (RR-004): Add to my watchlist (or Remove from my
 * watchlist) and Add to a list in one ⋯ menu, so the title keeps the row's width.
 */
function PhoneRowActions({ film, onAddToList }: { film: FilmCard; onAddToList?: () => void }) {
  const watchlist = useWatchlist(film);
  const entries: MenuEntry[] = [];
  if (watchlist.on !== null) {
    entries.push({
      kind: 'button',
      label: watchlist.on ? 'Remove from my watchlist' : 'Add to my watchlist',
      icon: watchlist.on ? 'bookmark_remove' : 'bookmark_add',
      onSelect: () => void watchlist.toggle(),
    });
  }
  entries.push({
    kind: 'button',
    label: 'Add to a list',
    icon: 'playlist_add',
    onSelect: () => onAddToList?.(),
  });
  return <RowMenu title={film.title} entries={entries} />;
}

/** "Add to my watchlist" / "In watchlist" for one film of someone else's list. */
function WatchlistToggle({ film }: { film: FilmCard }) {
  const { on, busy, toggle } = useWatchlist(film);
  return (
    <Button
      size="s"
      variant={on ? 'ghost' : 'secondary'}
      icon={on ? 'bookmark_added' : 'bookmark_add'}
      aria-label={`${on ? 'In watchlist' : 'Add to my watchlist'}: ${film.title}`}
      aria-pressed={on ?? false}
      loading={busy}
      disabled={on === null}
      onClick={() => void toggle()}
    >
      <span className="hidden tablet:inline">{on ? 'In watchlist' : 'Add to my watchlist'}</span>
    </Button>
  );
}

/** Whether a film is on my watchlist (null while loading), and the toggle with its toast. */
function useWatchlist(film: FilmCard) {
  const toast = useToast();
  const [on, setOn] = useState<boolean | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['FilmStateDto']>(endpoints.filmState(film.id), { signal: controller.signal })
      .then((state) => setOn(state.on_watchlist))
      .catch(() => {
        if (!controller.signal.aborted) setOn(false);
      });
    return () => controller.abort();
  }, [film.id]);

  async function toggle() {
    const next = !on;
    setBusy(true);
    try {
      await api(endpoints.watchlistFilm(film.id), { method: next ? 'PUT' : 'DELETE' });
      setOn(next);
      toast.show({
        message: next ? 'Added to your watchlist' : 'Removed from your watchlist',
        tone: 'success',
        action: next
          ? {
              label: 'Undo',
              onClick: () =>
                void api(endpoints.watchlistFilm(film.id), { method: 'DELETE' }).then(() =>
                  setOn(false),
                ),
            }
          : undefined,
      });
    } catch {
      toast.show({ message: 'Couldn’t change your watchlist. Try again.', tone: 'error' });
    } finally {
      setBusy(false);
    }
  }

  return { on, busy, toggle };
}
