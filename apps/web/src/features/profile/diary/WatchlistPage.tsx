import type { Schemas } from '@solaris/api-types';
import { useCallback, useState } from 'react';
import { api } from '../../../api/client.ts';
import { paths } from '../../../app/paths.ts';
import {
  Button,
  ButtonLink,
  cx,
  EmptyState,
  ErrorState,
  Icon,
  NotFound,
  PosterCard,
  PosterSkeleton,
  useLayout,
  useMediaQuery,
  useToast,
} from '../../../design/index.ts';
import {
  cinemaOf,
  comingSoon,
  countOf,
  endpoints,
  type FilmCard,
  sameUser,
  toPoster,
  todayInIstanbul,
  totalCount,
  useMe,
  usePaged,
  useResource,
  type WatchlistSort,
} from '../data.ts';
import { useAddressValue, useCinemaName, useFocusAfter } from '../hooks.ts';
import { LoadMore, PageHead, PillSelect, RowMenu } from '../parts.tsx';
import { useShelfShell } from '../shelfShell.tsx';
import AddToListDialog from '../lists/AddToListDialog.tsx';
import LogFilmDialog from './LogFilmDialog.tsx';

const GRID =
  'grid grid-cols-3 gap-x-3.5 gap-y-4.5 tablet:grid-cols-4 laptop-compact:grid-cols-5 laptop:grid-cols-6 wide:grid-cols-8';

/**
 * W-DIARY-04 · the watchlist as a grid, newest first or by release date, all films or only the
 * unreleased ones (BG-PROF-05); an unreleased film carries its date (BG-PROF-04). The owner logs
 * a film from it (it then leaves the watchlist) or removes it, with Undo: over the poster on
 * hover, under it on touch screens. The sort and the filter are in the address (WPR-021).
 */
