import type { ReactNode } from 'react';
import { Link, useMatch, useResolvedPath } from 'react-router';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { Logo } from './Logo.tsx';

/**
 * C-WEB-SHELL: the frame of every web page (W-SYSTEM-05). From 1024 px a sidebar (232 px open,
 * 256 px in the staff areas, 72 px collapsed at 1024–1279) beside a column with the top bar and the content; under 1024 px
 * (and for guests) no sidebar: the top bar or app bar over the content, and the bottom nav.
 * Content is capped at 1440 px and centred. `src/app/Shell.tsx` fills it for the signed-in user.
 */
export function WebShell({
  sidebar,
  header,
  banner,
  bottomNav,
  children,
  bleed = false,
  fit = false,
}: {
  sidebar?: ReactNode;
  header?: ReactNode;
  banner?: ReactNode;
  bottomNav?: ReactNode;
  children: ReactNode;
  /**
   * The content runs to the edges (a film backdrop): no padding; `full` also lifts the 1440 px
   * cap (the chat panes at 1600).
   */
  bleed?: boolean | 'full';
  /**
   * The page fills the window's height left under the bars and banners and scrolls inside
   * itself (the rooms page): the shell is one window high instead of growing with the page.
   */
  fit?: boolean;
}) {
  return (
    <div className={cx('flex bg-surface-0 text-text-primary', fit ? 'h-dvh' : 'min-h-dvh')}>
      <a
        href="#content"
        data-testid="W-SYSTEM-05.skip-to-content"
        className="fixed top-2 left-2 z-60 -translate-y-20 rounded-m bg-text-primary px-4 py-3 type-label-l text-surface-0 transition-transform duration-fast focus:translate-y-0"
      >
        Skip to content
      </a>
      {sidebar}
      <div className={cx('flex min-w-0 flex-1 flex-col', fit && 'min-h-0')}>
        {header}
        {banner}
        <main
          id="content"
          tabIndex={-1}
          data-testid="W-SYSTEM-05.content"
          className={cx(
            'mx-auto flex w-full min-w-0 flex-1 flex-col focus:outline-none',
            bleed !== 'full' && 'max-w-360',
            !bleed && 'px-4 py-6 laptop-compact:px-8',
            fit && 'min-h-0',
            Boolean(bottomNav) &&
              (fit
                ? 'pb-(--spacing-bottom-nav)'
                : 'pb-[calc(var(--spacing-bottom-nav)+var(--spacing-6))]'),
          )}
        >
          {children}
        </main>
        {bottomNav}
      </div>
    </div>
  );
}

/** The sidebar column: logo, main navigation, the staff group and the shortcut hint. */
export function Sidebar({
  collapsed,
  wide = false,
  nav,
  staff,
  footer,
}: {
  collapsed: boolean;
  /** 256 px instead of 232: the staff areas (W-ADMIN-01, W-MOD-01) draw the wider column. */
  wide?: boolean;
  nav: ReactNode;
  staff?: ReactNode;
  footer?: ReactNode;
}) {
  // The column (surface and border) runs the page's full height; its content stays in view.
  return (
    <div
      data-testid="W-SYSTEM-05.sidebar"
      data-collapsed={collapsed ? 'true' : 'false'}
      className={cx(
        'shrink-0 self-stretch border-r border-surface-3 bg-surface-1',
        collapsed ? 'w-18' : wide ? 'w-64' : 'w-58',
      )}
    >
      {/* Sticky makes the column a stacking context: z-30 (the top bar's) keeps the menus that
          open from its foot above the page's own sticky parts, such as the settings navigation. */}
      <div
        className={cx(
          'sticky top-0 z-30 flex h-dvh flex-col gap-1 px-3 py-4',
          collapsed && 'items-center',
        )}
      >
        <div className={cx('mb-3 flex h-12 items-center', collapsed ? 'justify-center' : 'px-2')}>
          <Logo variant={collapsed ? 'mark' : 'full'} />
        </div>
        {/* Only the links scroll: the foot's bell and account menus open outside the sidebar. */}
        <div
          className={cx(
            'flex min-h-0 w-full flex-1 flex-col gap-1 overflow-x-hidden overflow-y-auto',
            collapsed && 'items-center',
          )}
        >
          <nav aria-label="Main" className="w-full">
            <ul className="flex flex-col gap-1">{nav}</ul>
          </nav>
          {staff && (
            <nav aria-label="Staff" className="w-full">
              <hr className="mx-1 my-3 border-surface-3" />
              {!collapsed && <p className="mb-1 px-3 type-mono-s text-text-tertiary">Staff</p>}
              <ul className="flex flex-col gap-1">{staff}</ul>
            </nav>
          )}
        </div>
        <div className="w-full">{footer}</div>
      </div>
    </div>
  );
}

