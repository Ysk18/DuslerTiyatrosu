import type { Ref } from 'react';
import { Link } from 'react-router';
import { cx } from './cx.ts';
import { bellLabel } from './labels.ts';
import { Icon } from './Icon.tsx';

/**
 * C-BELL: the notifications button with its unread badge (none at 0, "99+" over 99). `topBar`
 * on desktop (44 px, opens the dropdown), `appBar` on phones (48 px target). The connected bell
 * with its dropdown is `src/app/ShellBell.tsx`.
 */
export function Bell({
  count,
  variant = 'topBar',
  expanded,
  controls,
  onClick,
  buttonRef,
  to,
}: {
  count: number | null | undefined;
  variant?: 'topBar' | 'appBar';
  expanded?: boolean;
  controls?: string;
  onClick?: () => void;
  buttonRef?: Ref<HTMLButtonElement>;
  /** A link to the notifications page instead of a dropdown button (phones and tablets). */
  to?: string;
}) {
  const classes = cx(
    'relative grid shrink-0 place-items-center rounded-full text-text-primary transition-colors duration-fast hover:bg-surface-2',
    variant === 'topBar' ? 'size-11' : 'size-12',
    expanded && 'bg-surface-2',
  );
  const content = (
    <>
      <Icon name="notifications" size={24} filled={Boolean(count)} />
      {count ? (
        <span
          aria-hidden="true"
          data-testid="W-NOTIF-01.count"
          className={cx(
            'absolute grid h-4 min-w-4 place-items-center rounded-full bg-accent-fill px-1 font-mono text-[length:var(--text-mono-s)] leading-none font-semibold text-accent-on-fill',
            variant === 'topBar' ? 'top-1.5 right-1' : 'top-2 right-2',
          )}
        >
          {count > 99 ? '99+' : count}
        </span>
      ) : null}
    </>
  );
  if (to) {
    return (
      <Link
        to={to}
        data-testid="W-NOTIF-01.bell"
        aria-label={bellLabel(count)}
        title="Notifications"
        className={classes}
      >
        {content}
      </Link>
    );
  }
  return (
    <button
      ref={buttonRef}
      type="button"
      data-testid="W-NOTIF-01.bell"
      aria-label={bellLabel(count)}
      title="Notifications"
      aria-expanded={expanded}
      aria-controls={expanded ? controls : undefined}
      onClick={onClick}
      className={classes}
    >
      {content}
    </button>
  );
}