export default function WatchlistPage({ username }: { username: string }) {
  const me = useMe();
  const owner = me !== null && sameUser(me.username, username);
  const toast = useToast();
  const name = useCinemaName(username);
  const [sort, setSort] = useAddressValue<WatchlistSort>('sort', ['added', 'release'], 'added');
  const [only, setOnly] = useAddressValue('only', ['unreleased', ''], '');
  const unreleased = only === 'unreleased';
  const list = usePaged<Schemas['WatchlistPageDto'], FilmCard>(
    (page) => endpoints.watchlist(username, page, sort, unreleased),
    (page) => page.films,
  );
  // "27 films · 4 unreleased": how many of all the films are still to come (W-DIARY-04).
  const [soonPage, reloadSoon] = useResource<Schemas['WatchlistPageDto']>(
    unreleased ? null : endpoints.watchlist(username, 1, 'added', true),
  );
  const today = todayInIstanbul();
  const [logging, setLogging] = useState<FilmCard | null>(null);
  const [toList, setToList] = useState<FilmCard | null>(null);
  const [loggingAny, setLoggingAny] = useState(false);
  const openLog = useCallback(() => setLoggingAny(true), [setLoggingAny]);
  const { titled } = useShelfShell({
    title: 'Watchlist',
    username,
    onLog: owner ? openLog : undefined,
  });
  const focusAfter = useFocusAfter();
  // Without hover (touch) the actions stand under the poster (W-DIARY-04.phone).
  const phone = useLayout() === 'phone';
  const touch = useMediaQuery('(hover: none)');

  if (name.status === 'hidden' || list.state.status === 'hidden') return <NotFound />;
  const shownName = name.status === 'ready' ? name.data : username;
  const ready = list.state.status === 'ready' ? list.state.data : null;
  // Under Unreleased only films still to come are shown, whatever the answer holds: an answer
  // that ignores the filter (the contract placeholder) then shows none of its released films.
  const films = ready
    ? unreleased
      ? ready.items.filter((film) => comingSoon(film, today) !== null)
      : ready.items
    : [];
  const filteredOut = ready !== null && films.length < ready.items.length;
  const total = ready && !filteredOut ? ready.first.total : null;
  const soonCount =
    soonPage.status === 'ready' && soonPage.data.films.some((film) => comingSoon(film, today))
      ? soonPage.data.total
      : 0;

  /** After a film left or came back: the films and both counts, as the server has them. */
  function changed() {
    list.refresh();
    reloadSoon();
  }

  /** Takes a card away; the focus that was on it goes to the next film. */
  function drop(id: number) {
    const at = films.findIndex((film) => film.id === id);
    const next = films[at + 1] ?? films[at - 1];
    focusAfter(() =>
      next
        ? document.querySelector<HTMLElement>(`[data-testid="W-DIARY-04.film-${next.id}"]`)
        : document.getElementById('watchlist-sort'),
    );
    list.update((items) => items.filter((item) => item.id !== id));
    changed();
  }

  async function remove(film: FilmCard, index: number) {
    try {
      await api(endpoints.watchlistFilm(film.id), { method: 'DELETE' });
      drop(film.id);
      toast.show({
        message: 'Removed from your watchlist',
        tone: 'info',
        action: {
          label: 'Undo',
          onClick: () =>
            void api(endpoints.watchlistFilm(film.id), { method: 'PUT' })
              .then(() => {
                list.update((items) => {
                  if (items.some((item) => item.id === film.id)) return items;
                  const next = [...items];
                  next.splice(Math.min(index, next.length), 0, film);
                  return next;
                });
                changed();
              })
              .catch(() =>
                toast.show({ message: 'Couldn’t put it back. Try again.', tone: 'error' }),
              ),
        },
      });
    } catch {
      toast.show({ message: 'Couldn’t remove the film. Try again.', tone: 'error' });
    }
  }

  return (
    <div id="panel-watchlist" data-testid="W-DIARY-04" className="flex flex-col gap-4">
      <PageHead
        back={
          owner || titled ? undefined : { to: paths.cinema(username), label: cinemaOf(shownName) }
        }
        hideTitle={titled}
        title="Watchlist"
        caption={
          ready
            ? unreleased
              ? totalCount(total, films.length, ready.hasMore, 'unreleased', 'unreleased')
              : [
                  totalCount(total, films.length, ready.hasMore, 'film'),
                  soonCount > 0 && countOf(soonCount, false, 'unreleased', 'unreleased'),
                ]
                  .filter(Boolean)
                  .join(' · ')
            : null
        }
        actions={
          <>
            <button
              type="button"
              data-testid="W-DIARY-04.unreleased"
              aria-pressed={unreleased}
              onClick={() => setOnly(unreleased ? '' : 'unreleased')}
              className={cx(
                'inline-flex h-10 items-center gap-1 rounded-full border px-3 type-label-l',
                unreleased
                  ? 'border-accent-text bg-accent-container text-text-primary'
                  : 'border-outline-strong text-text-primary hover:bg-surface-2',
              )}
            >
              {unreleased && <Icon name="check" size={18} />}
              Unreleased
            </button>
            <PillSelect
              id="watchlist-sort"
              label="Sort the watchlist"
              icon="sort"
              value={sort}
              onChange={(value) => setSort(value as WatchlistSort)}
              options={[
                { value: 'added', label: 'Date added' },
                { value: 'release', label: 'Release date' },
              ]}
            />
          </>
        }
      />
      {list.state.status === 'loading' && (
        <div className={GRID} aria-busy="true">
          {Array.from({ length: 12 }, (_, index) => (
            <PosterSkeleton key={index} size="grid" />
          ))}
        </div>
      )}
      {list.state.status === 'failed' && (
        <ErrorState
          title="Couldn’t load the watchlist"
          text="Check your connection and try again."
          onRetry={list.reload}
        />
      )}
      {ready && films.length === 0 && unreleased && (
        <EmptyState
          icon="event_upcoming"
          title="No unreleased films"
          text="Every film on this watchlist is out already."
          action={
            <Button variant="secondary" onClick={() => setOnly('')}>
              Show all films
            </Button>
          }
        />
      )}
      {ready && films.length === 0 && !unreleased && (
        <EmptyState
          icon="bookmark"
          title={owner ? 'Nothing saved yet' : 'Nothing on this watchlist yet'}
          text={
            owner
              ? 'Bookmark films you want to see. Unreleased ones remind you on release day.'
              : `${shownName} hasn’t saved a film to watch yet.`
          }
          action={
            owner ? (
              <span className="flex flex-wrap justify-center gap-2">
                <ButtonLink to={paths.search()} variant="secondary" icon="search">
                  Search
                </ButtonLink>
                <ButtonLink to={paths.soon()} variant="primary" icon="event_upcoming">
                  Coming soon
                </ButtonLink>
              </span>
            ) : undefined
          }
        />
      )}
      {ready && films.length > 0 && (
        <>
          <ul className={GRID}>
            {films.map((film, index) => (
              <li key={film.id} className="group relative flex min-w-0 flex-col gap-1">
                <SoonPoster film={film} today={today} />
                {owner &&
                  (phone || touch ? (
                    <span className="-mx-1.5 flex">
                      {!comingSoon(film, today) && (
                        <Button
                          size="s"
                          variant="ghost"
                          icon="add_circle"
                          label={`Log: ${film.title}`}
                          className="text-text-secondary"
                          onClick={() => setLogging(film)}
                        />
                      )}
                      <RowMenu
                        title={film.title}
                        icon="more_horiz"
                        entries={[
                          {
                            kind: 'button',
                            label: 'Add to a list',
                            icon: 'playlist_add',
                            onSelect: () => setToList(film),
                          },
                          {
                            kind: 'button',
                            label: 'Remove from watchlist',
                            icon: 'bookmark_remove',
                            onSelect: () => void remove(film, index),
                          },
                        ]}
                      />
                    </span>
                  ) : (
                    <PosterActions
                      film={film}
                      // Nobody can have watched a film that is not out (WPR-018).
                      onLog={comingSoon(film, today) ? undefined : () => setLogging(film)}
                      onRemove={() => void remove(film, index)}
                    />
                  ))}
              </li>
            ))}
          </ul>
          {ready.hasMore && (
            <LoadMore loading={list.loadingMore} failed={list.moreFailed} onClick={list.loadMore} />
          )}
        </>
      )}
      {toList && me && (
        <AddToListDialog film={toList} username={me.username} onClose={() => setToList(null)} />
      )}
      {(logging || loggingAny) && me && (
        <LogFilmDialog
          username={me.username}
          initialFilm={logging ?? undefined}
          onClose={() => {
            setLogging(null);
            setLoggingAny(false);
          }}
          onLogged={(entry) => {
            if (films.some((film) => film.id === entry.film.id)) drop(entry.film.id);
            else changed();
          }}
        />
      )}
    </div>
  );
}

