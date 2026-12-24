import { Link } from 'react-router';
import { cx } from './cx.ts';

export interface TabItem {
  value: string;
  label: string;
  /** Each tab has its own address, so a tab can be linked to and Back returns to it. */
  to: string;
  /** A count after the label (Requests waiting), read as `badgeLabel`. */
  badge?: number | null;
  badgeLabel?: string;
  testId?: string;
}

/**
 * C-TABS: underlined page tabs (W-TWINS-02 Twins · Requests · Matches). A navigation of links:
 * the current tab is `aria-current="page"`, in text.primary with the accent underline; the
 * others in text.secondary. Under 768 px the tabs share the width; from 768 px they sit at the
 * start, as wide as their labels.
 */
export function Tabs({
  label,
  items,
  value,
  className,
}: {
  /** The navigation's name ("Film twins"). */
  label: string;
  items: TabItem[];
  value: string;
  className?: string;
}) {
  return (
    <nav aria-label={label} className={cx('flex border-b border-surface-2', className)}>
      {items.map((item) => {
        const current = item.value === value;
        return (
          <Link
            key={item.value}
            to={item.to}
            data-testid={item.testId}
            aria-current={current ? 'page' : undefined}
            className={cx(
              'relative flex min-h-12 flex-1 items-center justify-center gap-2 px-4 type-label-l whitespace-nowrap tablet:flex-none',
              current ? 'text-text-primary' : 'text-text-secondary hover:text-text-primary',
            )}
          >
            {item.label}
            {item.badge ? (
              <span
                aria-label={item.badgeLabel ?? String(item.badge)}
                className="grid h-5 min-w-5 place-items-center rounded-full bg-accent-fill px-1.5 type-label-m text-accent-on-fill"
              >
                {item.badge > 99 ? '99+' : item.badge}
              </span>
            ) : null}
            {current && (
              <span
                aria-hidden="true"
                className="absolute inset-x-2 -bottom-px h-0.5 rounded-full bg-accent-fill"
              />
            )}
          </Link>
        );
      })}
    </nav>
  );
}
