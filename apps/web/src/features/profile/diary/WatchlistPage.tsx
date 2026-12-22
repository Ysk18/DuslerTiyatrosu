import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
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
  useToast,
} from '../../../design/index.ts';
import {
  cinemaOf,
  comingSoon,
  endpoints,
  type FilmCard,
  sameUser,
  toPoster,
  todayInIstanbul,
  totalCount,
  useMe,
  usePaged,
  type WatchlistSort,
} from '../data.ts';
import { useCinemaName } from '../hooks.ts';
import { LoadMore, PageHead, PillSelect } from '../parts.tsx';
import AddToListDialog from '../lists/AddToListDialog.tsx';
import LogFilmDialog from './LogFilmDialog.tsx';

const GRID =
  'grid grid-cols-3 gap-x-4 gap-y-6 tablet:grid-cols-4 laptop-compact:grid-cols-5 laptop:grid-cols-6 wide:grid-cols-8';
/** The owner's posters carry three buttons: two columns on a phone leave room for them. */
const OWNER_GRID =
  'grid grid-cols-2 gap-x-4 gap-y-6 tablet:grid-cols-4 laptop-compact:grid-cols-5 laptop:grid-cols-6 wide:grid-cols-8';

/**
 * W-DIARY-04 · the watchlist as a grid, newest first or by release date, all films or only the
 * unreleased ones (BG-PROF-05); an unreleased film carries its date (BG-PROF-04). The owner logs
 * a film from it (it then leaves the watchlist) or removes it, with Undo.
 */
export default function WatchlistPage({ username }: { username: string }) {
  const me = useMe();
  const owner = me !== null && sameUser(me.username, username);
  const toast = useToast();
  const name = useCinemaName(username);
  const [sort, setSort] = useState<WatchlistSort>('added');
  const [unreleased, setUnreleased] = useState(false);
  const list = usePaged<Schemas['WatchlistPageDto'], FilmCard>(
    (page) => endpoints.watchlist(username, page, sort, unreleased),
    (page) => page.films,
  );
  // Films removed here since the total was read (Undo puts one back), per page-1 address.
  const firstPath = endpoints.watchlist(username, 1, sort, unreleased);
  const [removed, setRemoved] = useState({ path: firstPath, count: 0 });
  const removedHere = removed.path === firstPath ? removed.count : 0;
  const changeRemoved = (step: number) =>
    setRemoved((now) => ({
      path: firstPath,
      count: (now.path === firstPath ? now.count : 0) + step,
    }));
  const today = todayInIstanbul();
  const [logging, setLogging] = useState<FilmCard | null>(null);
  const [toList, setToList] = useState<FilmCard | null>(null);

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
  const total = ready && !filteredOut ? ready.first.total - removedHere : null;

  async function remove(film: FilmCard, index: number) {
    try {
      await api(endpoints.watchlistFilm(film.id), { method: 'DELETE' });
      list.update((items) => items.filter((item) => item.id !== film.id));
      changeRemoved(1);
      toast.show({
        message: 'Removed from your watchlist',
        tone: 'info',
        action: {
          label: 'Undo',
          onClick: () =>
            void api(endpoints.watchlistFilm(film.id), { method: 'PUT' })
              .then(() => {
                changeRemoved(-1);
                list.update((items) => {
                  const next = [...items];
                  next.splice(Math.min(index, next.length), 0, film);
                  return next;
                });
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
    <div id="panel-watchlist" data-testid="W-DIARY-04" className="flex flex-col gap-6">
      <PageHead
        back={{ to: paths.cinema(username), label: cinemaOf(shownName) }}
        kicker="Shelf"
        title="Watchlist"
        caption={
          ready && films.length > 0
            ? unreleased
              ? totalCount(total, films.length, ready.hasMore, 'unreleased', 'unreleased')
              : totalCount(total, films.length, ready.hasMore, 'film')
            : null
        }
        actions={
          <>
            <button
              type="button"
              data-testid="W-DIARY-04.unreleased"
              aria-pressed={unreleased}
              onClick={() => setUnreleased(!unreleased)}
              className={cx(
                'inline-flex h-10 items-center gap-1.5 rounded-full border px-4 type-label-l',
                unreleased
                  ? 'border-accent-text bg-accent-container text-text-primary'
                  : 'border-outline-subtle text-text-primary hover:bg-surface-2',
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
            <Button variant="secondary" onClick={() => setUnreleased(false)}>
              Show all films
            </Button>
          }
        />
      )}
      {ready && films.length === 0 && !unreleased && (
        <EmptyState
          icon="bookmark"
          title={owner ? 'Add films you want to watch' : 'Nothing on this watchlist yet'}
          text={
            owner
              ? 'Save films from search, a film page or any poster. Unreleased ones show their release date here.'
              : `${shownName} hasn’t saved a film to watch yet.`
          }
          action={
            owner ? (
              <ButtonLink to={paths.search()} variant="primary">
                Browse films
              </ButtonLink>
            ) : undefined
          }
        />
      )}
      {ready && films.length > 0 && (
        <>
          <ul className={owner ? OWNER_GRID : GRID}>
            {films.map((film, index) => (
              <li key={film.id} className="flex flex-col gap-1">
                <SoonPoster film={film} today={today} />
                {owner && (
                  <span className="flex gap-1">
                    <Button
                      size="s"
                      variant="ghost"
                      icon="add_circle"
                      label={`Log: ${film.title}`}
                      onClick={() => setLogging(film)}
                    />
                    <Button
                      size="s"
                      variant="ghost"
                      icon="playlist_add"
                      label={`Add to a list: ${film.title}`}
                      onClick={() => setToList(film)}
                    />
                    <Button
                      size="s"
                      variant="ghost"
                      icon="bookmark_remove"
                      label={`Remove from watchlist: ${film.title}`}
                      onClick={() => void remove(film, index)}
                    />
                  </span>
                )}
              </li>
            ))}
          </ul>
          {ready.hasMore && <LoadMore loading={list.loadingMore} onClick={list.loadMore} />}
        </>
      )}
      {toList && me && (
        <AddToListDialog film={toList} username={me.username} onClose={() => setToList(null)} />
      )}
      {logging && me && (
        <LogFilmDialog
          username={me.username}
          initialFilm={logging}
          onClose={() => setLogging(null)}
          onLogged={(entry) =>
            list.update((items) => items.filter((item) => item.id !== entry.film.id))
          }
        />
      )}
    </div>
  );
}

/**
 * A watchlist poster; an unreleased film carries its date on the poster ("12 DEC") and in full
 * under its title instead of the year, "Worldwide date" when it is not the Turkish one
 * (BG-PROF-04, UI-161, W-DIARY-04).
 */
function SoonPoster({ film, today }: { film: FilmCard; today: string }) {
  const soon = comingSoon(film, today);
  if (!soon) return <PosterCard film={toPoster(film)} size="grid" showTitle />;
  return (
    <div className="relative flex flex-col gap-0.5">
      <PosterCard film={{ ...toPoster(film), year: null }} size="grid" showTitle />
      <span
        aria-hidden="true"
        className="pointer-events-none absolute top-1.5 left-1.5 rounded-xs bg-surface-0 px-1.5 py-0.5 type-mono-s text-text-primary uppercase shadow-1"
      >
        {soon.day}
      </span>
      <span
        data-testid={`W-DIARY-04.film-${film.id}.soon`}
        className="type-body-m text-text-tertiary"
      >
        <span className="sr-only">Coming soon, </span>
        {soon.full}
        {soon.worldwide ? ' · Worldwide date' : ''}
      </span>
    </div>
  );
}
