import type { ReactNode } from 'react';
import type { PosterFilm } from './PosterCard.tsx';
import { ScreeningCard, type ScreeningTone } from './ScreeningCard.tsx';

export type NightState =
  'voting' | 'joinable' | 'result' | 'live' | 'ended' | 'cancelled' | 'changed';

const STATES: Record<NightState, [string, ScreeningTone]> = {
  voting: ['Voting open', 'accent'],
  joinable: ['Open to join', 'accent'],
  result: ['Film chosen', 'success'],
  live: ['Live now', 'success'],
  ended: ['Ended', 'muted'],
  cancelled: ['Cancelled', 'danger'],
  changed: ['Changed', 'warning'],
};

/**
 * C-NIGHT-CARD: a Movie Night in the room timeline. States voting, joinable, result, live, ended
 * (compact), cancelled, changed; `actions` hold Join / Vote (Join disabled with its reason after
 * the deadline). The countdown is a `role="timer"` with its full words.
 */
export function NightCard({
  title,
  to,
  state,
  when,
  film,
  countdownTo,
  details,
  actions,
  testId,
}: {
  title: string;
  to: string;
  state: NightState;
  when: { label: string; iso: string };
  film?: PosterFilm | null;
  countdownTo?: string | null;
  details?: ReactNode;
  actions?: ReactNode;
  testId?: string;
}) {
  const [status, tone] = STATES[state];
  return (
    <ScreeningCard
      kind="MOVIE NIGHT"
      title={title}
      to={to}
      film={film}
      when={when}
      status={status}
      tone={tone}
      countdownTo={['voting', 'joinable', 'result'].includes(state) ? countdownTo : null}
      countdownPrefix={state === 'voting' ? 'Voting closes in' : 'Starts in'}
      details={details}
      actions={actions}
      compact={state === 'ended'}
      struck={state === 'cancelled'}
      testId={testId}
    />
  );
}
