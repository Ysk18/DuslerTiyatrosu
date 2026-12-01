import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import { when } from './format.ts';
import { ErrorLine, PageFrame, Poster } from './parts.tsx';
import { buttonStyles, messageOf } from './ui.ts';

type Plans =
  | { kind: 'loading' }
  | { kind: 'ready'; nights: Schemas['MovieNight'][]; events: Schemas['FilmEvent'][] }
  | { kind: 'missing' }
  | { kind: 'failed'; message: string };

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
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const [plans, setPlans] = useState<Plans>({ kind: 'loading' });

  useEffect(() => {
    if (!signedIn) return;
    const room = encodeURIComponent(roomId);
    Promise.all([
      api<Schemas['MovieNight'][]>(`/api/rooms/${room}/movie-nights`),
      api<Schemas['FilmEvent'][]>(`/api/rooms/${room}/film-events`),
    ])
      .then(([nights, events]) => setPlans({ kind: 'ready', nights, events }))
      .catch((error: unknown) =>
        setPlans(
          error instanceof ApiError && error.status === 404
            ? { kind: 'missing' }
            : { kind: 'failed', message: messageOf(error) },
        ),
      );
  }, [roomId, signedIn]);

  if (session.status === 'anonymous') {
    return <p className="px-4 py-6 text-neutral-300">Log in to see this room's plans.</p>;
  }
  if (plans.kind === 'loading') return <p className="px-4 py-6">Loading…</p>;
  if (plans.kind === 'missing') {
    return <p className="px-4 py-6 text-neutral-300">This room is not available.</p>;
  }
  if (plans.kind === 'failed') return <ErrorLine message={plans.message} />;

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
        <Link
          to={`/rooms/${roomId}/film-events/new`}
          className={buttonStyles.secondary}
          data-testid="W-NIGHT-02.new-film-event"
        >
          New Film Event
        </Link>
      </div>

      <h2 className="text-lg font-semibold">Movie Nights</h2>
      {plans.nights.length === 0 && <p className="text-neutral-400">No Movie Nights yet.</p>}
      <ul aria-label="Movie Nights" className="flex flex-col gap-2">
        {plans.nights.map((night) => (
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

      <h2 className="text-lg font-semibold">Film Events</h2>
      {plans.events.length === 0 && <p className="text-neutral-400">No Film Events yet.</p>}
      <ul aria-label="Film Events" className="flex flex-col gap-2">
        {plans.events.map((event) => (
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
    </PageFrame>
  );
}
