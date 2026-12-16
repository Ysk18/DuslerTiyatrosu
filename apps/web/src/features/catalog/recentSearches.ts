import { getSession, onSessionChange } from '../../api/session.ts';

/**
 * The latest searches of this browser, newest first (W-SEARCH-01). They are kept per account
 * (`owner`, or `guest`), so the next person to log in on a shared computer does not see them, and an
 * account's searches are removed when its session ends.
 */
const KEPT = 5;

const PREFIX = 'solaris:recent-searches:';
const GUEST = 'guest';
const keyOf = (owner: string | undefined) => `${PREFIX}${owner ?? GUEST}`;

export function recentSearches(owner: string | undefined): string[] {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(keyOf(owner)) ?? '[]');
    return Array.isArray(stored)
      ? stored.filter((text): text is string => typeof text === 'string').slice(0, KEPT)
      : [];
  } catch {
    // Storage is off or holds something else.
    return [];
  }
}

function save(owner: string | undefined, searches: string[]) {
  try {
    if (searches.length === 0) localStorage.removeItem(keyOf(owner));
    else localStorage.setItem(keyOf(owner), JSON.stringify(searches.slice(0, KEPT)));
  } catch {
    // The search itself works without them.
  }
}

export function rememberSearch(owner: string | undefined, text: string) {
  save(owner, [text, ...recentSearches(owner).filter((other) => other !== text)]);
}

export function forgetSearch(owner: string | undefined, text: string) {
  save(
    owner,
    recentSearches(owner).filter((other) => other !== text),
  );
}

// Every account's searches, so those of a session that ended while the app was closed go too.
onSessionChange(() => {
  const { status } = getSession();
  if (status !== 'anonymous' && status !== 'suspended') return;
  try {
    for (const key of Object.keys(localStorage)) {
      if (key.startsWith(PREFIX) && key !== keyOf(undefined)) localStorage.removeItem(key);
    }
  } catch {
    // Storage is off: there is nothing to remove.
  }
});
