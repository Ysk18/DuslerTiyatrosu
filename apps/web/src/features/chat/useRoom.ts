import { roomsChanged } from '../../app/roomsUnread.ts';
import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useLive } from '../../api/live.ts';
import {
  type ChatFrame,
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
  /**
   * What came while the room was loading: applied, or read again, once it has loaded (#383).
   * `null` when it is not loading, also after a failed load: Try again reads everything anew.
   */
  const early = useRef<{ frames: ChatFrame[]; resync: boolean } | null>(null);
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

  const add = useCallback((message: Message) => {
    known.current.add(message.id);
    setMessages((current) => mergeMessages(current, [message]));
  }, []);

  const change = useCallback((id: string, update: (message: Message) => Message) => {
    setMessages((current) =>
      current.map((message) => (message.id === id ? update(message) : message)),
    );
  }, []);

  const apply = useCallback(
    (frame: ChatFrame) => {
      switch (frame.type) {
        case 'chat.message':
          add(frame.data);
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
    [me, add, change],
  );

  /**
   * Reads the room and its newest page again, for frames that may have been missed. After a
   * reconnect what is new is counted for "Back online, {n} new messages" (UI-178); a first
   * connection that opened while the room loaded is no such return.
   */
  const catchUp = useCallback(
    (reconnected: boolean) => {
      Promise.all([api<RoomDetails>(base), api<Message[]>(`${base}/messages`)])
        .then(([room, page]) => {
          setDetails(room);
          const fresh = oldestFirst(page).filter(
            (message) => !known.current.has(message.id) && message.author?.id !== me,
          );
          for (const message of page) known.current.add(message.id);
          setMessages((current) => mergeMessages(current, page));
          if (fresh.length > 0) {
            if (reconnected) setCaughtUp({ count: fresh.length, first: fresh[0].id });
            markRead();
          }
        })
        .catch((error: unknown) => {
          if (error instanceof ApiError && error.status === 404)
            setEnded((current) => current ?? 'removed');
        });
      loadMembers();
    },
    [base, me, markRead, loadMembers],
  );

  // Opening: the details first (a hidden or unknown room is Not found), then the newest page.
  useEffect(() => {
    let live = true;
    loaded.current = false;
    known.current = new Set();
    early.current = { frames: [], resync: false };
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
        const { frames, resync } = early.current ?? { frames: [], resync: false };
        early.current = null;
        for (const frame of frames) {
          // The page is newer than the frame of a message it already has.
          if (frame.type !== 'chat.message' || !known.current.has(frame.data.id)) apply(frame);
        }
        markRead();
        if (resync) catchUp(false);
      })
      .catch((error: unknown) => {
        if (!live) return;
        early.current = null;
        setLoad(error instanceof ApiError && error.status === 404 ? 'gone' : 'failed');
      });
    loadMembers();
    return () => {
      live = false;
    };
  }, [base, me, markRead, loadMembers, apply, catchUp, attempt]);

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

  useLive({
    frame: (raw) => {
      const frame = chatFrame(raw);
      if (!frame || frame.data.room !== roomId) return;
      if (!loaded.current) {
        if (!early.current) return;
        // Someone who left is already out of the loaded member count, or not: read it again.
        if (frame.type === 'chat.member_left' && frame.data.user !== me)
          early.current.resync = true;
        else early.current.frames.push(frame);
        return;
      }
      apply(frame);
      if (
        frame.type === 'chat.message' &&
        frame.data.author?.id !== me &&
        document.visibilityState !== 'hidden'
      )
        markRead();
    },
    // Frames may have been missed while the connection was closed.
    resync: () => {
      if (loaded.current) catchUp(true);
      else if (early.current) early.current.resync = true;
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
