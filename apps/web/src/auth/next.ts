/** Pages a login must never return to: going back there would loop or reuse a used link. */
const ENTRY_PAGES = ['/login', '/register', '/verify-email', '/forgot-password', '/reset-password'];

const PLACEHOLDER_ORIGIN = 'https://solaris.invalid';

/**
 * Where to go after logging in: `raw` (the `next` parameter) when it is a path on this site,
 * else `/`. Refuses other sites (`//host`, `/\host`, `https://…`), schemes (`javascript:`),
 * control characters and backslashes (browsers read `\` as `/`), and the entry pages.
 */
export function safeNext(raw: string | null): string {
  if (!raw || !raw.startsWith('/') || raw.startsWith('//')) return '/';
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u001f\u007f\\]/.test(raw)) return '/';
  let url: URL;
  try {
    url = new URL(raw, PLACEHOLDER_ORIGIN);
  } catch {
    return '/';
  }
  if (url.origin !== PLACEHOLDER_ORIGIN) return '/';
  // Dot segments can normalise to another host's path: "/..//evil.example" → "//evil.example".
  if (url.pathname.startsWith('//')) return '/';
  if (ENTRY_PAGES.some((page) => url.pathname === page || url.pathname.startsWith(`${page}/`))) {
    return '/';
  }
  return `${url.pathname}${url.search}${url.hash}`;
}

/** The Log in address that comes back to `next` afterwards (`/login` alone for home). */
export function loginPath(next: string): string {
  return withNext('/login', next);
}

/**
 * An entry page (Create account, Forgot password) that hands `next` on to Log in, so the way back
 * is not lost there (WID-005).
 */
export function withNext(page: string, next: string): string {
  const target = safeNext(next);
  return target === '/' ? page : `${page}?next=${encodeURIComponent(target)}`;
}
