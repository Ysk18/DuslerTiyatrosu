import { cx } from './cx.ts';

/**
 * A Material Symbols Rounded icon by name (`notifications`, `search`, `block`), self-hosted
 * (index.css `.icon`). `filled` uses the filled style (a selected tab, the bell with news).
 * Always decorative: the control around it carries the name ("Notifications, 3 unread").
 * `size` is the glyph size in px: 16, 20, 22, 24 (default), 40 or 48 in the design.
 */
export function Icon({
  name,
  filled = false,
  size = 24,
  className,
}: {
  name: string;
  filled?: boolean;
  size?: number;
  className?: string;
}) {
  return (
    <span
      aria-hidden="true"
      className={cx('icon', className)}
      data-icon={name}
      data-filled={filled ? 'true' : undefined}
      style={{ fontSize: size }}
    />
  );
}
