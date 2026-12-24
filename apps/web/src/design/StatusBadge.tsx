import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export type StatusKind =
  | 'user'
  | 'moderator'
  | 'admin'
  | 'verified'
  | 'not-verified'
  | 'active'
  | 'suspended'
  | 'pending'
  | 'approved'
  | 'not-approved'
  | 'block'
  | 'flag';

const BOX = {
  plain: 'border border-outline-subtle px-2 text-text-secondary',
  bare: 'text-text-tertiary',
  success: 'text-success-text',
  accent: 'border border-accent-text/35 bg-accent-container px-2 text-accent-text',
  verified: 'border border-verified-text/30 bg-verified-container px-2 text-verified-text',
  warning: 'border border-warning-text/30 bg-warning-container px-2 text-warning-text',
  danger: 'border border-danger-text/35 bg-danger-container px-2 text-danger-text',
};

const KINDS: Record<StatusKind, { icon: string; text: string; box: string; filled?: boolean }> = {
  user: { icon: 'person', text: 'User', box: BOX.plain },
  moderator: { icon: 'gavel', text: 'Moderator', box: BOX.warning },
  admin: { icon: 'admin_panel_settings', text: 'Admin', box: BOX.accent },
  verified: { icon: 'verified', text: 'Verified', box: BOX.verified, filled: true },
  'not-verified': { icon: 'remove', text: 'Not verified', box: BOX.bare },
  active: { icon: 'check_circle', text: 'Active', box: BOX.success },
  suspended: { icon: 'block', text: 'Suspended', box: BOX.danger },
  pending: { icon: 'schedule', text: 'Pending', box: BOX.warning },
  approved: { icon: 'verified', text: 'Approved', box: BOX.verified, filled: true },
  'not-approved': { icon: 'close', text: 'Not approved', box: BOX.plain },
  block: { icon: 'block', text: 'Block', box: BOX.danger },
  flag: { icon: 'flag', text: 'Flag', box: BOX.warning },
};

/**
 * C-STATUS-BADGE (staff): a role, verified, active / suspended, pending, block / flag. Always
 * icon + text; an outlined rectangle, except the quiet "Active" and "Not verified".
 */
export function StatusBadge({ kind, text }: { kind: StatusKind; text?: string }) {
  const look = KINDS[kind];
  return (
    <span
      className={cx(
        'inline-flex h-6 shrink-0 items-center gap-1 rounded-xs type-label-m whitespace-nowrap',
        look.box,
      )}
    >
      <Icon name={look.icon} size={15} filled={look.filled} />
      {text ?? look.text}
    </span>
  );
}
