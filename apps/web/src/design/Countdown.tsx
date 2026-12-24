import { countdownWords } from './labels.ts';
import { useEffect, useState } from 'react';
import { cx } from './cx.ts';
import { useReducedMotion } from './hooks.ts';

function parts(ms: number): [string, string][] {
  const left = Math.max(0, ms);
  const days = Math.floor(left / 86_400_000);
  const hours = Math.floor((left % 86_400_000) / 3_600_000);
  const minutes = Math.floor((left % 3_600_000) / 60_000);
  const seconds = Math.ceil((left % 60_000) / 1000);
  if (left < 60_000) return [['S', String(seconds).padStart(2, '0')]];
  if (days > 0)
    return [
      ['D', String(days)],
      ['H', String(hours).padStart(2, '0')],
      ['M', String(minutes).padStart(2, '0')],
    ];
  return [
    ['H', String(hours).padStart(2, '0')],
    ['M', String(minutes).padStart(2, '0')],
  ];
}

/**
 * C-COUNTDOWN: the film-leader countdown to a time. Days, hours and minutes; seconds only in the
 * last minute. `role="timer"` with the full words as its name ("Starts in 2 days 4 hours").
 * Under reduced motion it shows the number only and updates once a minute.
 */
export function Countdown({
  to,
  variant = 'inline',
  prefix = 'Starts in',
  testId,
}: {
  to: string | Date;
  variant?: 'large' | 'inline';
  prefix?: string;
  testId?: string;
}) {
  const target = new Date(to).getTime();
  const reduced = useReducedMotion();
  const [now, setNow] = useState(() => Date.now());
  const left = target - now;
  const lastMinute = left < 61_000;

  useEffect(() => {
    if (target <= Date.now()) return;
    const every = reduced ? 60_000 : lastMinute ? 1000 : 15_000;
    const timer = setInterval(() => setNow(Date.now()), every);
    return () => clearInterval(timer);
  }, [target, reduced, lastMinute]);

  const words = `${prefix} ${countdownWords(left)}`;
  if (variant === 'inline') {
    return (
      <span
        role="timer"
        aria-label={words}
        data-testid={testId}
        className="type-mono-s text-text-secondary"
      >
        {countdownWords(left)}
      </span>
    );
  }
  return (
    <div role="timer" aria-label={words} data-testid={testId} className="flex items-end gap-3">
      {parts(left).map(([unit, number]) => (
        <span key={unit} aria-hidden="true" className="flex flex-col items-center">
          <span
            className={cx(
              'grid min-w-20 place-items-center rounded-ticket border-2 border-outline-strong bg-surface-1 px-3 type-display-xl text-text-primary',
            )}
          >
            {number}
          </span>
          <span className="mt-1 type-mono-s text-text-tertiary">{unit}</span>
        </span>
      ))}
    </div>
  );
}
