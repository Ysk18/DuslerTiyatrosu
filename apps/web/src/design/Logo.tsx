import { Link } from 'react-router';
import { cx } from './cx.ts';

/** The Solaris mark: a red sun with a small light sun and a horizon line. Decorative. */
export function LogoMark({ size = 32 }: { size?: number }) {
  return (
    <svg aria-hidden="true" width={size} height={size} viewBox="0 0 32 32" className="shrink-0">
      <circle cx="16" cy="16" r="16" className="fill-accent-fill" />
      <circle cx="12.5" cy="12.5" r="6.5" className="fill-accent-on-fill" />
      <rect x="4" y="23" width="24" height="2" className="fill-surface-0" />
    </svg>
  );
}

/**
 * The logo, a link to `/` (Home for members, the landing page for guests): the mark and the
 * SOLARIS wordmark, or only one of them (`mark`, `wordmark`).
 */
export function Logo({
  variant = 'full',
  size = 'm',
  testId = 'W-SYSTEM-05.logo',
  className,
}: {
  variant?: 'full' | 'mark' | 'wordmark';
  size?: 's' | 'm' | 'l';
  testId?: string;
  className?: string;
}) {
  return (
    <Link
      to="/"
      aria-label="Solaris home"
      data-testid={testId}
      className={cx('inline-flex min-h-11 items-center gap-2.5 rounded-s', className)}
    >
      {variant !== 'wordmark' && <LogoMark size={size === 's' ? 28 : 32} />}
      {variant !== 'mark' && (
        <span
          aria-hidden="true"
          className={cx(
            'font-display leading-none font-extrabold text-text-primary uppercase',
            size === 'l'
              ? 'text-[length:var(--text-display-m)] tracking-[0.08em]'
              : 'text-[length:var(--text-display-s)] tracking-[0.1em]',
          )}
        >
          Solaris
        </span>
      )}
    </Link>
  );
}
