import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useCallback, useEffect, useMemo, useState } from 'react';
import { Link, NavLink, Outlet, useLocation } from 'react-router';
import { api } from '../../api/client.ts';
import { useCurrentUser } from '../../api/session.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import { Banner, Button, cx, Icon, useLayout } from '../../design/index.ts';
import { CrumbsContext } from './crumbs.ts';
import { paths as adminApi, badgeCount, pendingCount } from './adminData.ts';
import { useLoad } from './load.ts';
import { NO_FILTERS, openItems, paths as moderationApi } from './moderationData.ts';
import {
  changedBy,
  SettingsContext,
  useFlagOnly,
  type ModerationSettings,
} from './moderationSettings.ts';
import { type OpenItems, StaffContext } from './staffContext.ts';
import { staffPaths } from './staffPaths.ts';

type Area = 'admin' | 'moderation';

interface SubLink {
  to: string;
  label: string;
  icon: string;
  /** Also current on these address prefixes (the history pages belong to the queue). */
  also?: string[];
  end?: boolean;
  badge?: number | null;
  /** The badge may be short of the real count ("50+"). */
  badgeMore?: boolean;
  /** What the badge counts, as it is read ("8 open"). */
  badgeWord?: string;
  /** Amber: someone waits for an answer. Grey: a plain count. */
  badgeTone?: 'warning' | 'neutral';
  testId: string;
}

function subLinks(
  area: Area,
  pending: number | null,
  pendingMore: boolean,
  open: OpenItems | null,
): SubLink[] {
  if (area === 'admin') {
    return [
      {
        to: staffPaths.statistics(),
        label: 'Statistics',
        icon: 'bar_chart',
        end: true,
        testId: 'C-STAFF-NAV.statistics',
      },
      { to: staffPaths.users(), label: 'Users', icon: 'group', testId: 'C-STAFF-NAV.users' },
      {
        to: staffPaths.verification(),
        label: 'Verification requests',
        icon: 'verified_user',
        badge: pending,
        badgeMore: pendingMore,
        badgeWord: 'pending',
        testId: 'C-STAFF-NAV.verification',
      },
    ];
  }
  return [
    {
      to: staffPaths.queue(),
      label: 'Queue',
      icon: 'inbox',
      end: true,
      also: ['/moderation/users/', '/moderation/content/'],
      badge: open?.count,
      badgeMore: open?.more,
      badgeWord: 'open',
      badgeTone: 'neutral',
      testId: 'C-STAFF-NAV.queue',
    },
    {
      to: staffPaths.words(),
      label: 'Word lists',
      icon: 'spellcheck',
      testId: 'C-STAFF-NAV.words',
    },
    {
      to: staffPaths.domains(),
      label: 'Blocked domains',
      icon: 'link_off',
      testId: 'C-STAFF-NAV.domains',
    },
    { to: staffPaths.settings(), label: 'Settings', icon: 'tune', testId: 'C-STAFF-NAV.settings' },
  ];
}

/**
 * The sub-navigation of a staff area. In the sidebar (from 1024 px) it is indented under the
 * Staff group, icons only while the sidebar is collapsed; under 1024 px (no sidebar) it is a row
 * of tabs under the staff bar.
 */
function StaffNav({
  links,
  variant,
}: {
  links: SubLink[];
  variant: 'sidebar' | 'collapsed' | 'tabs';
}) {
  const { pathname } = useLocation();
  const items = links.map((link) => {
    const also = link.also?.some((prefix) => pathname.startsWith(prefix)) ?? false;
    const name = link.badge
      ? `${link.label}, ${badgeCount(link.badge, link.badgeMore)} ${link.badgeWord}`
      : link.label;
    return (
      <li key={link.to} className={variant === 'tabs' ? 'shrink-0' : undefined}>
        <NavLink
          to={link.to}
          end={link.end}
          data-testid={link.testId}
          aria-label={link.badge || variant === 'collapsed' ? name : undefined}
          title={variant === 'collapsed' ? link.label : undefined}
          aria-current={also ? 'page' : undefined}
          className={({ isActive }) =>
            cx(
              'relative flex items-center gap-2 rounded-m type-label-l transition-colors duration-fast',
              variant === 'sidebar' && 'h-10 pr-3 pl-11',
              variant === 'collapsed' && 'size-12 justify-center',
              variant === 'tabs' && 'h-11 px-3',
              isActive || also
                ? cx(
                    'bg-surface-3 text-text-primary',
                    variant === 'sidebar' && 'shadow-[inset_3px_0_0_var(--color-accent-fill)]',
                    variant === 'tabs' && 'shadow-[inset_0_-2px_0_var(--color-accent-text)]',
                  )
                : 'text-text-secondary hover:bg-surface-2 hover:text-text-primary',
            )
          }
        >
          {variant === 'collapsed' ? (
            <Icon name={link.icon} size={22} />
          ) : (
            <span className="min-w-0 flex-1 truncate">{link.label}</span>
          )}
          {link.badge ? (
            <span
              aria-hidden="true"
              className={cx(
                'grid h-5 min-w-5 place-items-center rounded-full px-1.5 type-label-m',
                link.badgeTone === 'neutral'
                  ? 'bg-outline-subtle text-text-primary'
                  : 'bg-warning-text text-surface-0',
                variant === 'collapsed' && 'absolute top-0.5 right-0.5 h-4 min-w-4 px-1',
              )}
            >
              {badgeCount(link.badge, link.badgeMore)}
            </span>
          ) : null}
        </NavLink>
      </li>
    );
  });
  if (variant === 'tabs') {
    return (
      <nav aria-label="Staff pages" data-testid="C-STAFF-NAV" className="border-b border-surface-2">
        <ul className="flex gap-1 overflow-x-auto px-2 py-1">{items}</ul>
      </nav>
    );
  }
  return (
    <li data-testid="C-STAFF-NAV">
      <ul
        aria-label="Staff pages"
        className={cx('flex flex-col gap-0.5', variant === 'collapsed' && 'items-center')}
      >
        {items}
      </ul>
    </li>
  );
}

