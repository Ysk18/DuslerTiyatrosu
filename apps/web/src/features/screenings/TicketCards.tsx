import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { dayHasEnded, isSameLocalDay, when } from './format.ts';
import { Poster } from './parts.tsx';
import { useNow } from './ui.ts';

/**
 * The viewer's ticket cards for the home page (FR-14.4, `C-TICKET-CARD` on `W-HOME-01`): events
 * they marked "I have a ticket" for, soonest first. The server returns a card until 36 hours
 * after the start; a card is hidden here after the end of the event's day in the viewer's own
 * time zone. Shows nothing without a session or without tickets.
 */
export default function TicketCards() {
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const [events, setEvents] = useState<Schemas['FilmEvent'][]>([]);
  const nowMs = useNow();

  useEffect(() => {
    if (!signedIn) return;
    const controller = new AbortController();
    api<Schemas['FilmEvent'][]>('/api/film-events/tickets', { signal: controller.signal })
      // An answer that is not a list counts as no tickets.
      .then((answer) => setEvents(Array.isArray(answer) ? answer : []))
      .catch(() => {
        // The home page stays useful without its ticket cards.
      });
    return () => controller.abort();
  }, [signedIn]);

  if (!signedIn) return null;
  const now = new Date(nowMs);
  const shown = events
    .filter((event) => !dayHasEnded(event.starts_at, now))
    .sort((a, b) => a.starts_at.localeCompare(b.starts_at));
  if (shown.length === 0) return null;

  return (
    <section className="flex w-full max-w-3xl flex-col gap-2 px-4">
      <h2 className="text-sm font-semibold tracking-widest text-neutral-400 uppercase">Tickets</h2>
      <ul aria-label="Your tickets" className="flex flex-col gap-2">
        {shown.map((event) => (
          <li
            key={event.id}
            data-testid="C-TICKET-CARD"
            className="flex items-center gap-3 rounded border border-neutral-800 p-2"
          >
            <Poster film={event.film} size="w92" className="w-12" />
            <div className="flex flex-1 flex-col">
              <Link to={`/film-events/${event.id}`} className="font-semibold hover:underline">
                {event.film.title}
              </Link>
              <span className="text-sm text-neutral-300">
                {isSameLocalDay(event.starts_at, now) && (
                  <span className="mr-1 rounded bg-rose-900/60 px-1.5 text-xs text-rose-200">
                    Today
                  </span>
                )}
                {when(event.starts_at)}
              </span>
              <span className="text-sm text-neutral-400">
                {`${event.venue_name}, ${event.venue_address}`}
              </span>
            </div>
            {event.ticket_url && (
              <a
                href={event.ticket_url}
                target="_blank"
                rel="noopener noreferrer"
                aria-label="Ticket (opens in a new tab)"
                className="text-sm text-rose-300 hover:underline"
              >
                Ticket ↗
              </a>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
