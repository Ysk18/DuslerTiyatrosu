import type { Schemas } from '@solaris/api-types';
import {
  type RefObject,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import { NavLink, Outlet, useLocation, useNavigate } from 'react-router';
import { logOut, type Session, useSession } from '../api/session.ts';
import { leaveForHome } from '../auth/leave.ts';
import { loginPath, withNext } from '../auth/next.ts';
import {
  AppBar,
  Banner,
  BottomNav,
  ButtonLink,
  cx,
  Icon,
  type Layout,
  Logo,
  Menu,
  type MenuEntry,
  Sidebar,
  SidebarLink,
  UserAvatar,
  useLayout,
  WebShell,
} from '../design/index.ts';
import TopBarSearch from '../features/discovery/TopBarSearch.tsx';
import { useMyPhoto } from './myPhoto.ts';
import { paths } from './paths.ts';
import { useRoomsUnread } from './roomsUnread.ts';
import { type Section, sectionOf } from './section.ts';
import ShellBell from './ShellBell.tsx';
import { type ShellOptions, ShellOptionsContext } from './shellOptions.ts';

type Me = Schemas['Me'];

/**
 * C-WEB-SHELL for the app (W-SYSTEM-05): around every page but the full-screen ones (Log in,
 * Create account …). A signed-in user gets the sidebar from 1024 px (collapsed at 1024–1279) with
 * Home, Search, Rooms (unread badge), Profile and, for staff, Admin and Moderation; the top bar
 * with the search (`/` focuses it), the bell and the account menu. Under 1024 px: the app bar
 * with the bell and the account menu, and the bottom nav. Guests get the guest top bar (logo,
 * search, Coming soon, Log in, Create account), without the search on the landing page; on a
 * phone, Search and Coming soon are icon links next to Log in.
 */
export default function Shell() {
  const session = useSession();
  const layout = useLayout();
  const location = useLocation();
  const navigate = useNavigate();
  const online = useOnline();
  const search = useRef<HTMLInputElement>(null);
  const [options, setOptions] = useState<ShellOptions | null>(null);
  const setShellOptions = useCallback((next: ShellOptions | null) => setOptions(next), []);

  const member = session.status === 'authenticated';
  const user = member ? (session.user ?? null) : null;
  const desktop = layout === 'wide' || layout === 'compact';
  const rooms = useRoomsUnread(member);
  const photoVersion = useMyPhoto(user?.username ?? null);
  const showSearch = desktop || layout === 'tablet';

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key !== '/' || event.ctrlKey || event.metaKey || event.altKey) return;
      if (isTyping(event.target)) return;
      const input = search.current;
      if (!input) return;
      event.preventDefault();
      input.focus();
    }
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  let header;
  if (member && options?.topBar === false) {
    // The page draws its own header (settings, the film backdrop), on every width.
    header = null;
  } else if (!member) {
    header = (
      <GuestTopBar
        layout={layout}
        session={session}
        searchRef={search}
        // The search page has its own field below 1024 px (W-SEARCH-02.tablet-list-view).
        withSearch={
          showSearch &&
          location.pathname !== '/' &&
          (desktop || location.pathname !== paths.search())
        }
        next={`${location.pathname}${location.search}`}
      />
    );
  } else if (desktop) {
    header = (
      <header
        data-testid="W-SYSTEM-05.header"
        className="sticky top-0 z-30 flex h-16 shrink-0 items-center gap-3 border-b border-surface-2 bg-surface-0 px-6"
      >
        <div className="flex min-w-0 flex-1">
          {/* 440 px, as every member frame draws it (W-SYSTEM-05). */}
          <div className="flex w-full max-w-110 min-w-0">
            <TopBarSearch inputRef={search} />
          </div>
        </div>
        {options?.topBarAction}
        <ShellBell />
        <AccountMenu user={user} photoVersion={photoVersion} layout={layout} />
      </header>
    );
  } else {
    const page = options?.appBar;
    header = (
      <AppBar
        testId="W-SYSTEM-05.header"
        title={page?.title ?? <Logo variant="wordmark" size="l" />}
        leading={page ? 'back' : 'none'}
        onLeading={() => (page?.backTo ? void navigate(page.backTo) : void navigate(-1))}
        actions={
          <>
            {page?.actions}
            <ShellBell asLink />
            <AccountMenu user={user} photoVersion={photoVersion} layout={layout} />
          </>
        }
      />
    );
  }

  // A page without the top bar keeps the bell and the account at the sidebar's foot
  // (W-CHAT-07.1280: the rooms page; settings).
  const footTools = member && desktop && options?.topBar === false;

  const staffArea =
    location.pathname.startsWith('/admin') || location.pathname.startsWith('/moderation');
  const inAdmin = location.pathname.startsWith('/admin');
  const collapsed = layout === 'compact' || options?.sidebar === 'collapsed';
  useStaffLayers(staffArea && member && desktop, collapsed);
  const profile = user ? paths.cinema(user.username) : paths.settings();
  const section =
    options?.section ?? sectionOf(location.pathname, user && paths.cinema(user.username));
  /** Forces an entry on or off when the page's section is known; else its own address decides. */
  const current = (entry: Section) => (section ? section === entry : undefined);

  const sidebar =
    member && desktop ? (
      <Sidebar
        collapsed={collapsed}
        wide={staffArea}
        nav={
          <>
            <SidebarLink
              to="/"
              end
              icon="home"
              label="Home"
              collapsed={collapsed}
              current={current('home')}
            />
            <SidebarLink
              to={paths.search()}
              icon="search"
              label="Search"
              collapsed={collapsed}
              current={current('search')}
            />
            <SidebarLink
              to={paths.chat()}
              icon="forum"
              label="Rooms"
              badge={rooms}
              collapsed={collapsed}
              current={current('rooms')}
            />
            <SidebarLink
              to={profile}
              icon="person"
              label="Profile"
              collapsed={collapsed}
              // Only my own cinema, and what belongs to it .
              current={section === 'profile'}
            />
          </>
        }
        staff={
          user && (user.role === 'admin' || user.role === 'moderator') ? (
            <>
              {user.role === 'admin' && (
                <SidebarLink
                  to={paths.admin()}
                  icon="admin_panel_settings"
                  label="Admin"
                  staff
                  parent={inAdmin && Boolean(options?.staffNav)}
                  newTab={!staffArea}
                  collapsed={collapsed}
                />
              )}
              {/* A staff area's own pages sit under the link of that area (W-ADMIN, W-MOD). */}
              {inAdmin && options?.staffNav}
              <SidebarLink
                to={paths.moderation()}
                icon="gavel"
                label="Moderation"
                staff
                parent={staffArea && !inAdmin && Boolean(options?.staffNav)}
                newTab={!staffArea}
                collapsed={collapsed}
              />
              {!inAdmin && options?.staffNav}
            </>
          ) : undefined
        }
        footer={
          <>
            {footTools && (
              <div
                data-testid="W-SYSTEM-05.sidebar-tools"
                className={cx(
                  'mb-2 flex items-center gap-1',
                  collapsed ? 'flex-col' : staffArea ? 'flex-row-reverse' : 'justify-between px-1',
                )}
              >
                <ShellBell placement="side" />
                <AccountMenu
                  user={user}
                  photoVersion={photoVersion}
                  layout={layout}
                  placement="side"
                  card={staffArea && !collapsed}
                />
              </div>
            )}
            {!collapsed && !staffArea && (
              <p aria-hidden="true" className="px-3 type-mono-s text-text-tertiary">
                / Search · Esc close
              </p>
            )}
          </>
        }
      />
    ) : undefined;

  const bottomNav =
    member && !desktop ? (
      <BottomNav
        items={[
          {
            name: 'home',
            to: '/',
            end: true,
            label: 'Home',
            icon: 'home',
            current: current('home'),
          },
          {
            name: 'search',
            to: paths.search(),
            label: 'Search',
            icon: 'search',
            current: current('search'),
          },
          {
            name: 'rooms',
            to: paths.chat(),
            label: 'Rooms',
            icon: 'forum',
            badge: rooms,
            current: current('rooms'),
          },
          {
            name: 'profile',
            to: profile,
            label: 'Profile',
            icon: 'person',
            current: section === 'profile',
          },
        ]}
      />
    ) : undefined;

  const banner = !online ? (
    <Banner kind="offline" testId="W-SYSTEM-03">
      You're offline. Some things may not load.
    </Banner>
  ) : session.status === 'unknown' && session.retrying ? (
    <Banner kind="reconnecting" testId="W-SYSTEM-05.reconnecting">
      Reconnecting…
    </Banner>
  ) : undefined;

  return (
    <ShellOptionsContext.Provider value={setShellOptions}>
      <WebShell
        sidebar={options?.bare ? undefined : sidebar}
        header={options?.bare ? undefined : header}
        banner={banner}
        bottomNav={options?.bare ? undefined : bottomNav}
        bleed={options?.bleed || options?.bare}
        fit={options?.fit}
      >
        <Outlet />
      </WebShell>
    </ShellOptionsContext.Provider>
  );
}