/** The flag-only banner (W-MOD-08 `.on-banner`): on every staff page while the mode is on. */
function FlagOnlyBanner({ settings }: { settings: ModerationSettings }) {
  const { admin, busy, error, set } = useFlagOnly();
  const by = changedBy(settings, 'Turned on');
  return (
    <Banner
      kind="warning"
      testId="C-BANNER.flag-only"
      action={
        admin ? (
          <Button
            variant="secondary"
            size="s"
            loading={busy}
            testId="C-BANNER.flag-only.turn-off"
            onClick={() => void set(false)}
          >
            Turn off
          </Button>
        ) : undefined
      }
    >
      <p className="type-body-m text-text-primary">
        <strong className="font-semibold">Flag-only mode is on.</strong> Nothing is refused: content
        with blocked words, blocked domains or insecure links is published and flagged to this
        queue.{by && ` ${by}`}
      </p>
      {error && <p className="type-body-m text-danger-text">{error}</p>}
    </Banner>
  );
}

/**
 * The frame of both staff areas (W-ADMIN-*, W-MOD-*): the staff bar (breadcrumbs, "Staff area ·
 * actions are logged", Back to Solaris) in place of the member top bar, the area's
 * sub-navigation in the sidebar's Staff group, and the flag-only banner. It loads the
 * moderation settings once and, for the admin area, the pending verification count.
 */
