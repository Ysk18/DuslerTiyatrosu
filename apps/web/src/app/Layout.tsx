import { useLayoutEffect, useRef } from 'react';
import { Link, Outlet, useLocation, useNavigationType } from 'react-router';
import SearchBox from '../features/catalog/SearchBox.tsx';
import Bell from '../features/notification/Bell.tsx';
import AccountMenu from '../features/identity/AccountMenu.tsx';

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

/** The frame around every page: a skip link, the header with the navigation, and the page. */
export default function Layout() {
  useTopOfNewPage();
  return (
    <div className="flex min-h-screen flex-col bg-neutral-950 text-neutral-100">
      <a
        href="#content"
        data-testid="W-SYSTEM-05.skip-to-content"
        className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:rounded focus:bg-neutral-100 focus:px-3 focus:py-2 focus:text-neutral-950"
      >
        Skip to content
      </a>
      <header className="border-b border-neutral-800">
        <nav
          aria-label="Main"
          data-testid="W-SYSTEM-05.header"
          className="mx-auto flex max-w-6xl items-center gap-6 px-4 py-3"
        >
          <Link
            to="/"
            aria-label="Solaris home"
            data-testid="W-SYSTEM-05.logo"
            className="text-lg font-bold tracking-tight"
          >
            Solaris
          </Link>
          {/* Feature owners add their top-level links here as their pages land. */}
          <Link
            to="/coming-soon"
            className="text-sm font-semibold whitespace-nowrap hover:text-neutral-300"
          >
            Coming soon
          </Link>
          <Link
            to="/twins"
            className="text-sm font-semibold whitespace-nowrap hover:text-neutral-300"
          >
            Film twins
          </Link>
          <Link
            to="/rooms"
            className="text-sm font-semibold whitespace-nowrap hover:text-neutral-300"
          >
            Rooms
          </Link>
          <SearchBox />
          <div className="ml-auto flex items-center gap-4">
            <Bell />
            <AccountMenu />
          </div>
        </nav>
      </header>
      {/* tabIndex -1: the skip link's target must take the focus, or the next Tab starts at the top again. */}
      <main
        id="content"
        tabIndex={-1}
        data-testid="W-SYSTEM-05.content"
        className="mx-auto flex w-full max-w-6xl flex-1 flex-col px-4 focus:outline-none"
      >
        <Outlet />
      </main>
    </div>
  );
}
