import { useEffect, useLayoutEffect } from 'react';
import { useLocation } from 'react-router';

interface Kept {
  path: string;
  state: unknown;
  scroll: number;
}

/** What each visited list showed, by history entry; gone with the tab. Only public data. */
const kept = new Map<string, Kept>();
const MAX_KEPT = 20;

/** For tests: every test starts without a history. */
export function forgetKept() {
  kept.clear();
}

/**
 * What the list at this history entry showed for `path` before the visitor opened a film, so Back
 * finds every loaded page and the old place. A new visit is a new entry and has none.
 */
export function useKept<T>(path: string): T | null {
  const { key } = useLocation();
  const entry = kept.get(key);
  return entry?.path === path ? (entry.state as T) : null;
}

/** Keeps `state` (`null`: nothing to keep yet) and the scroll position for `useKept`. */
export function useKeep(path: string, state: unknown) {
  const { key } = useLocation();

  useLayoutEffect(() => {
    const scroll = kept.get(key)?.scroll;
    if (scroll) window.scrollTo(0, scroll);
    const remember = () => {
      const entry = kept.get(key);
      if (entry) entry.scroll = window.scrollY;
    };
    window.addEventListener('scroll', remember, { passive: true });
    return () => window.removeEventListener('scroll', remember);
  }, [key]);

  useEffect(() => {
    if (state === null) return;
    const scroll = kept.get(key)?.scroll ?? 0;
    // Set again at the end, so the oldest entry is the first one.
    kept.delete(key);
    kept.set(key, { path, state, scroll });
    const oldest = kept.keys().next().value;
    if (kept.size > MAX_KEPT && oldest !== undefined) kept.delete(oldest);
  }, [key, path, state]);
}