function GuestTopBar({
  layout,
  session,
  searchRef,
  withSearch,
  next,
}: {
  layout: Layout;
  session: Session;
  searchRef: RefObject<HTMLInputElement | null>;
  withSearch: boolean;
  next: string;
}) {
  const phone = layout === 'phone';
  const known = session.status !== 'unknown';
  // From the landing page and the Log in page itself, Log in needs no way back.
  const login = next === '/' || next.startsWith('/login') ? '/login' : loginPath(next);
  // An entry page itself hands on the way back it was given, not its own address.
  const back = new URLSearchParams(next.split('?')[1] ?? '').get('next') ?? next;
  return (
    <header
      data-testid="W-SYSTEM-05.header"
      className={cx(
        'sticky top-0 z-30 flex shrink-0 items-center bg-surface-0',
        phone ? 'h-app-bar gap-1 px-4' : 'h-16 gap-3 px-6 laptop:px-8',
      )}
    >
      <Logo size={phone ? 'l' : 'm'} variant={phone ? 'wordmark' : 'full'} />
      <div className="flex min-w-0 flex-1 justify-start pl-2">
        {withSearch && <TopBarSearch inputRef={searchRef} />}
      </div>
      {phone && (
        // Discovery is open to guests: on a phone Search and Coming soon are icons (RR-003).
        <nav aria-label="Discover" className="flex shrink-0 items-center">
          <IconLink to={paths.search()} icon="search" label="Search" />
          <IconLink to={paths.soon()} icon="event_upcoming" label="Coming soon" />
        </nav>
      )}
      {known && (
        <nav aria-label="Account" className="flex shrink-0 items-center gap-2">
          {!phone && (
            <ButtonLink to={paths.soon()} variant="ghost" size="s" className="shrink-0">
              Coming soon
            </ButtonLink>
          )}
          <ButtonLink to={login} variant="secondary" size="s" testId="W-SYSTEM-05.log-in">
            Log in
          </ButtonLink>
          {!phone && (
            <ButtonLink
              to={withNext(paths.register(), back)}
              variant="primary"
              size="s"
              testId="W-SYSTEM-05.create-account"
            >
              Create account
            </ButtonLink>
          )}
        </nav>
      )}
    </header>
  );
}

