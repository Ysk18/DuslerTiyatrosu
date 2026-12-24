import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { Countdown } from './Countdown.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { PosterCard, type PosterFilm } from './PosterCard.tsx';

export type ScreeningTone = 'accent' | 'success' | 'warning' | 'danger' | 'muted';

const TONES: Record<ScreeningTone, string> = {
  accent: 'bg-accent-container text-accent-text',
  success: 'bg-success-container text-success-text',
  warning: 'bg-warning-container text-warning-text',
  danger: 'bg-danger-container text-danger-text',
  muted: 'bg-surface-3 text-text-secondary',
};

/** The common card of C-NIGHT-CARD and C-EVENT-CARD in a room's timeline. */
export function ScreeningCard({
  kind,
  title,
  to,
  film,
  when,
  status,
  tone,
  countdownTo,
  countdownPrefix,
  details,
  actions,
  compact = false,
  struck = false,
  testId,
}: {
  kind: 'MOVIE NIGHT' | 'FILM EVENT';
  title: string;
  to: string;
  film?: PosterFilm | null;
  when: { label: string; iso: string };
  status: string;
  tone: ScreeningTone;
  countdownTo?: string | null;
  countdownPrefix?: string;
  details?: ReactNode;
  actions?: ReactNode;
  compact?: boolean;
  struck?: boolean;
  testId?: string;
}) {
  return (
    <article
      data-testid={testId}
      className={cx(
        'flex w-full max-w-120 gap-4 rounded-ticket border border-outline-subtle bg-surface-1 p-4',
        compact && 'items-center py-3',
      )}
    >
      {film && !compact && <PosterCard film={film} size="s" />}
      <div className="flex min-w-0 flex-1 flex-col gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <span className="type-mono-s text-text-tertiary">{kind}</span>
          <span
            className={cx(
              'inline-flex h-6 items-center rounded-full px-2 type-label-m',
              TONES[tone],
            )}
          >
            {status}
          </span>
        </div>
        <Link
          to={to}
          className={cx(
            'type-title-l text-text-primary hover:underline [overflow-wrap:anywhere]',
            struck && 'line-through',
          )}
        >
          {title}
        </Link>
        <p className="flex items-center gap-1.5 type-body-m text-text-secondary">
          <Icon name="event" size={16} />
          <time dateTime={when.iso}>{when.label}</time>
          {countdownTo && (
            <>
              <span aria-hidden="true">·</span>
              <Countdown to={countdownTo} prefix={countdownPrefix} />
            </>
          )}
        </p>
        {details}
        {actions && <div className="mt-1 flex flex-wrap items-start gap-2">{actions}</div>}
      </div>
    </article>
  );
}
