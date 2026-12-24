import { useSyncExternalStore } from 'react';

/**
 * What kind of screen the admin area is on (W-SYSTEM-04; desktop only, Emre's decision as a UX
 * gate: the server's role check is the real protection). Phones and tablets count alike: a
 * touch screen without hover. A desktop window under 1024 px is `too-narrow`.
 */
export type ScreenClass = 'phone-or-tablet' | 'too-narrow' | 'desktop';

const TOUCH = '(hover: none) and (pointer: coarse)';
const WIDE = '(min-width: 1024px)';

function media(query: string): MediaQueryList | null {
  return typeof globalThis.matchMedia === 'function' ? globalThis.matchMedia(query) : null;
}

function current(): ScreenClass {
  if (media(TOUCH)?.matches) return 'phone-or-tablet';
  const wide = media(WIDE);
  if (wide && !wide.matches) return 'too-narrow';
  return 'desktop';
}

function subscribe(onChange: () => void) {
  const lists = [media(TOUCH), media(WIDE)].filter((list) => list !== null);
  for (const list of lists) list.addEventListener('change', onChange);
  return () => {
    for (const list of lists) list.removeEventListener('change', onChange);
  };
}

/** The screen class, updated when the window is resized across 1024 px. */
export function useScreenClass(): ScreenClass {
  return useSyncExternalStore(subscribe, current, () => 'desktop');
}
