import { useLayoutEffect, useRef } from 'react';
import { Link, Outlet, useLocation, useNavigate, useNavigationType } from 'react-router';
import { useCurrentUser, useSession } from '../api/session.ts';
import Icon from '../design/Icon.tsx';
import { Disc, Wordmark } from '../design/Logo.tsx';
import { iconButtonClass } from '../design/styles.ts';
import SearchBox from '../features/catalog/SearchBox.tsx';
import AccountMenu from '../features/identity/AccountMenu.tsx';
import Bell from '../features/notification/Bell.tsx';
import BottomNav from './BottomNav.tsx';
import { useUnreadRooms } from '../features/chat/unreadRooms.ts';
import { cinemaPath } from './sections.ts';
import SideNav from './SideNav.tsx';

/**
 * Starts every newly opened page at its top; a single-page app would keep the last page's place.
 * Back and Forward, a filter in the address and a link to a part of a page keep theirs.
 */
function useTopOfNewPage() {
  const { pathname, hash } = useLocation();
  const back = useNavigationType() === 'POP';
  const shown = useRef(pathname);
  useLayoutEffect(() => {
    if (shown.current === pathname) return;
    shown.current = pathname;
    if (!back && hash === '') window.scrollTo(0, 0);
  }, [pathname, hash, back]);
}

/**
 * The frame around every page (W-SYSTEM-05, C-WEB-SHELL): a skip link, the navigation, the header
 * and the page. From 1024 px (`lg`) a member has the sidebar and a top bar with the search field;
 * below, the app bar and the bottom bar of the app (C-APP-BAR, C-BOTTOM-NAV). Guests have the header
 * only.
 */
export default function Layout() {
  useTopOfNewPage();
  const user = useCurrentUser();
  const guest = useSession().status === 'anonymous';
  const { pathname } = useLocation();
  const searching = pathname === '/search';

  // What the app bar shows below 1024 px in place of the logo. Only the cinema itself is a section
  // with the gear; its own pages (a list) are opened from it and have Back. The address may have
  // the username in any letter case, as the server reads it.
  const ownCinema =
    user !== null && pathname.toLowerCase() === cinemaPath(user.username).toLowerCase();
  const title = ownCinema ? 'My cinema' : pathname === '/rooms' ? 'Rooms' : null;
  const section = pathname === '/' || searching || title !== null;
  const pushed = user !== null && !section;

  return (
    <div className="flex min-h-screen bg-surface-0 text-primary">
      <a
        href="#content"
        data-testid="W-SYSTEM-05.skip-to-content"
        className="sr-only z-30 rounded-m bg-surface-3 px-3 py-2 font-semibold focus:not-sr-only focus:fixed focus:top-2 focus:left-4"
      >
        Skip to content
      </a>
      {user && <MemberNav username={user.username} role={user.role} />}
      <div className="flex min-w-0 flex-1 flex-col">
        <header
          data-testid="W-SYSTEM-05.header"
          className="sticky top-0 z-10 flex min-h-14 items-center gap-1 bg-surface-0 px-4 lg:h-16 lg:gap-3 lg:border-b lg:border-surface-2 lg:px-6"
        >
          {pushed && <BackButton />}
          {pushed && pathname === '/coming-soon' && (
            <p className="truncate font-display text-[22px] font-extrabold uppercase lg:hidden">
              Coming soon
            </p>
          )}
          {title && (
            <p className="font-display text-[26px] font-extrabold uppercase lg:hidden">{title}</p>
          )}
          <Link
            to="/"
            aria-label="Solaris home"
            data-testid="W-SYSTEM-05.logo"
            className={`flex items-center gap-2.5 rounded-s focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text ${
              // The logo of a member is the top of the sidebar.
              user ? 'lg:fixed lg:top-4 lg:left-5 lg:h-12' : 'lg:mr-3'
            } ${pushed || title || (searching && user) ? 'max-lg:hidden' : ''}`}
          >
            <Disc className="size-8 max-lg:hidden" />
            <Wordmark
              className={`text-[26px] tracking-[.08em] lg:text-2xl lg:tracking-[.1em] ${
                user ? 'lg:max-xl:hidden' : ''
              }`}
            />
          </Link>
          {/* Below 1024 px the field is on the Search page only (W-SEARCH-02.phone). */}
          <div
            className={`min-w-0 flex-1 *:max-w-none lg:max-w-[560px] ${
              searching ? 'max-lg:py-2' : 'max-lg:hidden'
            }`}
          >
            <SearchBox />
          </div>
          <div className="ml-auto flex items-center gap-1 lg:gap-2">
            {guest && <GuestLinks searching={searching} />}
            <Bell onPhones={section && !searching} />
            <AccountMenu onPhones={ownCinema || guest} />
          </div>
        </header>
        <main
          id="content"
          tabIndex={-1}
          data-testid="W-SYSTEM-05.content"
          className={`mx-auto flex w-full max-w-[1440px] flex-1 flex-col px-4 focus:outline-none lg:px-8 ${
            user ? 'max-lg:pb-[calc(72px+env(safe-area-inset-bottom))]' : ''
          }`}
        >
          <Outlet />
        </main>
      </div>
    </div>
  );
}

/** The sidebar and the bottom bar: CSS shows one of them. */
function MemberNav({ username, role }: { username: string; role: string }) {
  const unread = useUnreadRooms();
  return (
    <>
      <SideNav username={username} role={role} unread={unread} />
      <BottomNav username={username} unread={unread} />
    </>
  );
}

function GuestLinks({ searching }: { searching: boolean }) {
  return (
    <>
      <Link
        to="/coming-soon"
        className="flex h-10 items-center px-3.5 text-sm font-semibold whitespace-nowrap hover:text-accent-text focus-visible:outline-2 focus-visible:outline-accent-text max-lg:hidden"
      >
        Coming soon
      </Link>
      {/* Guests have no bottom bar, and no frame shows how they reach Search on a phone
          (design/open-questions.md). */}
      {!searching && (
        <Link to="/search" aria-label="Search" className={`${iconButtonClass} lg:hidden`}>
          <Icon name="search" />
        </Link>
      )}
    </>
  );
}

/** Back to the page before, or Home when the page was opened from outside. */
function BackButton() {
  const navigate = useNavigate();
  const { key } = useLocation();
  return (
    <button
      type="button"
      aria-label="Back"
      onClick={() => void (key === 'default' ? navigate('/') : navigate(-1))}
      className={`${iconButtonClass} -ml-2.5 lg:hidden`}
    >
      <Icon name="arrow_back" />
    </button>
  );
}
