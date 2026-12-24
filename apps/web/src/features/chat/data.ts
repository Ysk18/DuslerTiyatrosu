import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import type { LiveFrame } from '../../api/live.ts';
import { paths } from '../../app/paths.ts';

export type MyRoom = Schemas['MyRoomView'];
export type RoomDetails = Schemas['RoomDetails'];
export type RoomKind = Schemas['RoomKind'];
export type RoomRole = Schemas['RoomRole'];
export type ChatUser = Schemas['ChatUser'];
export type Message = Schemas['MessageView'];
export type PublicRoom = Schemas['PublicRoomView'];
export type Reply = Schemas['ReplyView'];

/** Limits of the chat backend (`crates/chat/src/domain.rs`), so forms stop where the API does. */
export const MESSAGE_MAX = 2000;
export const ROOM_NAME_MIN = 3;
export const ROOM_NAME_MAX = 50;
export const ROOM_DESCRIPTION_MAX = 300;
export const SEARCH_MAX = 100;
export const PUBLIC_ROOMS_PAGE = 20;
export const HISTORY_PAGE = 50;

export type Loaded<T> =
  { status: 'loading' } | { status: 'ready'; data: T } | { status: 'failed'; error: ApiError };

/**
 * GETs `path` (nothing while it is `null`), and again after `reload()`. A reload keeps the
 * current data on screen until the new answer arrives; a cancelled request is ignored.
 */
export function useApiData<T>(path: string | null): [Loaded<T>, () => void] {
  const [state, setState] = useState<{ path: string | null; loaded: Loaded<T> }>({
    path,
    loaded: { status: 'loading' },
  });
  const [version, setVersion] = useState(0);

  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ path, loaded: { status: 'ready', data } }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        const failure = error instanceof ApiError ? error : new ApiError(0, 'unknown', '');
        setState({ path, loaded: { status: 'failed', error: failure } });
      });
    return () => controller.abort();
  }, [path, version]);

  const reload = useCallback(() => setVersion((current) => current + 1), []);
  // An answer for another path is never shown for this one.
  const loaded: Loaded<T> = state.path === path ? state.loaded : { status: 'loading' };
  return [loaded, reload];
}

/** Chat's live frames (design D17 of the chat backend); `data` types come from the contract. */
export type ChatFrame =
  | { type: 'chat.message'; data: Message }
  | { type: 'chat.message_deleted' | 'chat.message_removed'; data: Schemas['MessageGoneFrame'] }
  | { type: 'chat.spoiler_mark'; data: Schemas['SpoilerMarkFrame'] }
  | { type: 'chat.member_left'; data: Schemas['MemberLeftFrame'] }
  | { type: 'chat.room_closed'; data: Schemas['RoomClosedFrame'] }
  | { type: 'chat.room_changed'; data: Schemas['RoomChangedFrame'] };

const CHAT_FRAMES = new Set<string>([
  'chat.message',
  'chat.message_deleted',
  'chat.message_removed',
  'chat.spoiler_mark',
  'chat.member_left',
  'chat.room_closed',
  'chat.room_changed',
]);

/** `frame` as a chat frame, or `null` for another area's frame or one without a room. */
export function chatFrame(frame: LiveFrame): ChatFrame | null {
  if (!CHAT_FRAMES.has(frame.type)) return null;
  const data = frame.data as { room?: unknown } | null;
  if (typeof data !== 'object' || data === null || typeof data.room !== 'string') return null;
  return frame as ChatFrame;
}

/** Calls the latest `run` once, `ms` after the last of several calls close together. */
export function useDebounced(run: () => void, ms: number): () => void {
  const latest = useRef(run);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => {
    latest.current = run;
  });
  useEffect(() => () => clearTimeout(timer.current), []);
  return useCallback(() => {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => latest.current(), ms);
  }, [ms]);
}

/** Calls the latest `run` when the reader comes back: the tab is shown or the window focused. */
export function useReturnToPage(run: () => void) {
  const soon = useDebounced(run, 50);
  useEffect(() => {
    const onReturn = () => {
      if (document.visibilityState !== 'hidden') soon();
    };
    window.addEventListener('focus', onReturn);
    document.addEventListener('visibilitychange', onReturn);
    return () => {
      window.removeEventListener('focus', onReturn);
      document.removeEventListener('visibilitychange', onReturn);
    };
  }, [soon]);
}