/**
 * One sidebar entry: icon and label (only the icon when collapsed, with the label as tooltip and
 * accessible name). The current page is `aria-current="page"`, on surface.3 with a filled icon.
 * `staff` entries are smaller and open in a new tab when `newTab`.
 */
export function SidebarLink({
  to,
  icon,
  label,
  badge,
  collapsed,
  end = false,
  staff = false,
  newTab = false,
  current,
  parent = false,
  testId,
  badgeLabel = (count) => `${count} unread`,
}: {
  to: string;
  icon: string;
  label: string;
  badge?: number | null;
  /** How the badge is read after the label: `3 unread` by default, `4 pending` on staff queues. */
  badgeLabel?: (count: number) => string;
  collapsed: boolean;
  end?: boolean;
  staff?: boolean;
  newTab?: boolean;
  /** Overrides the router's match (Profile is current on the user's own cinema only). */
  current?: boolean;
  /** Its pages are listed under it: the page's own entry is marked there, not here (W-ADMIN). */
  parent?: boolean;
  testId?: string;
}) {
  // Collapsed, the label is only the accessible name and the tooltip (no visually hidden text).
  const name = badge ? `${label}, ${badgeLabel(badge)}` : collapsed ? label : undefined;
  // Not NavLink: it drops `aria-current` when only `current` says the page belongs here.
  const { pathname } = useResolvedPath(to);
  const matched = useMatch({ path: pathname, end }) !== null;
  const on = !parent && (current ?? matched);
  return (
    <li>
      <Link
        to={to}
        data-testid={testId}
        title={collapsed ? label : undefined}
        aria-label={name}
        aria-current={on ? 'page' : undefined}
        target={newTab ? '_blank' : undefined}
        rel={newTab ? 'noopener' : undefined}
        className={cx(
          'relative flex items-center rounded-m transition-colors duration-fast',
          staff ? 'h-11' : 'h-12',
          collapsed ? 'w-12 justify-center' : 'gap-3.5 px-3',
          on
            ? 'bg-surface-3 text-text-primary'
            : cx(
                parent ? 'text-text-primary' : 'text-text-secondary',
                'hover:bg-surface-2 hover:text-text-primary',
              ),
        )}
      >
        <Icon name={icon} size={staff ? 22 : 24} filled={on} />
        {!collapsed && <span className="flex-1 truncate type-label-l">{label}</span>}
        {badge ? (
          <span
            aria-hidden="true"
            className={cx(
              'grid h-5 min-w-5 place-items-center rounded-full bg-accent-fill px-1.5 font-mono text-[length:var(--text-mono-s)] leading-none font-semibold text-accent-on-fill',
              collapsed && 'absolute top-1 right-1 h-4 min-w-4 px-1',
            )}
          >
            {badge > 99 ? '99+' : badge}
          </span>
        ) : null}
        {newTab && !collapsed && (
          <Icon name="open_in_new" size={16} className="text-text-tertiary" />
        )}
      </Link>
    </li>
  );
}