export default function StaffLayout({ area }: { area: Area }) {
  const me = useCurrentUser();
  const layout = useLayout();
  const [crumbs, setCrumbs] = useState<string[]>([]);
  const [settings, reloadSettings] = useLoad<ModerationSettings>(moderationApi.settings);
  const [changed, setChanged] = useState<ModerationSettings | null>(null);
  const [pending, setPending] = useState<{ count: number; more: boolean } | null>(null);
  const [pendingVersion, setPendingVersion] = useState(0);
  const isAdmin = me?.role === 'admin';

  useEffect(() => {
    if (area !== 'admin' || !isAdmin) return;
    const controller = new AbortController();
    api<Schemas['PendingApplications']>(adminApi.pendingApplications, {
      signal: controller.signal,
    })
      .then((answer) => setPending(pendingCount(answer)))
      .catch(() => {});
    return () => controller.abort();
  }, [area, isAdmin, pendingVersion]);

  // The queue without filters loads the open items itself and tells the count (`showOpen`).
  const { pathname, search } = useLocation();
  const onQueue = pathname === staffPaths.queue() && search === '';
  const [open, setOpen] = useState<OpenItems | null>(null);
  const [openVersion, setOpenVersion] = useState(0);
  useEffect(() => {
    if (area !== 'moderation' || onQueue) return;
    const controller = new AbortController();
    api<Schemas['QueuePage']>(moderationApi.queue(NO_FILTERS, null), {
      signal: controller.signal,
    })
      .then((page) => setOpen(openItems(page)))
      .catch(() => {});
    return () => controller.abort();
  }, [area, onQueue, openVersion]);
  const reloadOpen = useCallback(() => setOpenVersion((n) => n + 1), []);
  const showOpen = useCallback(
    (next: OpenItems) =>
      setOpen((now) => (now?.count === next.count && now.more === next.more ? now : next)),
    [],
  );
  const changeOpen = useCallback(
    (by: number) => setOpen((now) => now && { ...now, count: Math.max(0, now.count + by) }),
    [],
  );

  const reloadPending = useCallback(() => setPendingVersion((n) => n + 1), []);
  const frame = useMemo(
    () => ({
      pending: pending?.count ?? null,
      pendingMore: pending?.more ?? false,
      reloadPending,
      showOpen,
      changeOpen,
      reloadOpen,
    }),
    [pending, reloadPending, showOpen, changeOpen, reloadOpen],
  );

  const desktop = layout === 'wide' || layout === 'compact';
  const links = useMemo(
    () => subLinks(area, pending?.count ?? null, pending?.more ?? false, open),
    [area, pending, open],
  );
  const shell = useMemo(
    () => ({
      topBar: false,
      bleed: true,
      staffNav: desktop ? (
        <StaffNav links={links} variant={layout === 'compact' ? 'collapsed' : 'sidebar'} />
      ) : undefined,
    }),
    [desktop, layout, links],
  );
  useShellOptions(shell);

  const shown: ModerationSettings | null =
    changed ?? (settings.kind === 'ready' ? settings.data : null);
  const settingsState = useMemo(
    () => ({ settings, shown, changed: setChanged, reload: reloadSettings }),
    [settings, shown, reloadSettings],
  );

  const root = area === 'admin' ? 'Admin' : 'Moderation';
  const logged =
    area === 'admin' ? 'Staff area · actions are logged' : 'Staff area · decisions are logged';

  return (
    <StaffContext.Provider value={frame}>
      <SettingsContext.Provider value={settingsState}>
        <CrumbsContext.Provider value={setCrumbs}>
          <div className="flex min-w-0 flex-1 flex-col">
            <header
              data-testid="C-STAFF-BAR"
              className="sticky top-0 z-30 flex h-14 shrink-0 items-center gap-3 border-b border-surface-2 bg-surface-0 px-4 laptop-compact:px-6"
            >
              <nav aria-label="Breadcrumb" className="min-w-0 flex-1">
                <ol className="flex min-w-0 items-center gap-2 type-body-m text-text-secondary">
                  <li className={cx('shrink-0', crumbs.length > 0 && 'max-tablet:hidden')}>
                    <Link
                      to={area === 'admin' ? staffPaths.statistics() : staffPaths.queue()}
                      className="hover:text-text-primary pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center"
                    >
                      {root}
                    </Link>
                  </li>
                  {crumbs.map((crumb, index) => (
                    <Crumb
                      key={`${index}-${crumb}`}
                      last={index === crumbs.length - 1}
                      first={index === 0}
                      // Only the admin area has a page of all users.
                      to={crumb === 'Users' && area !== 'admin' ? undefined : CRUMB_PAGES[crumb]}
                    >
                      {crumb}
                    </Crumb>
                  ))}
                </ol>
              </nav>
              <span className="hidden h-7 shrink-0 items-center gap-1.5 rounded-s border border-outline-subtle px-2.5 type-mono-s text-text-secondary laptop-compact:flex">
                <Icon name="shield_person" size={16} />
                {logged}
              </span>
              <Link
                to="/"
                aria-label="Back to Solaris"
                className="flex h-10 shrink-0 items-center gap-1.5 rounded-m px-2 type-label-l text-text-secondary hover:bg-surface-2 hover:text-text-primary"
              >
                <Icon name="arrow_back" size={18} />
                <span className="max-tablet:hidden">Back to Solaris</span>
              </Link>
            </header>
            {!desktop && <StaffNav links={links} variant="tabs" />}
            {shown?.flag_only && <FlagOnlyBanner settings={shown} />}
            <div className="flex min-w-0 flex-1 flex-col px-4 py-6 laptop-compact:px-7">
              <Outlet />
            </div>
          </div>
        </CrumbsContext.Provider>
      </SettingsContext.Provider>
    </StaffContext.Provider>
  );
}

/** The pages a crumb before the last one leads back to (RR-072). */
const CRUMB_PAGES: Record<string, string | undefined> = {
  Users: staffPaths.users(),
  Queue: staffPaths.queue(),
};

function Crumb({
  children,
  last,
  first,
  to,
}: {
  children: ReactNode;
  last: boolean;
  first: boolean;
  to?: string;
}) {
  return (
    <li className={cx('flex min-w-0 items-center gap-2', !last && 'max-tablet:hidden')}>
      <Icon
        name="chevron_right"
        size={16}
        className={cx('shrink-0 text-text-tertiary', first && 'max-tablet:hidden')}
      />
      {!last && to ? (
        <Link
          to={to}
          className="truncate hover:text-text-primary pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center"
        >
          {children}
        </Link>
      ) : (
        <span
          aria-current={last ? 'page' : undefined}
          className={cx('truncate', last && 'font-semibold text-text-primary')}
        >
          {children}
        </span>
      )}
    </li>
  );
}
