import { roomsChanged } from '../../app/roomsUnread.ts';
import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useLive } from '../../api/live.ts';
import {
  chatFrame,
  HISTORY_PAGE,
  type Member,
  mergeMessages,
  type Message,
  oldestFirst,
  type RoomDetails,
  roomPath,
} from './data.ts';

/** Why this room can no longer be used from here (the composer is replaced). */
export type RoomEnd = 'removed' | 'left' | 'closed';

export type RoomLoad =
  | { status: 'loading' }
  | { status: 'gone' }
  | { status: 'failed'; retry: () => void }
  | { status: 'ready' };

/**
 * The state of one room or conversation: its details, members, timeline (oldest first) and
 * live changes. Opening marks it read, and so does every new message from someone else while
 * the page is shown.
 */
export function useRoom(roomId: string, me: string) {
  const [details, setDetails] = useState<RoomDetails | null>(null);
  const [load, setLoad] = useState<'loading' | 'gone' | 'failed' | 'ready'>('loading');
  const [messages, setMessages] = useState<Message[]>([]);
  const [members, setMembers] = useState<Member[] | null>(null);
  const [hasOlder, setHasOlder] = useState(false);
  const [loadingOlder, setLoadingOlder] = useState(false);
  const [ended, setEnded] = useState<RoomEnd | null>(null);
  const [caughtUp, setCaughtUp] = useState<{ count: number; first: string } | null>(null);
  const [attempt, setAttempt] = useState(0);
  const loaded = useRef(false);
  const known = useRef(new Set<string>());
  const base = roomPath(roomId);

  const markRead = useCallback(() => {
    api(`${base}/read`, { method: 'POST' })
      .then(roomsChanged)
      .catch(() => {});
  }, [base]);

  const loadMembers = useCallback(() => {
    api<Member[]>(`${base}/members`)
      .then(setMembers)
      .catch(() => {});
  }, [base]);

  // Opening: the details first (a hidden or unknown room is Not found), then the newest page.
  useEffect(() => {
    let live = true;
    loaded.current = false;
    known.current = new Set();
    Promise.all([api<RoomDetails>(base), api<Message[]>(`${base}/messages`)])
      .then(([room, page]) => {
        if (!live) return;
        const timeline = oldestFirst(page);
        setDetails(room);
        setMessages(timeline);
        setHasOlder(page.length >= HISTORY_PAGE);
        for (const message of timeline) known.current.add(message.id);
        setLoad('ready');
        loaded.current = true;
        markRead();
      })
      .catch((error: unknown) => {
        if (!live) return;
        setLoad(error instanceof ApiError && error.status === 404 ? 'gone' : 'failed');
      });
    loadMembers();
    return () => {
      live = false;
    };
  }, [base, me, markRead, loadMembers, attempt]);

  const loadOlder = useCallback(async () => {
    const oldest = messages[0];
    if (!oldest || loadingOlder || !hasOlder) return;
    setLoadingOlder(true);
    try {
      const page = await api<Message[]>(`${base}/messages?before=${encodeURIComponent(oldest.id)}`);
      for (const message of page) known.current.add(message.id);
      setMessages((current) => mergeMessages(current, page));
      setHasOlder(page.length >= HISTORY_PAGE);
    } catch {
      // The next scroll to the top tries again.
    } finally {
      setLoadingOlder(false);
    }
  }, [base, messages, loadingOlder, hasOlder]);

  const add = useCallback((message: Message) => {
    known.current.add(message.id);
    setMessages((current) => mergeMessages(current, [message]));
  }, []);

  const change = useCallback((id: string, update: (message: Message) => Message) => {
    setMessages((current) =>
      current.map((message) => (message.id === id ? update(message) : message)),
    );
  }, []);

  useLive({
    frame: (raw) => {
      const frame = chatFrame(raw);
      if (!frame || frame.data.room !== roomId || !loaded.current) return;
      switch (frame.type) {
        case 'chat.message':
          add(frame.data);
          if (frame.data.author?.id !== me && document.visibilityState !== 'hidden') markRead();
          break;
        case 'chat.message_deleted':
        case 'chat.message_removed':
          change(frame.data.id, (message) => ({
            ...message,
            kind: 'deleted',
            body: null,
            spoiler: null,
            removed: frame.type === 'chat.message_removed',
          }));
          break;
        case 'chat.spoiler_mark':
          change(frame.data.id, (message) => ({ ...message, spoiler_marked: frame.data.marked }));
          break;
        case 'chat.member_left':
          if (frame.data.user === me) {
            setEnded((current) => current ?? 'removed');
          } else {
            // The owner left: `owner` names who owns the room now (BG-CHAT-13).
            const owner = frame.data.owner ?? null;
            setMembers(
              (current) =>
                current
                  ?.filter((member) => member.user.id !== frame.data.user)
                  .map((member) =>
                    member.user.id === owner ? { ...member, role: 'owner' as const } : member,
                  ) ?? null,
            );
            setDetails(
              (current) =>
                current && {
                  ...current,
                  members: Math.max(1, current.members - 1),
                  role: owner === me ? 'owner' : current.role,
                },
            );
          }
          break;
        case 'chat.room_closed':
          setEnded('closed');
          break;
      }
    },
    // Frames may have been missed while the connection was closed: the newest page is loaded
    // again and what is new is counted for "Back online, {n} new messages" (UI-178).
    resync: () => {
      if (!loaded.current) return;
      Promise.all([api<RoomDetails>(base), api<Message[]>(`${base}/messages`)])
        .then(([room, page]) => {
          setDetails(room);
          const fresh = oldestFirst(page).filter(
            (message) => !known.current.has(message.id) && message.author?.id !== me,
          );
          for (const message of page) known.current.add(message.id);
          setMessages((current) => mergeMessages(current, page));
          if (fresh.length > 0) {
            setCaughtUp({ count: fresh.length, first: fresh[0].id });
            markRead();
          }
        })
        .catch((error: unknown) => {
          if (error instanceof ApiError && error.status === 404)
            setEnded((current) => current ?? 'removed');
        });
      loadMembers();
    },
  });

  const roles = useMemo(() => {
    const map = new Map<string, Schemas['RoomRole']>();
    for (const member of members ?? []) map.set(member.user.id, member.role);
    return map;
  }, [members]);

  const state: RoomLoad =
    load === 'failed'
      ? {
          status: 'failed',
          retry: () => {
            setLoad('loading');
            setAttempt((current) => current + 1);
          },
        }
      : { status: load };

  return {
    state,
    /** Opens the room again from the start (after joining it from its preview). */
    reload: () => {
      setLoad('loading');
      setAttempt((current) => current + 1);
    },
    details,
    setDetails,
    messages,
    members,
    setMembers,
    reloadMembers: loadMembers,
    roles,
    hasOlder,
    loadingOlder,
    loadOlder,
    add,
    change,
    ended,
    setEnded,
    caughtUp,
    clearCaughtUp: () => setCaughtUp(null),
  };
}