/** A round 48 px icon link of the guest phone bar; its name is its label. */
function IconLink({ to, icon, label }: { to: string; icon: string; label: string }) {
  return (
    <NavLink
      to={to}
      aria-label={label}
      title={label}
      className="grid size-11 place-items-center rounded-full text-text-secondary hover:bg-surface-2 aria-[current=page]:text-accent-text"
    >
      <Icon name={icon} size={24} />
    </NavLink>
  );
}

/**
 * The account menu behind my photo (or initial): My cinema, Admin (Admins), Settings, Log out. Under 1024
 * px, where there is no sidebar, it also holds the staff areas.
 */
function AccountMenu({
  user,
  photoVersion,
  layout,
  placement = 'top',
  card = false,
}: {
  user: Me | null;
  /** My photo (`useMyPhoto`), or `null` for the initial. */
  photoVersion: string | null;
  layout: Layout;
  /** `side`: at the sidebar's foot, the menu opens upwards (a page without the top bar). */
  placement?: 'top' | 'side';
  /** In the staff areas: photo, name and role, so it says who works here (W-ADMIN, W-MOD). */
  card?: boolean;
}) {
  const navigate = useNavigate();
  const desktop = layout === 'wide' || layout === 'compact';
  const side = placement === 'side';
  const name = user?.username ?? 'account';

  const entries = useMemo(() => {
    const list: MenuEntry[] = [];
    if (user) {
      list.push({
        kind: 'link',
        to: paths.cinema(user.username),
        label: 'My cinema',
        icon: 'person',
        testId: 'W-SYSTEM-05.my-cinema',
      });
      if (user.role === 'admin') {
        list.push({
          kind: 'link',
          to: paths.admin(),
          label: 'Admin',
          icon: 'admin_panel_settings',
          testId: 'W-SYSTEM-05.admin',
        });
      }
      if (!desktop && (user.role === 'admin' || user.role === 'moderator')) {
        list.push({
          kind: 'link',
          to: paths.moderation(),
          label: 'Moderation',
          icon: 'gavel',
          testId: 'W-SYSTEM-05.moderation',
        });
      }
    }
    list.push({
      kind: 'link',
      to: paths.settings(),
      label: 'Settings',
      icon: 'settings',
      testId: 'W-SYSTEM-05.settings',
    });
    list.push({ kind: 'separator', key: 'end' });
    list.push({
      kind: 'button',
      label: 'Log out',
      icon: 'logout',
      danger: true,
      testId: 'W-SYSTEM-05.log-out',
      onSelect: () => {
        void (async () => {
          await leaveForHome(navigate);
          await logOut();
        })();
      },
    });
    return list;
  }, [user, desktop, navigate]);

  return (
    <Menu
      testId="W-SYSTEM-05.user-menu"
      label={card && user ? `@${name}, ${user.role}` : `@${name}`}
      className={cx(card && 'min-w-0 flex-1')}
      entries={entries}
      align={side ? 'start' : 'end'}
      placement={side ? 'above' : 'below'}
      buttonClassName={cx(
        'flex items-center text-text-secondary hover:bg-surface-2 aria-expanded:bg-surface-2',
        card ? 'w-full gap-2.5 rounded-m bg-surface-2/50 p-2 text-left' : 'gap-1 rounded-full',
        card ? '' : desktop && !side ? 'h-11 pr-2 pl-1' : 'size-12 justify-center',
      )}
      button={
        <>
          <UserAvatar
            user={{ username: name, photo_version: photoVersion }}
            size="s"
            className={desktop && !card ? 'size-9' : undefined}
          />
          {card && user && (
            <span className="flex min-w-0 flex-col">
              <span className="truncate type-label-l text-text-primary">{user.username}</span>
              <span className="type-mono-s text-text-secondary">{user.role}</span>
            </span>
          )}
          {desktop && !side && <Icon name="expand_more" size={20} />}
        </>
      }
      header={
        user && (
          <p className="truncate px-4 pt-2 pb-2.5 type-label-m text-text-tertiary">
            Signed in as @{user.username}
          </p>
        )
      }
    />
  );
}

