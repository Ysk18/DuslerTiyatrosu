import type { ReactNode } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { Logo } from './Logo.tsx';

/**
 * The calm full-height message of the W-SYSTEM pages (not found, error, offline, the admin
 * gate, suspended): a soft accent glow, an icon or a drawing, a display title, one or
 * two lines and full-width buttons, centred in a 420 px column.
 */
export function SystemPage({
  testId,
  icon,
  iconClassName = 'text-text-secondary',
  art,
  eyebrow,
  title,
  children,
  actions,
  fullScreen = false,
  logo = false,
  glow = true,
  role,
}: {
  testId?: string;
  icon?: string;
  iconClassName?: string;
  /** A drawing instead of the icon (the empty screen of the not-found page). */
  art?: ReactNode;
  /** A small mono line over the title ("ACCOUNT SUSPENDED"). */
  eyebrow?: ReactNode;
  title: string;
  children?: ReactNode;
  actions?: ReactNode;
  /** The whole window, without the shell (suspended, error before the shell). */
  fullScreen?: boolean;
  /** The SOLARIS wordmark over the message (pages without the shell). */
  logo?: boolean;
  /** The accent glow behind the message; the 404 inside the shell has none (W-SYSTEM-01). */
  glow?: boolean;
  role?: 'alert';
}) {
  return (
    <section
      data-testid={testId}
      role={role}
      className={cx(
        'relative isolate flex flex-1 flex-col items-center justify-center overflow-hidden px-6 py-16 text-center',
        fullScreen ? 'min-h-dvh bg-surface-0' : 'min-h-[60dvh]',
      )}
    >
      {glow && (
        <div
          aria-hidden="true"
          className={cx(
            'pointer-events-none absolute inset-0 -z-10 opacity-60',
            // Under the bars of the shell it fades out before every edge, so no edge shows.
            fullScreen
              ? 'bg-[radial-gradient(60%_55%_at_50%_20%,var(--color-accent-container),transparent)]'
              : 'bg-[radial-gradient(closest-side_at_50%_40%,var(--color-accent-container),transparent)]',
          )}
        />
      )}
      <div className="flex w-full max-w-105 flex-col items-center gap-4">
        {logo && <Logo variant="wordmark" className="mb-2 opacity-80" />}
        {art ?? (icon && <Icon name={icon} size={48} className={iconClassName} />)}
        {eyebrow && <p className="type-mono-s text-danger-text">{eyebrow}</p>}
        <h1 className="type-display-l text-text-primary [overflow-wrap:anywhere]">{title}</h1>
        {children && <div className="type-body-l text-text-secondary">{children}</div>}
        {actions && <div className="mt-2 flex w-full flex-col gap-3">{actions}</div>}
      </div>
    </section>
  );
}
