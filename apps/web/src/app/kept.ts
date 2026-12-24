import { createContext, useCallback, useContext, useLayoutEffect } from 'react';
import { useLocation } from 'react-router';

/**
 * What the pages of the browser's history showed, by the key of their history entry: Back finds
 * the entry again, a new visit to the same address does not. In memory only, for one app.
 */
export type KeptPages = Map<string, Map<string, unknown>>;

/** Provided at the root by `Page`. */
export const KeptPagesContext = createContext<KeptPages>(new Map());

/** The oldest entries are dropped: a filter changed in the address makes a new one every time. */
const MAX_ENTRIES = 30;

/**
 * Keeps values with the current history entry, so a page opened again with Back can show at once
 * what it showed. `read` gives what was kept under `slot`, or `undefined`.
 */
export function useKept() {
  const pages = useContext(KeptPagesContext);
  const { key } = useLocation();
  const read = useCallback(
    <T>(slot: string) => pages.get(key)?.get(slot) as T | undefined,
    [pages, key],
  );
  const keep = useCallback(
    (slot: string, value: unknown) => {
      const entry = pages.get(key) ?? new Map<string, unknown>();
      entry.set(slot, value);
      // Last in the map: the most recently used entry.
      pages.delete(key);
      pages.set(key, entry);
      for (const oldest of pages.keys()) {
        if (pages.size <= MAX_ENTRIES) break;
        pages.delete(oldest);
      }
    },
    [pages, key],
  );
  return { read, keep };
}

/**
 * Returns to the scroll position the page was left at when it is opened again with Back or
 * Forward. The page must draw its full height at once, from what it kept with `useKept`.
 */
export function useKeptPlace() {
  const { read, keep } = useKept();
  useLayoutEffect(() => {
    const top = read<number>('place');
    if (top !== undefined) window.scrollTo(0, top);
    const remember = () => keep('place', window.scrollY);
    window.addEventListener('scroll', remember, { passive: true });
    return () => window.removeEventListener('scroll', remember);
  }, [read, keep]);
}