/**
 * The API path of a room. The id comes from the address, and React Router decodes `%2F`, so it
 * is encoded to stay one path segment (`/rooms/..%2Fauth%2Fme` must not reach `/api/auth/me`).
 */
export function roomPath(roomId: string, rest = ''): string {
  return `/api/rooms/${encodeURIComponent(roomId)}${rest}`;
}

export function kindLabel(kind: RoomKind): string {
  switch (kind) {
    case 'public':
      return 'Public room';
    case 'private':
      return 'Private room';
    case 'direct':
      return 'Private conversation';
  }
}

/**
 * The address of a chat user's profile photo, or `null` to show initials (BG-CHAT-01): the
 * server leaves `photo_version` out when there is none or the viewer may not see it.
 */
export function photoOf(user: { username: string; photo_version?: string | null } | null) {
  if (!user?.photo_version) return null;
  return `/api/profiles/${encodeURIComponent(user.username)}/photo?v=${encodeURIComponent(user.photo_version)}`;
}

/** A room's name, or the other user's for a private conversation. */
export function roomName(room: { name?: string | null; other?: ChatUser | null }): string {
  return room.name ?? room.other?.username ?? 'Private conversation';
}

/** The text for an `ApiError` in a form: the server's message, or how long to wait. */
export function errorText(error: unknown): string {
  if (!(error instanceof ApiError)) return "Couldn't save. Try again.";
  if (error.status === 429) {
    const seconds = error.retryAfterSeconds ?? 60;
    const m = Math.floor(seconds / 60);
    const s = String(seconds % 60).padStart(2, '0');
    return `Too many tries. Try again in ${m}:${s}.`;
  }
  return error.message;
}

/**
 * Opens the private conversation with a match ("Message", FR-11.12): the existing one or a new
 * one, the same room from either side. Resolves to the page that shows it.
 */
export async function openConversation(userId: string): Promise<string> {
  const opened = await api<Schemas['OpenedConversationView']>('/api/conversations', {
    method: 'POST',
    body: { user_id: userId } satisfies Schemas['OpenConversationRequest'],
  });
  return paths.room(opened.room);
}

/** The text when "Message" fails: the match is gone or hidden, or one of you has 200 conversations. */
export function conversationErrorText(error: unknown): string {
  if (error instanceof ApiError && error.code === 'not_found') {
    return "This person isn't available.";
  }
  if (error instanceof ApiError && error.code === 'conflict') return error.message;
  return 'Something went wrong. Please try again in a moment.';
}

/** The text when joining a room fails with `409` (full room, 100-room limit) or else. */
export function joinErrorText(error: unknown): string {
  if (error instanceof ApiError && error.status === 409 && error.message === 'room is full') {
    return ROOM_FULL;
  }
  return errorText(error);
}

/** The member limit of a room (FR-11.4). */
export const ROOM_LIMIT = 100;
export const ROOM_FULL = 'This room is full (100 / 100).';
export const INVALID_CODE = 'Invalid invite code. Check it with the person who sent it.';
/** Composer counter from here on (frame W-CHAT-07.spoiler-tag-and-near-the-limit). */
export const COUNTER_FROM = 1800;
export const INVITE_CODE_LENGTH = 8;

/** What an invite code looks like: never `0`, `O`, `1` or `I` (chat's `INVITE_ALPHABET`). */
export const INVITE_CODE = /^[A-HJ-NP-Z2-9]{8}$/i;

export type Me = Schemas['Me'];
export type Invite = Schemas['Invite'];
export type Member = Schemas['MemberView'];

const pad = (n: number) => String(n).padStart(2, '0');

