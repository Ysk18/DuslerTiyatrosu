/**
 * The latest searches of this browser, newest first (W-SEARCH-01). They are kept per account
 * (`owner`, or `guest`), so the next person to log in on a shared computer does not see them.
 */
const KEPT = 5;

const keyOf = (owner: string | undefined) => `solaris:recent-searches:${owner ?? 'guest'}`;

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
