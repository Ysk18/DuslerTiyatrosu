import { roomsChanged } from '../../app/roomsUnread.ts';
import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { liveStatus, useLive } from '../../api/live.ts';
import {
  canModerate,
  type ChatFrame,
  chatFrame,
  compareMessages,
  HISTORY_PAGE,
  type Member,
  mergeMessages,
  type Message,
  oldestFirst,
  type RoomDetails,
  roomPath,
  useDebounced,
  useReturnToPage,
} from './data.ts';
import { applyFrame, withoutBlocked } from './timeline.ts';

/** Why this room can no longer be used from here (the composer is replaced). */
export type RoomEnd = 'removed' | 'left' | 'closed';

export type RoomLoad =
  | { status: 'loading' }
  | { status: 'gone' }
  | { status: 'failed'; retry: () => void }
  | { status: 'ready' };

const NOTHING_MISSED = { count: 0, first: null, back: false };

/**
 * The state of one room or conversation: its details, members, timeline (oldest first) and
 * live changes. Opening marks it read, and so does every new message from someone else while
 * the page is shown.
 *
 * `chat.room_changed` says that somebody joined, that a role or the name changed (#466). No frame
 * says that a member blocked me. So the room is also read again whenever something shows it may
 * be old: a reconnect, coming back to the page, a member who leaves, a message by somebody who is
 * not in the member list.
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
  /**
   * What changed the timeline since the room opened. An answer that was on its way meanwhile may
   * be older, so what came after its request is applied to it again.
   */
  const log = useRef<ChatFrame[]>([]);
  /** The newest reread: the answer of an older one is dropped. */
  const rereading = useRef(0);
  /**
   * What was read while the connection was away, for "Back online" (UI-178), and whether it is
   * back since. Kept until a read has answered: coming back to the page may read the messages
   * before the connection returns, or overtake the read of the reconnect.
   */
  const away = useRef<{ count: number; first: string | null; back: boolean }>(NOTHING_MISSED);
  /** A message came that nobody saw, because the page was hidden: read on the return. */
  const unseen = useRef(false);
  /** The state as the last render showed it, for answers and frames. */
  const now = useRef({ details, messages, members });
  useEffect(() => {
    now.current = { details, messages, members };
  });
  const base = roomPath(roomId);

  const markRead = useCallback(() => {
    unseen.current = false;
    api(`${base}/read`, { method: 'POST' })
      .then(roomsChanged)
      .catch(() => {
        // The next return to the page tries again.
        unseen.current = true;
      });
  }, [base]);

  /** Something new is in the timeline: read now, or on the return while the page is hidden. */
  const arrived = useCallback(() => {
    if (document.visibilityState === 'hidden') unseen.current = true;
    else markRead();
  }, [markRead]);

  const loadMembers = useCallback(() => {
    api<Member[]>(`${base}/members`)
      .then(setMembers)
      .catch(() => {});
  }, [base]);

  /**
   * The room answers Not found. A group room was left or lost; a private conversation is simply
   * gone, the same as after a reload, whatever the reason (a block is never told, FR-02.6).
   */
  const lost = useCallback(() => {
    if (now.current.details?.kind === 'direct') {
      loaded.current = false;
      setMessages([]);
      setLoad('gone');
    } else setEnded((current) => current ?? 'removed');
  }, []);

  /** A change of the timeline: a frame, or what this reader just did. */
  const change = useCallback((frame: ChatFrame) => {
    log.current.push(frame);
    if (frame.type === 'chat.message') known.current.add(frame.data.id);
    setMessages((current) => applyFrame(current, frame));
  }, []);

  /**
   * Reads the room, its members and the loaded part of the timeline again. What the server no
   * longer sends goes: after a block neither side keeps the other's messages (SEC-CHAT-08).
   * What is new since the connection was lost is counted for "Back online, {n} new messages".
   */
  const reread = useCallback(async () => {
    const turn = ++rereading.current;
    const from = log.current.length;
    const oldest = now.current.messages[0];
    loadMembers();
    try {
      const [room, newest] = await Promise.all([
        api<RoomDetails>(base),
        api<Message[]>(`${base}/messages`),
      ]);
      const read = [...newest];
      let more = newest.length >= HISTORY_PAGE;
      while (more && oldest && compareMessages(read[read.length - 1], oldest) > 0) {
        const before = encodeURIComponent(read[read.length - 1].id);
        const page = await api<Message[]>(`${base}/messages?before=${before}`);
        read.push(...page);
        more = page.length >= HISTORY_PAGE;
      }
      if (turn !== rereading.current || !loaded.current) return;
      // Not above what was on screen: the reader keeps their place.
      const kept = oldest ? read.filter((message) => compareMessages(message, oldest) >= 0) : read;
      const fresh = oldestFirst(kept).filter(
        (message) => !known.current.has(message.id) && message.author?.id !== me,
      );
      for (const message of kept) known.current.add(message.id);
      const later = log.current.slice(from);
      setDetails(room);
      setMessages((current) => {
        // Older pages that came meanwhile are as new as this answer.
        const older = oldest
          ? current.filter((message) => compareMessages(message, oldest) < 0)
          : [];
        return later.reduce(applyFrame, mergeMessages(older, kept));
      });
      setHasOlder(more || kept.length < read.length);
      const { back } = away.current;
      if (back || liveStatus() !== 'open') {
        const count = away.current.count + fresh.length;
        const first = away.current.first ?? fresh[0]?.id ?? null;
        if (back && first) setCaughtUp({ count, first });
        away.current = back ? NOTHING_MISSED : { count, first, back };
      }
      if (fresh.length > 0 || unseen.current) arrived();
    } catch (error) {
      if (turn !== rereading.current || !loaded.current) return;
      if (error instanceof ApiError && error.status === 404) lost();
    }
  }, [base, me, arrived, loadMembers, lost]);

  /** Reads only the details and the members again; a new role also changes what I may read. */
  const refresh = useCallback(() => {
    if (!loaded.current) return;
    loadMembers();
    api<RoomDetails>(base)
      .then((room) => {
        const role = now.current.details?.role;
        setDetails(room);
        if (role && role !== room.role) void reread();
      })
      .catch((error: unknown) => {
        if (loaded.current && error instanceof ApiError && error.status === 404) lost();
      });
  }, [base, loadMembers, lost, reread]);
  const refreshSoon = useDebounced(refresh, 100);
  const rereadSoon = useDebounced(reread, 100);

  const apply = useCallback(
    (frame: ChatFrame) => {
      switch (frame.type) {
        case 'chat.member_left':
          if (frame.data.user === me) {
            lost();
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
            if (owner === me) setDetails((current) => current && { ...current, role: 'owner' });
            // Who joined before was never told, so the new count comes from the server.
            refreshSoon();
          }
          break;
        case 'chat.room_closed':
          if (now.current.details?.kind === 'direct') lost();
          else setEnded('closed');
          break;
        case 'chat.room_changed':
          // Somebody joined, a role changed, or the room got a new name or description (#466),
          // or a block hides messages (SEC-CHAT-16): the frame does not say which, so the
          // messages are read again too.
          refreshSoon();
          rereadSoon();
          break;
        default:
          change(frame);
      }
      if (frame.type === 'chat.message') {
        // Written by somebody who joined after the members were read.
        const author = frame.data.author?.id;
        const { members: listed } = now.current;
        if (author && listed && !listed.some((member) => member.user.id === author)) refreshSoon();
      }
    },
    [me, change, lost, refreshSoon, rereadSoon],
  );

  // Opening: the details first (a hidden or unknown room is Not found), then the newest page.
  useEffect(() => {
    let live = true;
    loaded.current = false;
    known.current = new Set();
    log.current = [];
    away.current = NOTHING_MISSED;
    unseen.current = false;
    rereading.current += 1;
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
        // A first connection that opened while the room loaded is no return: no banner.
        if (resync) void reread();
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
  }, [base, me, markRead, loadMembers, apply, reread, attempt]);

  const loadOlder = useCallback(async () => {
    const oldest = messages[0];
    if (!oldest || loadingOlder || !hasOlder) return;
    setLoadingOlder(true);
    const from = log.current.length;
    const turn = rereading.current;
    try {
      const page = await api<Message[]>(`${base}/messages?before=${encodeURIComponent(oldest.id)}`);
      // The room is being read again (a block?): this page may show what must not be seen now.
      if (turn !== rereading.current) return;
      for (const message of page) known.current.add(message.id);
      const changed = log.current.slice(from).filter((frame) => frame.type !== 'chat.message');
      setMessages((current) => changed.reduce(applyFrame, mergeMessages(current, page)));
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
      if (frame.type === 'chat.message' && frame.data.author?.id !== me) arrived();
    },
    // Frames may have been missed while the connection was closed.
    resync: () => {
      if (loaded.current) {
        away.current = { ...away.current, back: true };
        void reread();
      } else if (early.current) early.current.resync = true;
    },
  });

  // Coming back to the page: what changed without a frame (a block, a new name) shows now.
  useReturnToPage(() => {
    if (!loaded.current || ended !== null) return;
    if (unseen.current) markRead();
    void reread();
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
    refresh,
    lost,
    roles,
    hasOlder,
    loadingOlder,
    loadOlder,
    change,
    /** I blocked `user`: what they wrote goes at once, then the server says what I may read. */
    blocked: (user: string) => {
      const staff = details !== null && canModerate(details.role);
      setMessages((current) => withoutBlocked(current, user, staff));
      void reread();
    },
    ended,
    setEnded,
    caughtUp,
    clearCaughtUp: () => setCaughtUp(null),
  };
}
