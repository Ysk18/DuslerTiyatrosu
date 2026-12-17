import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { useLocation } from 'react-router';
import { api } from '../api/client.ts';
import { useLive } from '../api/live.ts';

const changed = new Set<() => void>();

/**
 * Tells the Rooms badge that the unread counts changed here (a room was just marked read), so
 * it reads them again now rather than at the next page change (RR-012).
 */
export function roomsChanged() {
  changed.forEach((listener) => listener());
}

/**
 * The Rooms badge of the shell: the sum of `unread` over `GET /api/rooms/mine` (muted rooms
 * left out), read when the
 * shell opens, after a page change, after `roomsChanged()` (a room was marked read) and, a
 * moment after, when a chat frame arrives or the connection catches up. `null` while unknown or
 * for guests.
 */
export function useRoomsUnread(signedIn: boolean): number | null {
  const [unread, setUnread] = useState<number | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const { pathname } = useLocation();

  const load = useCallback(() => {
    api<Schemas['MyRoomView'][]>('/api/rooms/mine')
      // Muted rooms stay out of the total (BG-CHAT-12).
      .then((rooms) =>
        setUnread(rooms.reduce((sum, room) => sum + (room.muted ? 0 : room.unread), 0)),
      )
      .catch(() => {});
  }, []);

  const soon = useCallback(() => {
    clearTimeout(timer.current);
    timer.current = setTimeout(load, 600);
  }, [load]);

  useEffect(() => {
    if (!signedIn) return;
    const first = setTimeout(load, 0);
    return () => {
      clearTimeout(first);
      clearTimeout(timer.current);
    };
  }, [signedIn, load, pathname]);

  useEffect(() => {
    if (!signedIn) return;
    changed.add(load);
    return () => {
      changed.delete(load);
    };
  }, [signedIn, load]);

  useLive({
    frame: (frame) => {
      if (signedIn && frame.type.startsWith('chat.')) soon();
    },
    resync: () => {
      if (signedIn) soon();
    },
  });

  return signedIn ? unread : null;
}