/** "22:02": 24-hour time in the device's zone (UI-095). */
export function clockTime(iso: string): string {
  const date = new Date(iso);
  return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

const DAYS = ['SUN', 'MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

function sameDay(a: Date, b: Date) {
  return (
    a.getFullYear() === b.getFullYear() &&
    a.getMonth() === b.getMonth() &&
    a.getDate() === b.getDate()
  );
}

/** The day separator of the timeline: "Today", "Yesterday" or "Sat 14 Nov" (shown in capitals). */
export function dayLabel(iso: string, now = new Date()): string {
  const date = new Date(iso);
  if (sameDay(date, now)) return 'Today';
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (sameDay(date, yesterday)) return 'Yesterday';
  const day = DAYS[date.getDay()];
  return `${day.charAt(0)}${day.slice(1).toLowerCase()} ${date.getDate()} ${MONTHS[date.getMonth()]}`;
}

/** The local calendar day of `iso`, to group messages under one separator. */
export function dayKey(iso: string): string {
  const date = new Date(iso);
  return `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`;
}

/** "3 Nov" (and the year when it is not this year). */
export function shortDate(iso: string, now = new Date()): string {
  const date = new Date(iso);
  const base = `${date.getDate()} ${MONTHS[date.getMonth()]}`;
  return date.getFullYear() === now.getFullYear() ? base : `${base} ${date.getFullYear()}`;
}

/**
 * The time of a room's last message in the list (frames W-CHAT-07, M-CHAT-01): "21:02" today,
 * "Yesterday", the day within the week ("Mon"), else "3 Nov".
 */
export function listTime(iso: string, now = new Date()): string {
  const date = new Date(iso);
  if (sameDay(date, now)) return clockTime(iso);
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (sameDay(date, yesterday)) return 'Yesterday';
  const weekAgo = new Date(now);
  weekAgo.setDate(now.getDate() - 6);
  weekAgo.setHours(0, 0, 0, 0);
  if (date >= weekAgo && date <= now) {
    const day = DAYS[date.getDay()];
    return `${day.charAt(0)}${day.slice(1).toLowerCase()}`;
  }
  return shortDate(iso, now);
}

/** The unread messages of `rooms` that count in a total: muted rooms stay out (BG-CHAT-12). */
export function countedUnread(rooms: { unread: number; muted?: boolean }[]): number {
  return rooms.reduce((sum, room) => sum + (room.muted ? 0 : room.unread), 0);
}

/** Mutes or unmutes the caller's counters of a room (BG-CHAT-12). */
export function setRoomMuted(roomId: string, muted: boolean): Promise<unknown> {
  return api(roomPath(roomId, '/mute'), { method: muted ? 'PUT' : 'DELETE' });
}

/** "Fri 20 Nov, 22:10": an invite's end, with the day name (copy.md dates for events). */
export function longDate(iso: string): string {
  const date = new Date(iso);
  const day = DAYS[date.getDay()];
  return `${day.charAt(0)}${day.slice(1).toLowerCase()} ${date.getDate()} ${MONTHS[date.getMonth()]}, ${clockTime(iso)}`;
}

/** Whole days an invite is still valid, rounded up ("Codes last 7 days": a new one says 7; UI-152). */
export function daysLeft(expiresAt: string, now = Date.now()): number {
  const left = new Date(expiresAt).getTime() - now;
  return Math.max(0, Math.ceil(left / 86_400_000));
}

/** "Valid for 7 more days" / "Valid for 1 more day" / "Valid until today". */
export function validFor(expiresAt: string, now = Date.now()): string {
  const days = daysLeft(expiresAt, now);
  if (days <= 0) return 'Expires today';
  return `Valid for ${days} more ${days === 1 ? 'day' : 'days'}`;
}

/** The text to share an invite (open question 10: the code and where to type it, no link yet). */
export function inviteText(roomName: string, invite: Invite): string {
  const until = new Date(invite.expires_at);
  return `Join ${roomName} on Solaris with code ${invite.code}: Rooms → Join with code. Valid until ${until.getDate()} ${MONTHS[until.getMonth()]}.`;
}

/** An invite code as people type it: letters and digits, upper case, at most 8. */
export function cleanCode(raw: string): string {
  return raw
    .toUpperCase()
    .replace(/[^A-Z0-9]/g, '')
    .slice(0, INVITE_CODE_LENGTH);
}

/**
 * Why a message was refused (`422`), in copy.md's words: "This message can't be sent:
 * {reason}. Your text is still here." The server's reasons come from the content filter.
 */
export function refusalText(error: ApiError): string {
  if (/characters/.test(error.message)) return 'Messages can be up to 2,000 characters.';
  return `This message can't be sent: ${refusalReason(error.message)}. Your text is still here.`;
}

/** The content filter's reason in the words of copy.md ("use a secure https:// link"). */
export function refusalReason(message: string): string {
  if (/https/i.test(message)) return 'use a secure https:// link';
  if (/blocked site/i.test(message)) return 'this site is blocked';
  if (/not allowed/i.test(message)) return 'it contains a word that is not allowed';
  return message.replace(/\.$/, '').replace(/^./, (c) => c.toLowerCase());
}

/**
 * Where a room's refused text (`422`) is shown. The server checks the name and the description
 * together and does not say which one it refused, so the name is blamed only when it is the only
 * one it can be (WSO-003): no description, or a refused link that only one of them has.
 */
export function refusedRoomText(
  message: string,
  name: string,
  description: string,
): { field: 'name' | 'description' | null; text: string } {
  const reason = refusalReason(message);
  const link = /https?:\/\/|www\.|\.[a-z]{2,}(\/|\b)/i;
  const aboutLink = /https|site/i.test(message);
  if (description.trim() === '' || (aboutLink && !link.test(description)))
    return { field: 'name', text: `This name can't be used: ${reason}.` };
  if (aboutLink && !link.test(name))
    return { field: 'description', text: `This description can't be used: ${reason}.` };
  return { field: null, text: `This name or description can't be used: ${reason}.` };
}

/** Moves the focus once the page has changed: what had it is gone or was in a closed dialog. */
export function focusSoon(find: () => HTMLElement | null | undefined) {
  setTimeout(() => find()?.focus(), 0);
}

/** The name of a room's role as its badge shows it. */
export function roleBadge(role: RoomRole): string | null {
  if (role === 'owner') return 'Owner';
  if (role === 'moderator') return 'Room mod';
  return null;
}

export const canModerate = (role: RoomRole) => role === 'owner' || role === 'moderator';

/** "Private · 24 / 100": a room's kind and size, as its header shows it. */
export function roomMeta(room: { kind: RoomKind; members: number }): string {
  return `${room.kind === 'public' ? 'Public' : 'Private'} · ${room.members} / ${ROOM_LIMIT}`;
}

/** The start of a message as a quote shows it: one line, at most 140 characters (BG-CHAT-11). */
export function quoteText(message: Message): string {
  if (message.kind === 'deleted') return 'Message deleted';
  if (message.spoiler || message.spoiler_marked) return 'Spoiler';
  const flat = (message.body ?? '').replace(/\s+/g, ' ').trim();
  return flat.length > 140 ? `${flat.slice(0, 140)}…` : flat;
}

/** The newest page first from the API, the timeline oldest first. */
export function oldestFirst(page: Message[]): Message[] {
  return [...page].reverse();
}

/** The order of the timeline: below zero when `a` is older than `b`. */
export function compareMessages(a: Message, b: Message): number {
  return a.created_at === b.created_at
    ? a.id.localeCompare(b.id)
    : a.created_at.localeCompare(b.created_at);
}

/** `existing` with `incoming` added (by id, the newer copy wins), oldest first. */
export function mergeMessages(existing: Message[], incoming: Message[]): Message[] {
  const byId = new Map(existing.map((message) => [message.id, message]));
  for (const message of incoming) byId.set(message.id, message);
  return [...byId.values()].sort(compareMessages);
}

/** "SC" for Slow Cinema Club: the first letters of the first two words (the room tiles). */
export function roomInitials(name: string): string {
  const words = name
    .split(/\s+/)
    .map((word) => word.replace(/[^\p{L}\p{N}]/gu, ''))
    .filter(Boolean);
  const letters = words.slice(0, 2).map((word) => word.charAt(0));
  return (letters.join('') || '?').toLocaleUpperCase('tr');
}
