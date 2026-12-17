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
  testId,
}: EventTicketProps) {
  const label = [film, today ? 'today' : day, time, venue, state !== 'default' ? state : null]
    .filter(Boolean)
    .join(', ');
  return (
    <Link
      to={to}
      aria-label={label}
      data-testid={testId}
      className={cx(
        'relative flex w-70 shrink-0 overflow-hidden rounded-ticket bg-surface-2 text-text-primary shadow-1 hover:bg-surface-3',
        today && 'ring-2 ring-accent-text',
        state === 'cancelled' && 'opacity-60',
        stacked > 0 && 'shadow-[var(--spacing-1)_var(--spacing-1)_0_0_var(--color-surface-3)]',
      )}
    >
      <span className="flex min-w-0 flex-1 flex-col gap-1 p-4">
        <span className="type-mono-s text-accent-text">{today ? 'TODAY' : day}</span>
        <span className={cx('truncate type-title-m', state === 'cancelled' && 'line-through')}>
          {film}
        </span>
        <span className="flex items-center gap-1 truncate type-body-m text-text-secondary">
          <Icon name="location_on" size={16} />
          {venue}
        </span>
        {state === 'changed' && <span className="type-label-m text-warning-text">Changed</span>}
      </span>
      <span
        aria-hidden="true"
        className="relative w-px border-l-2 border-dashed border-surface-0"
      />
      <span className="flex w-20 flex-col items-center justify-center gap-1 p-3">
        <Icon name="confirmation_number" size={22} className="text-text-secondary" />
        <span className="type-title-m">{time}</span>
      </span>
      <span
        aria-hidden="true"
        className="absolute top-[-8px] right-[calc(var(--spacing)*20-8px)] size-4 rounded-full bg-surface-0"
      />
      <span
        aria-hidden="true"
        className="absolute right-[calc(var(--spacing)*20-8px)] bottom-[-8px] size-4 rounded-full bg-surface-0"
      />
    </Link>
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
