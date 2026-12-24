import type { ReactNode } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { Link } from 'react-router';

/**
 * C-TICKET-CARD: a Film Event ticket on Home, with a decorative perforation. Default, changed
 * (a mark), cancelled (removed from the rail, shown struck), the day of the event (highlighted);
 * `stacked` shows that more tickets share the day. Read as film, day, time and venue.
 */
export function TicketCard(props: EventTicketProps | StaticTicketProps) {
  return props.variant === 'static' ? <StaticTicket {...props} /> : <EventTicket {...props} />;
}

interface EventTicketProps {
  variant?: 'event';
  film: string;
  /** "Fri 14 Nov". */
  day: string;
  /** "20:30". */
  time: string;
  venue: string;
  /** The Film Event page. */
  to: string;
  state?: 'default' | 'changed' | 'cancelled';
  today?: boolean;
  /** How many more tickets are stacked under this one. */
  stacked?: number;
  /** The film's poster address, at the card's left edge. */
  poster?: string | null;
  /** The seller's page: "Open ticket page" on the day of the event. */
  ticketUrl?: string | null;
  testId?: string;
}

/**
 * The static ticket (`variant="static"`): the same perforated card, not a link, with an
 * `eyebrow`, a `title`, a `detail` line and the stub's `value` over its `label` (Check your
 * inbox: "ADMIT ONE · VERIFY E-MAIL", the address, how long the link works, "24 HOURS"). The
 * stub is decorative: say what it says in `detail` too.
 */
interface StaticTicketProps {
  variant: 'static';
  eyebrow: string;
  title: string;
  detail?: string;
  stub: { value: ReactNode; label: string };
  testId?: string;
}

function EventTicket({
  film,
  day,
  time,
  venue,
  to,
  state = 'default',
  today = false,
  stacked = 0,
  poster,
  ticketUrl,
  testId,
}: EventTicketProps) {
  const label = [film, today ? 'today' : day, time, venue, state !== 'default' ? state : null]
    .filter(Boolean)
    .join(', ');
  // "Thu 24 Dec": the stub draws the weekday over a large day number.
  const [weekday, number] = day.split(' ');
  const eyebrow = today ? 'Today' : isTomorrow(day) ? 'Tomorrow · Film Event' : 'Film Event';
  const cancelled = state === 'cancelled';
  return (
    <div
      className={cx(
        'relative flex w-full overflow-hidden rounded-ticket text-text-primary',
        today ? 'border border-accent-fill bg-accent-container' : 'bg-surface-2 hover:bg-surface-3',
        cancelled && 'opacity-60',
        stacked > 0 && 'shadow-[var(--spacing-1)_var(--spacing-1)_0_0_var(--color-surface-3)]',
      )}
    >
      {/* The whole card opens the event; the ticket page's link lies above it. */}
      <Link
        to={to}
        aria-label={label}
        data-testid={testId}
        className="absolute inset-0 rounded-ticket focus-visible:-outline-offset-2"
      />
      {poster && (
        <img src={poster} alt="" className="pointer-events-none w-14 shrink-0 object-cover" />
      )}
      <span className="pointer-events-none flex min-w-0 flex-1 flex-col gap-1 px-3.5 py-3">
        <span
          className={cx(
            'type-mono-s',
            today || isTomorrow(day) ? 'text-accent-text' : 'text-warning-text',
          )}
        >
          {eyebrow}
        </span>
        <span className={cx('line-clamp-2 type-display-s', cancelled && 'line-through')}>
          {film}
        </span>
        <span className="truncate type-label-m font-regular text-text-secondary">{venue}</span>
        {state === 'changed' && <span className="type-label-m text-warning-text">Changed</span>}
        {cancelled && <span className="type-label-m text-danger-text">Cancelled</span>}
        {today && ticketUrl && !cancelled && (
          <a
            href={ticketUrl}
            target="_blank"
            rel="noopener noreferrer"
            className="pointer-events-auto relative z-10 inline-flex items-center gap-1 self-start type-label-m text-accent-text hover:underline"
          >
            Open ticket page <Icon name="open_in_new" size={14} />
          </a>
        )}
      </span>
      <span
        aria-hidden="true"
        className="pointer-events-none relative flex w-17 shrink-0 flex-col items-center justify-center border-l-2 border-dashed border-outline-subtle"
      >
        <span className="absolute -top-2 -left-2.25 size-4 rounded-full bg-surface-0" />
        <span className="absolute -bottom-2 -left-2.25 size-4 rounded-full bg-surface-0" />
        <span className="type-mono-s text-text-secondary">{weekday}</span>
        <span className="type-display-l leading-none">{number}</span>
        <span className="type-mono-s text-warning-text">{time}</span>
      </span>
    </div>
  );
}

/** Whether "Thu 24 Dec" is tomorrow, in the viewer's time zone. */
function isTomorrow(day: string): boolean {
  const next = new Date();
  next.setDate(next.getDate() + 1);
  const [weekday, number, month] = day.split(' ');
  return (
    Number(number) === next.getDate() &&
    next.toLocaleDateString('en-GB', { weekday: 'short' }) === weekday &&
    next.toLocaleDateString('en-GB', { month: 'short' }).startsWith(month?.slice(0, 3) ?? '')
  );
}

function StaticTicket({ eyebrow, title, detail, stub, testId }: StaticTicketProps) {
  return (
    <div
      data-testid={testId}
      className="relative flex overflow-hidden rounded-ticket bg-surface-2 text-text-primary"
    >
      <div className="flex min-w-0 flex-1 flex-col gap-1 p-4">
        <p className="type-mono-s text-accent-text uppercase">{eyebrow}</p>
        <p className="type-title-m [overflow-wrap:anywhere]">{title}</p>
        {detail && <p className="type-body-m text-text-secondary">{detail}</p>}
      </div>
      <div
        aria-hidden="true"
        className="relative flex w-20 shrink-0 flex-col items-center justify-center border-l-2 border-dashed border-outline-subtle"
      >
        <span className="absolute -top-2 -left-2 size-4 rounded-full bg-surface-0" />
        <span className="absolute -bottom-2 -left-2 size-4 rounded-full bg-surface-0" />
        <span className="type-display-l">{stub.value}</span>
        <span className="type-mono-s text-text-secondary uppercase">{stub.label}</span>
      </div>
    </div>
  );
}
