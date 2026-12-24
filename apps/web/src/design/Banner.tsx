import type { ReactNode } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export type BannerKind = 'offline' | 'reconnecting' | 'online' | 'info' | 'warning';

/** The tones of the inline card: problems (`warning`, `danger`) are alerts, the rest status. */
export type BannerTone = 'neutral' | 'success' | 'warning' | 'danger';

const KINDS: Record<BannerKind, { icon: string; className: string }> = {
  offline: { icon: 'wifi_off', className: 'bg-warning-container text-warning-text' },
  reconnecting: { icon: 'sync', className: 'bg-warning-container text-warning-text' },
  online: { icon: 'wifi', className: 'bg-success-container text-success-text' },
  info: { icon: 'info', className: 'bg-surface-2 text-text-secondary' },
  warning: { icon: 'flag', className: 'bg-warning-container text-warning-text' },
};

const TONES: Record<BannerTone, { icon: string; box: string; mark: string }> = {
  neutral: { icon: 'info', box: 'border-outline-subtle bg-surface-2', mark: 'text-text-secondary' },
  success: {
    icon: 'check_circle',
    box: 'border-success-text/40 bg-success-container',
    mark: 'text-success-text',
  },
  warning: {
    icon: 'warning',
    box: 'border-warning-text/40 bg-warning-container',
    mark: 'text-warning-text',
  },
  danger: {
    icon: 'error',
    box: 'border-danger-text/40 bg-danger-container',
    mark: 'text-danger-text',
  },
};

/**
 * C-BANNER: a persistent message across the top of the content (offline, reconnecting, back
 * online, flag-only mode, changed while open). `role="status"`, so it is announced politely.
 *
 * `variant="inline"` is the card inside a page or form (the notices over the sign-in forms): an
 * icon, a bold `title`, the text and an optional `action`, in the colours of its `tone`; a
 * `warning` or `danger` card is an alert, the others a status.
 */
export function Banner({
  variant = 'bar',
  kind = 'info',
  tone = 'neutral',
  icon,
  title,
  children,
  action,
  testId,
}: {
  variant?: 'bar' | 'inline';
  /** The bar's kind. */
  kind?: BannerKind;
  /** The inline card's tone. */
  tone?: BannerTone;
  /** The inline card's icon (each tone has one). */
  icon?: string;
  /** The inline card's bold first line. */
  title?: ReactNode;
  children?: ReactNode;
  action?: ReactNode;
  testId?: string;
}) {
  if (variant === 'inline') {
    const look = TONES[tone];
    return (
      <div
        role={tone === 'warning' || tone === 'danger' ? 'alert' : 'status'}
        data-testid={testId}
        className={cx('flex gap-3 rounded-m border p-4', look.box)}
      >
        <Icon name={icon ?? look.icon} size={20} className={cx('mt-0.5 shrink-0', look.mark)} />
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          {title && <p className="type-label-l text-text-primary">{title}</p>}
          {children && (
            <div className="type-body-m text-text-secondary [overflow-wrap:anywhere]">
              {children}
            </div>
          )}
          {action && <div className="mt-1">{action}</div>}
        </div>
      </div>
    );
  }
  const look = KINDS[kind];
  // The connection bars of a chat are centred, their action right beside the text (W-CHAT-07).
  const centred = kind === 'reconnecting' || kind === 'online';
  return (
    <div
      role="status"
      data-testid={testId}
      className={cx(
        'flex min-h-11 items-center gap-3 px-4 py-2 type-label-l',
        centred && 'justify-center',
        look.className,
      )}
    >
      <Icon name={look.icon} size={20} />
      <div className={cx('min-w-0', !centred && 'flex-1')}>{children}</div>
      {action}
    </div>
  );
}
