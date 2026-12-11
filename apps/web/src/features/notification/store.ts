import { useSyncExternalStore } from 'react';
import { onSessionChange } from '../../api/session.ts';

/**
 * The unread counter, shared by the bell, its toast and the notifications page, so a read on
 * one shows on the others at once. `null` until the first answer.
 */
let unread: number | null = null;
const listeners = new Set<() => void>();

export function setUnread(next: number | ((current: number) => number)) {
  unread = Math.max(0, typeof next === 'function' ? next(unread ?? 0) : next);
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useUnread(): number | null {
  return useSyncExternalStore(subscribe, () => unread);
}

// Another user signing in on this tab starts from nothing.
onSessionChange(() => {
  unread = null;
  for (const listener of listeners) listener();
});
