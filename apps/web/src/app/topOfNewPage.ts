import { useLayoutEffect, useRef } from 'react';
import { useLocation, useNavigationType } from 'react-router';
import { useLayout } from '../design/index.ts';
import { fadeInPage } from '../design/motion.ts';

/**
 * Starts every newly opened page at its top; a single-page app would keep the last page's place.
 * Back and Forward, a filter in the address and a link to a part of a page keep theirs, and so
 * does a detail that opens beside its list. Every page that takes another's place fades in.
 */
export function useTopOfNewPage() {
  const { pathname, hash } = useLocation();
  const back = useNavigationType() === 'POP';
  const page = pageOf(pathname, useLayout() === 'wide');
  const shown = useRef({ pathname, page });
  useLayoutEffect(() => {
    const before = shown.current;
    shown.current = { pathname, page };
    // The same address on a window that changed its width is not a new page.
    if (before.pathname === pathname || before.page === page) return;
    if (!back && hash === '') window.scrollTo(0, 0);
    fadeInPage();
  }, [pathname, page, hash, back]);
}

/**
 * The page an address shows: its list for a detail that opens beside it. A verification
 * application (W-ADMIN-08) always does; a twin (W-TWINS-02) only on a wide window, and takes the
 * list's place on a narrower one.
 */
function pageOf(pathname: string, wide: boolean): string {
  if (/^\/admin\/verification\/[^/]+$/.test(pathname)) return '/admin/verification';
  if (wide && /^\/twins\/[^/]+$/.test(pathname)) return '/twins';
  return pathname;
}
