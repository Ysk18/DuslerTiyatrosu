import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import { useNavigate } from 'react-router';

/**
 * Back: to the previous page in the app, or Home when this is the first page of the tab. The
 * router numbers the entries of a tab from 0; `location.key` cannot tell, because a redirect (to
 * Log in and back) gives the first page a new key.
 */
export function useGoBack(): () => void {
  const navigate = useNavigate();
  return () => {
    const entry = window.history.state as { idx?: number | null } | null;
    void ((entry?.idx ?? 0) > 0 ? navigate(-1) : navigate('/'));
  };
}

/**
 * True while the media query matches, updated when it changes. Without `matchMedia` (old
 * browsers) it answers as a wide laptop screen with a mouse: `min-width` queries match.
 */
export function useMediaQuery(query: string): boolean {
  return useSyncExternalStore(
    (onChange) => {
      if (typeof globalThis.matchMedia !== 'function') return () => {};
      const list = globalThis.matchMedia(query);
      list.addEventListener?.('change', onChange);
      return () => list.removeEventListener?.('change', onChange);
    },
    () => matches(query),
    () => matches(query),
  );
}

function matches(query: string): boolean {
  if (typeof globalThis.matchMedia !== 'function') return query.includes('min-width');
  return globalThis.matchMedia(query).matches;
}

/**
 * The layout of the web app by window width (design/tokens breakpoints, C-WEB-SHELL):
 * - `phone`: under 768 px, app bar + bottom nav, sheets instead of dialogs;
 * - `tablet`: 768–1023 px, app bar + bottom nav, dialogs;
 * - `compact`: 1024–1279 px, collapsed 72 px sidebar;
 * - `wide`: 1280 px and more, open 232 px sidebar.
 */
export type Layout = 'phone' | 'tablet' | 'compact' | 'wide';

/**
 * Runs `retry` when the browser is back online while `failed`: a section that could not load
 * offline loads again by itself, as the offline banner promises (RR-036).
 * Layout effects: `online` comes once, so the page must listen before its error can be seen. It does
 * not look at `navigator.onLine`, which is also true when the server fails: that would retry forever.
 */
export function useRetryWhenOnline(failed: boolean, retry: () => void) {
  const latest = useRef(retry);
  useLayoutEffect(() => {
    latest.current = retry;
  });
  useLayoutEffect(() => {
    if (!failed) return;
    const online = () => latest.current();
    window.addEventListener('online', online);
    return () => window.removeEventListener('online', online);
  }, [failed]);
}

/**
 * For a control that is replaced by what it shows (a veil): give the returned ref to the new
 * content (with `tabIndex={-1}`) and call `take()` as the control is pressed; the content then
 * gets the focus instead of the page's top (WPR-046).
 */
export function useFocusOnReveal<T extends HTMLElement>(shown: boolean) {
  const content = useRef<T>(null);
  const taken = useRef(false);
  useEffect(() => {
    if (shown && taken.current) content.current?.focus({ preventScroll: true });
  }, [shown]);
  const take = useCallback(() => {
    taken.current = true;
  }, []);
  return [content, take] as const;
}

export function useLayout(): Layout {
  const tablet = useMediaQuery('(min-width: 768px)');
  const laptop = useMediaQuery('(min-width: 1024px)');
  const wide = useMediaQuery('(min-width: 1280px)');
  return wide ? 'wide' : laptop ? 'compact' : tablet ? 'tablet' : 'phone';
}

/** True when the user asked the system for less motion (design/tokens: motion.reduced). */
export function useReducedMotion(): boolean {
  return useMediaQuery('(prefers-reduced-motion: reduce)');
}

/**
 * A countdown in whole seconds (rate limits, the resend cooldown): `remaining` is 0 when there
 * is nothing to wait for; `start(seconds)` starts or restarts it.
 */
export function useCountdown(initialSeconds = 0): [remaining: number, start: (s: number) => void] {
  const [until, setUntil] = useState(() =>
    initialSeconds > 0 ? Date.now() + initialSeconds * 1000 : 0,
  );
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    if (until <= Date.now()) return;
    const timer = setInterval(() => {
      const at = Date.now();
      setNow(at);
      if (at >= until) clearInterval(timer);
    }, 250);
    return () => clearInterval(timer);
  }, [until]);

  const start = (seconds: number) => {
    const at = Date.now();
    setNow(at);
    setUntil(at + seconds * 1000);
  };
  return [Math.max(0, Math.ceil((until - now) / 1000)), start];
}

/**
 * Whole seconds left until `until` (a `Date.now()` time, or nothing), ticking while it runs; 0
 * once it has passed.
 */
export function useSecondsUntil(until: number | null | undefined): number {
  const [now, setNow] = useState(() => Date.now());
  const target = until ?? 0;

  useEffect(() => {
    const tick = () => setNow(Date.now());
    const first = setTimeout(tick, 0);
    if (target <= Date.now()) return () => clearTimeout(first);
    const timer = setInterval(() => {
      tick();
      if (Date.now() >= target) clearInterval(timer);
    }, 250);
    return () => {
      clearTimeout(first);
      clearInterval(timer);
    };
  }, [target]);

  return Math.max(0, Math.ceil((target - now) / 1000));
}

/** Seconds as `m:ss` ("Try again in 0:42"; design/copy.md, rate limit). */
export function formatWait(seconds: number): string {
  const whole = Math.max(0, Math.ceil(seconds));
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}