/**
 * Log and Remove at the foot of the poster, on a scrim, while it is hovered or holds the focus
 * (W-DIARY-04.hover). At rest they are see-through, not gone, so the keyboard reaches them.
 */
function PosterActions({
  film,
  onLog,
  onRemove,
}: {
  film: FilmCard;
  onLog?: () => void;
  onRemove: () => void;
}) {
  const button =
    'pointer-events-auto grid size-11 place-items-center rounded-full text-transparent';
  return (
    <span className="pointer-events-none absolute inset-x-0 top-0 flex aspect-poster items-end justify-center gap-1.5 pb-2">
      <span
        aria-hidden="true"
        className="absolute inset-0 rounded-poster bg-(image:--gradient-scrim-poster) opacity-0 transition-opacity duration-fast group-focus-within:opacity-100 group-hover:opacity-100"
      />
      {onLog && (
        <button
          type="button"
          aria-label={`Log: ${film.title}`}
          title="Log"
          onClick={onLog}
          className={cx(
            button,
            'relative group-focus-within:bg-accent-fill group-focus-within:text-accent-on-fill group-hover:bg-accent-fill group-hover:text-accent-on-fill',
          )}
        >
          <Icon name="add_circle" size={22} />
        </button>
      )}
      <button
        type="button"
        aria-label={`Remove from watchlist: ${film.title}`}
        title="Remove from watchlist"
        onClick={onRemove}
        className={cx(
          button,
          'relative group-focus-within:bg-surface-3 group-focus-within:text-text-primary group-hover:bg-surface-3 group-hover:text-text-primary',
        )}
      >
        <Icon name="bookmark_remove" size={22} />
      </button>
    </span>
  );
}

/**
 * A watchlist poster; an unreleased film carries its date on the poster ("12 DEC") and in full
 * under its title instead of the year, "Worldwide date" when it is not the Turkish one
 * (BG-PROF-04, UI-161, W-DIARY-04).
 */
function SoonPoster({ film, today }: { film: FilmCard; today: string }) {
  const soon = comingSoon(film, today);
  const testId = `W-DIARY-04.film-${film.id}`;
  if (!soon) return <PosterCard film={toPoster(film)} size="grid" showTitle testId={testId} />;
  return (
    <div className="relative flex flex-col gap-0.5">
      <PosterCard film={{ ...toPoster(film), year: null }} size="grid" showTitle testId={testId} />
      <span
        aria-hidden="true"
        className="pointer-events-none absolute top-1.5 left-1.5 rounded-xs border border-dotted border-warning-text bg-surface-0 px-1.5 py-0.5 type-mono-s text-text-primary uppercase shadow-1"
      >
        {soon.day}
      </span>
      <span data-testid={`${testId}.soon`} className="type-body-m text-text-tertiary">
        <span className="sr-only">Coming soon, </span>
        {soon.full}
        {soon.worldwide ? ' · Worldwide date' : ''}
      </span>
    </div>
  );
}
