import { useEffect, useSyncExternalStore } from 'react';
import { api } from '../../api/client.ts';
import { useLive } from '../../api/live.ts';
import { getSession, onSessionChange } from '../../api/session.ts';
import { chatFrame, type MyRoom, useDebounced } from './data.ts';

const RELOAD_MS = 500;

/** Unread messages in all rooms and conversations, for the badge on Rooms in the shell. */
let unread = 0;
const listeners = new Set<() => void>();

function set(next: number) {
  unread = next;
  for (const listener of listeners) listener();
}

/** The Rooms page passes every list it loads, so a room read there leaves the badge at once. */
export function countUnread(rooms: MyRoom[]) {
  set(rooms.reduce((sum, room) => sum + room.unread, 0));
}

function load() {
  // Best effort: on a failure the badge keeps its last number.
  api<MyRoom[]>('/api/rooms/mine')
    .then(countUnread)
    .catch(() => {});
}

/** The count, kept fresh by live messages. Used once, by the shell of a signed-in user. */
export function useUnreadRooms(): number {
  useEffect(load, []);
  const loadSoon = useDebounced(load, RELOAD_MS);
  useLive({
    frame: (frame) => {
      if (chatFrame(frame)) loadSoon();
    },
    resync: loadSoon,
  });
  return useSyncExternalStore(subscribe, () => unread);
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

// Another user signing in on this tab starts from nothing; a refreshed token or a changed account
// (`setUser`) keeps the count.
let owner: string | undefined;
onSessionChange(() => {
  const session = getSession();
  const id = session.status === 'authenticated' ? session.user?.id : undefined;
  if (id === owner) return;
  owner = id;
  set(0);
});
