import { createContext, useContext, useEffect } from 'react';

/** The trail after "Admin" in the staff area's top bar (`['Users', '@mertkaya']`). */
export const CrumbsContext = createContext<(crumbs: string[]) => void>(() => {});

/**
 * Sets the page's breadcrumb trail while it is shown. The trail is set in an effect, so it
 * appears one render after the page: a test reads it with `waitFor`, not at once (#198).
 */
export function useCrumbs(...crumbs: string[]) {
  const set = useContext(CrumbsContext);
  const key = crumbs.filter(Boolean).join('\u0000');
  useEffect(() => {
    set(key ? key.split('\u0000') : []);
    return () => set([]);
  }, [set, key]);
}
