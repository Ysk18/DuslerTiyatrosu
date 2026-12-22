import type { ReactNode } from 'react';
import type { PosterFilm } from './PosterCard.tsx';
import { ScreeningCard, type ScreeningTone } from './ScreeningCard.tsx';

export type EventState = 'upcoming' | 'going' | 'ticket' | 'changed' | 'cancelled' | 'past';

const STATES: Record<EventState, [string, ScreeningTone]> = {
  upcoming: ['Upcoming', 'accent'],
  going: ['Going', 'success'],
  ticket: ['Ticket saved', 'success'],
  changed: ['Changed', 'warning'],
  cancelled: ['Cancelled', 'danger'],
  past: ['Past', 'muted'],
};

/**
 * C-EVENT-CARD: a Film Event in the room timeline. States upcoming, going, ticket, changed,
 * cancelled, past; `actions` hold Going (disabled with its reason once it started). Same
 * accessibility as C-NIGHT-CARD.
 */
export function EventCard({
  title,
  to,
  state,
  when,
  venue,
  film,
  countdownTo,
  actions,
  testId,
}: {
  title: string;
  to: string;
  state: EventState;
  when: { label: string; iso: string };
  venue?: string;
  film?: PosterFilm | null;
  countdownTo?: string | null;
  actions?: ReactNode;
  testId?: string;
}) {
  const [status, tone] = STATES[state];
  return (
    <ScreeningCard
      kind="FILM EVENT"
      title={title}
      to={to}
      film={film}
      when={when}
      status={status}
      tone={tone}
      countdownTo={state === 'past' || state === 'cancelled' ? null : countdownTo}
      details={venue ? <p className="type-body-m text-text-secondary">{venue}</p> : undefined}
      actions={actions}
      compact={state === 'past'}
      struck={state === 'cancelled'}
      testId={testId}
    />
  );
}
