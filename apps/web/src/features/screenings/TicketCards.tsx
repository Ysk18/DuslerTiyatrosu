import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import Icon from '../../design/Icon.tsx';
import { linkClass } from '../../design/styles.ts';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { dayHasEnded, isSameLocalDay, when } from './format.ts';
import { useNow } from './ui.ts';

/**
 * The viewer's ticket cards for the home page (FR-14.4, `C-TICKET-CARD` on `W-HOME-01`): events
 * they marked "I have a ticket" for, soonest first. The server returns a card until 36 hours
 * after the start; a card is hidden here after the end of the event's day in the viewer's own
 * time zone. Shows nothing without a session or without tickets.
 */
export default function TicketCards({ className = '' }: { className?: string }) {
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
    <section aria-labelledby="tickets-heading" className={`flex flex-col gap-3.5 ${className}`}>
      {/* The phone frame shows the tickets without a title; the rail has one. */}
      <h2 id="tickets-heading" className="text-[22px] leading-7 max-lg:sr-only">
        Your tickets
      </h2>
      <ul aria-label="Your tickets" className="flex flex-col gap-2.5">
        {shown.map((event) => (
          <Ticket key={event.id} event={event} today={isSameLocalDay(event.starts_at, now)} />
        ))}
      </ul>
    </section>
  );
}

const dateParts = new Intl.DateTimeFormat('en-GB', {
  weekday: 'short',
  day: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
});

/** One ticket: the event on the left, a perforation, and the stub with its day and time. */
function Ticket({ event, today }: { event: Schemas['FilmEvent']; today: boolean }) {
  const parts = Object.fromEntries(
    dateParts.formatToParts(new Date(event.starts_at)).map(({ type, value }) => [type, value]),
  );
  const notch = 'absolute -left-[9px] size-4 rounded-full bg-surface-0';
  return (
    <li
      data-testid="C-TICKET-CARD"
      className="relative flex overflow-hidden rounded-ticket bg-surface-2 hover:bg-surface-3"
    >
      <div className="flex min-w-0 flex-1 flex-col gap-1 px-3.5 py-3">
        <p
          className={`font-mono text-[10px] font-semibold tracking-[.1em] uppercase ${
            today ? 'text-accent-text' : 'text-warning-text'
          }`}
        >
          {today ? 'Today · Film event' : 'Film event'}
        </p>
        <Link
          to={`/film-events/${event.id}`}
          className="font-display text-[22px] leading-none font-extrabold [overflow-wrap:anywhere] uppercase after:absolute after:inset-0 after:rounded-ticket focus-visible:outline-none focus-visible:after:outline-2 focus-visible:after:-outline-offset-2 focus-visible:after:outline-accent-text"
        >
          {event.film.title}
        </Link>
        <p className="text-xs text-secondary">{`${event.venue_name}, ${event.venue_address}`}</p>
        <span className="sr-only">{when(event.starts_at)}</span>
        {event.ticket_url && (
          <a
            href={event.ticket_url}
            target="_blank"
            rel="noopener noreferrer"
            aria-label="Ticket (opens in a new tab)"
            className={`${linkClass} relative z-[1] flex min-h-6 items-center gap-1 self-start text-[13px]`}
          >
            Ticket
            <Icon name="open_in_new" className="size-3.5" />
          </a>
        )}
      </div>
      <div
        aria-hidden="true"
        className="relative my-2.5 w-0 border-l-2 border-dashed border-outline-subtle"
      >
        <span className={`${notch} -top-[18px]`} />
        <span className={`${notch} -bottom-[18px]`} />
      </div>
      <div
        aria-hidden="true"
        className="flex w-[68px] shrink-0 flex-col items-center justify-center gap-0.5 leading-none"
      >
        <span className="font-mono text-[10px] font-semibold text-secondary uppercase">
          {parts.weekday}
        </span>
        <span className="font-display text-[32px] leading-none font-black">{parts.day}</span>
        <span className="font-mono text-[11px] font-semibold text-warning-text">
          {`${parts.hour}:${parts.minute}`}
        </span>
      </div>
    </li>
  );
}