/** True while typing in a field, where `/` is a character, not the search shortcut. */
function isTyping(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return (
    target.isContentEditable ||
    target.tagName === 'INPUT' ||
    target.tagName === 'TEXTAREA' ||
    target.tagName === 'SELECT'
  );
}

/**
 * In a staff area the dialogs' dark layer leaves the sidebar and the staff bar bright, and the
 * toasts sit bottom right (W-ADMIN, W-MOD). Both are drawn on `document.body`, outside the shell,
 * so the shell says where they are on the root element.
 */
function useStaffLayers(on: boolean, collapsed: boolean) {
  useEffect(() => {
    if (!on) return;
    const root = document.documentElement;
    root.dataset.area = 'staff';
    root.style.setProperty('--layer-left', collapsed ? '4.5rem' : '16rem');
    root.style.setProperty('--layer-top', '3.5rem');
    return () => {
      delete root.dataset.area;
      root.style.removeProperty('--layer-left');
      root.style.removeProperty('--layer-top');
    };
  }, [on, collapsed]);
}

/** `navigator.onLine`, updated by the browser's online and offline events. */
function useOnline(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      window.addEventListener('online', onChange);
      window.addEventListener('offline', onChange);
      return () => {
        window.removeEventListener('online', onChange);
        window.removeEventListener('offline', onChange);
      };
    },
    () => navigator.onLine !== false,
    () => true,
  );
}
