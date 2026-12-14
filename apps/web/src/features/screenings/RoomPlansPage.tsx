import type { Schemas } from '@solaris/api-types';
import { type Dispatch, type SetStateAction, useEffect, useRef, useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import { when } from './format.ts';
import { ErrorLine, PageFrame, Poster } from './parts.tsx';
import { buttonStyles, messageOf } from './ui.ts';

type Status =
  | { kind: 'loading' }
  | { kind: 'ready' }
  | { kind: 'missing' }
  | { kind: 'failed'; message: string };

/** The pages of one room list read so far (SEC-SCR-05: the API answers 20 a page). */
type List<T> = { items: T[]; page: number; hasMore: boolean; busy: boolean; error: string | null };

type Page<T> = { items: T[]; page: number; has_more: boolean };

function firstPage<T>(page: Page<T>): List<T> {
  return { items: page.items, page: page.page, hasMore: page.has_more, busy: false, error: null };
}

const EMPTY = { items: [], page: 0, hasMore: false, busy: false, error: null };

/**
 * Reads the next page of `path` and adds it to the list. An item already shown (a plan created
 * since the first page moved the pages) is not shown twice. A failure keeps the list and the
 * button, so the member can try again. `signal` belongs to the room shown: an answer that
 * arrives after the member moved to another room is dropped.
 */
function loadMore<T extends { id: string }>(
  path: string,
  list: List<T>,
  setList: Dispatch<SetStateAction<List<T>>>,
  signal: AbortSignal,
) {
  if (list.busy || !list.hasMore) return;
  setList((current) => ({ ...current, busy: true, error: null }));
  api<Page<T>>(`${path}?page=${list.page + 1}`, { signal })
    .then((next) => {
      if (signal.aborted) return;
      setList((current) => {
        const shown = new Set(current.items.map((item) => item.id));
        return {
          items: [...current.items, ...next.items.filter((item) => !shown.has(item.id))],
          page: next.page,
          hasMore: next.has_more,
          busy: false,
          error: null,
        };
      });
    })
    .catch((error: unknown) => {
      if (signal.aborted) return;
      setList((current) => ({ ...current, busy: false, error: messageOf(error) }));
    });
}

/** "Load more …" under a list while the API has more pages, and the error of the last try. */
function LoadMore({
  list,
  testId,
  label,
  onMore,
}: {
  list: List<unknown>;
  testId: string;
  label: string;
  onMore: () => void;
}) {
  return (
    <>
      {list.hasMore && (
        <button
          type="button"
          className={`${buttonStyles.secondary} self-start`}
          data-testid={testId}
          disabled={list.busy}
          onClick={onMore}
        >
          {list.busy ? 'Loading…' : label}
        </button>
      )}
      <ErrorLine message={list.error} />
    </>
  );
}

const NIGHT_STATES: Record<Schemas['NightState'], string> = {
  voting: 'Voting',
  awaiting_pick: 'Waiting for a pick',
  scheduled: 'Film chosen',
  live: 'Live',
  ended: 'Ended',
  cancelled: 'Cancelled',
};

/**
 * A room's Movie Nights and Film Events (FR-13.11, FR-14.2) with the "New…" choices
 * (`W-NIGHT-02`). The room's timeline shows the same plans as cards (FR-11.15).
 */
export default function RoomPlansPage() {
  const { roomId = '' } = useParams();
  // A new room starts from a fresh page, so nothing of the previous room is shown.
  return <RoomPlans key={roomId} roomId={roomId} />;
}

function RoomPlans({ roomId }: { roomId: string }) {
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const [status, setStatus] = useState<Status>({ kind: 'loading' });
  const [nights, setNights] = useState<List<Schemas['MovieNight']>>(EMPTY);
  const [events, setEvents] = useState<List<Schemas['FilmEvent']>>(EMPTY);
  // A private conversation has no Film Events: screenings refuses them there (#209 review).
  const [direct, setDirect] = useState(false);
  const base = `/api/rooms/${encodeURIComponent(roomId)}`;
  // The requests of the room shown; moving to another room aborts them.
  const room = useRef(new AbortController());

  useEffect(() => {
    if (!signedIn) return;
    const controller = new AbortController();
    room.current = controller;
    const { signal } = controller;
    Promise.all([
      api<Schemas['MovieNightPage']>(`${base}/movie-nights`, { signal }),
      api<Schemas['FilmEventPage']>(`${base}/film-events`, { signal }),
      // Only for the kind of room: without it the page offers both, as before.
      api<Schemas['RoomDetails']>(base, { signal }).catch(() => null),
    ])
      .then(([nightPage, eventPage, details]) => {
        if (signal.aborted) return;
        setNights(firstPage(nightPage));
        setEvents(firstPage(eventPage));
        setDirect(details?.kind === 'direct');
        setStatus({ kind: 'ready' });
      })
      .catch((error: unknown) => {
        if (signal.aborted) return;
        setStatus(
          error instanceof ApiError && error.status === 404
            ? { kind: 'missing' }
            : { kind: 'failed', message: messageOf(error) },
        );
      });
    return () => controller.abort();
  }, [base, signedIn]);

  if (session.status === 'anonymous') {
    return <p className="px-4 py-6 text-neutral-300">Log in to see this room's plans.</p>;
  }
  if (status.kind === 'loading') return <p className="px-4 py-6">Loading…</p>;
  if (status.kind === 'missing') {
    return <p className="px-4 py-6 text-neutral-300">This room is not available.</p>;
  }
  if (status.kind === 'failed') return <ErrorLine message={status.message} />;

  return (
    <PageFrame testId="W-NIGHT-02">
      <Link to={`/rooms/${roomId}`} className="text-sm text-rose-300 hover:underline">
        Back to the room
      </Link>
      <h1 className="text-2xl font-bold">Plans</h1>
      <div className="flex gap-2">
        <Link
          to={`/rooms/${roomId}/movie-nights/new`}
          className={buttonStyles.primary}
          data-testid="W-NIGHT-02.new-movie-night"
        >
          New Movie Night
        </Link>
        {!direct && (
          <Link
            to={`/rooms/${roomId}/film-events/new`}
            className={buttonStyles.secondary}
            data-testid="W-NIGHT-02.new-film-event"
          >
            New Film Event
          </Link>
        )}
      </div>

      <h2 className="text-lg font-semibold">Movie Nights</h2>
      {nights.items.length === 0 && <p className="text-neutral-400">No Movie Nights yet.</p>}
      <ul aria-label="Movie Nights" className="flex flex-col gap-2">
        {nights.items.map((night) => (
          <li key={night.id}>
            <Link
              to={`/movie-nights/${night.id}`}
              data-testid={`W-NIGHT-01.card-${night.id}`}
              className="flex items-center gap-3 rounded border border-neutral-800 p-2 hover:bg-neutral-900"
            >
              {night.winner && <Poster film={night.winner} size="w92" className="w-10" />}
              <span className="flex flex-1 flex-col">
                <span className="font-semibold">{night.title ?? 'Movie Night'}</span>
                {night.winner && <span className="text-sm">{night.winner.title}</span>}
                <span className="text-sm text-neutral-400">{when(night.starts_at)}</span>
              </span>
              <span className="rounded bg-neutral-800 px-2 py-0.5 text-xs">
                {NIGHT_STATES[night.state]}
              </span>
            </Link>
          </li>
        ))}
      </ul>
      <LoadMore
        list={nights}
        testId="W-NIGHT-02.more-nights"
        label="Load more Movie Nights"
        onMore={() => loadMore(`${base}/movie-nights`, nights, setNights, room.current.signal)}
      />

      {!direct && (
        <>
          <h2 className="text-lg font-semibold">Film Events</h2>
          {events.items.length === 0 && <p className="text-neutral-400">No Film Events yet.</p>}
          <ul aria-label="Film Events" className="flex flex-col gap-2">
            {events.items.map((event) => (
              <li key={event.id}>
                <Link
                  to={`/film-events/${event.id}`}
                  data-testid={`W-EVENT-03.card-${event.id}`}
                  className="flex items-center gap-3 rounded border border-neutral-800 p-2 hover:bg-neutral-900"
                >
                  <Poster film={event.film} size="w92" className="w-10" />
                  <span className="flex flex-1 flex-col">
                    <span className="font-semibold">{event.film.title}</span>
                    <span className="text-sm text-neutral-400">
                      {`${when(event.starts_at)} · ${event.venue_name}`}
                    </span>
                  </span>
                  <span className="rounded bg-neutral-800 px-2 py-0.5 text-xs">
                    {event.cancelled ? 'Cancelled' : `${event.going_count} going`}
                  </span>
                </Link>
              </li>
            ))}
          </ul>
          <LoadMore
            list={events}
            testId="W-NIGHT-02.more-events"
            label="Load more Film Events"
            onMore={() => loadMore(`${base}/film-events`, events, setEvents, room.current.signal)}
          />
        </>
      )}
    </PageFrame>
  );
}
