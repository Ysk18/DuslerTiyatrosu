import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export type StatusKind =
  | 'user'
  | 'moderator'
  | 'admin'
  | 'verified'
  | 'active'
  | 'suspended'
  | 'pending'
  | 'block'
  | 'flag';

const KINDS: Record<StatusKind, { icon: string; text: string; className: string }> = {
  user: { icon: 'person', text: 'User', className: 'bg-surface-2 text-text-secondary' },
  moderator: {
    icon: 'shield',
    text: 'Moderator',
    className: 'bg-verified-container text-verified-text',
  },
  admin: {
    icon: 'admin_panel_settings',
    text: 'Admin',
    className: 'bg-accent-container text-accent-text',
  },
  verified: {
    icon: 'verified',
    text: 'Verified',
    className: 'bg-verified-container text-verified-text',
  },
  active: {
    icon: 'check_circle',
    text: 'Active',
    className: 'bg-success-container text-success-text',
  },
  suspended: {
    icon: 'block',
    text: 'Suspended',
    className: 'bg-danger-container text-danger-text',
  },
  pending: {
    icon: 'schedule',
    text: 'Pending',
    className: 'bg-warning-container text-warning-text',
  },
  block: {
    icon: 'do_not_disturb_on',
    text: 'Block',
    className: 'bg-danger-container text-danger-text',
  },
  flag: { icon: 'flag', text: 'Flag', className: 'bg-warning-container text-warning-text' },
};

/** C-STATUS-BADGE (staff): a role, verified, active / suspended, pending, block / flag. Always icon + text. */
export function StatusBadge({ kind, text }: { kind: StatusKind; text?: string }) {
  const look = KINDS[kind];
  return (
    <span
      className={cx(
        'inline-flex h-6 shrink-0 items-center gap-1 rounded-full px-2 type-label-m whitespace-nowrap',
        look.className,
      )}
    >
      <Icon name={look.icon} size={14} filled />
      {text ?? look.text}
    </span>
  );
}
