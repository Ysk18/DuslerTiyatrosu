import { Link, NavLink } from 'react-router';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export interface BottomNavItem {
  /** The tab's test id: `C-BOTTOM-NAV.<name>`. */
  name: string;
  to: string;
  label: string;
  icon: string;
  /** Unread count shown on the icon ("Rooms, 3 unread"). */
  badge?: number | null;
  /** The tab is current only on this exact path (Home). */
  end?: boolean;
  /** Other paths that belong to the tab (Profile: the cinema's sub-pages). */
  current?: boolean;
}

/**
 * C-BOTTOM-NAV: the four tabs of the phone and tablet layouts (Home, Search, Rooms with its
 * unread badge, Profile). The current tab is `aria-current="page"`, drawn with a filled icon and
 * an accent bar.
 */
export function BottomNav({ items }: { items: BottomNavItem[] }) {
  return (
    <nav
      aria-label="Main"
      data-testid="C-BOTTOM-NAV"
      className="fixed inset-x-0 bottom-0 z-30 border-t border-outline-subtle bg-surface-1 pb-[env(safe-area-inset-bottom)]"
    >
      <ul className="mx-auto flex h-bottom-nav max-w-140">
        {items.map((item) => (
          <li key={item.name} className="flex flex-1">
            {item.current ? (
              // NavLink sets aria-current only on its own match; a tab that owns other paths
              // (Profile: the cinema's pages and Settings) is current there too.
              <Link
                to={item.to}
                aria-current="page"
                data-testid={`C-BOTTOM-NAV.${item.name}`}
                aria-label={item.badge ? `${item.label}, ${item.badge} unread` : undefined}
                className={tabClasses(true)}
              >
                {tab(item, true)}
              </Link>
            ) : (
              <NavLink
                to={item.to}
                end={item.end}
                data-testid={`C-BOTTOM-NAV.${item.name}`}
                aria-label={item.badge ? `${item.label}, ${item.badge} unread` : undefined}
                className={({ isActive }) => tabClasses(isActive)}
              >
                {({ isActive }) => tab(item, isActive)}
              </NavLink>
            )}
          </li>
        ))}
      </ul>
    </nav>
  );
}

function tabClasses(on: boolean) {
  return cx(
    'relative flex flex-1 flex-col items-center justify-center gap-1 type-label-m transition-colors duration-fast',
    on ? 'text-text-primary' : 'text-text-tertiary hover:text-text-secondary',
  );
}

function tab(item: BottomNavItem, active: boolean) {
  const on = active;
  return (
    <>
      {on && (
        <span
          aria-hidden="true"
          className="absolute top-0 h-0.75 w-7 rounded-b-xs bg-accent-fill"
        />
      )}
      <span className="relative">
        <Icon name={item.icon} filled={on} size={24} />
        {item.badge ? (
          <span
            aria-hidden="true"
            className="absolute -top-1 -right-2.5 grid h-4 min-w-4 place-items-center rounded-full bg-accent-fill px-1 font-mono text-[length:var(--text-mono-s)] leading-none font-semibold text-accent-on-fill"
          >
            {item.badge > 99 ? '99+' : item.badge}
          </span>
        ) : null}
      </span>
      {item.label}
    </>
  );
}
