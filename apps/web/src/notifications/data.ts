import type { Schemas } from '@solaris/api-types';
import type { LiveFrame } from '../api/live.ts';

export type Notification = Schemas['NotificationView'];

/**
 * The icon of a kind when no person did it (C-NOTIF-ROW): one map for the bell's dropdown and
 * the notifications page (RR-048).
 */
export const KIND_ICONS: Partial<Record<Notification['kind'], string>> = {
  room_moderator: 'shield_person',
  room_owner: 'shield_person',
  removed_from_room: 'logout',
  content_removed: 'gavel',
  report_reviewed: 'task_alt',
  night_created: 'event',
  vote_reminder: 'how_to_vote',
  night_decided: 'emoji_events',
  night_pick_needed: 'how_to_vote',
  night_live: 'play_circle',
  night_changed: 'update',
  night_cancelled: 'event_busy',
  event_changed: 'update',
  event_cancelled: 'event_busy',
  event_reminder: 'confirmation_number',
  verification_approved: 'verified',
  verification_rejected: 'verified',
  verification_revoked: 'verified',
  release_reminder: 'movie',
  spoiler_marked: 'visibility_off',
};

export type NotificationPage = Schemas['NotificationPage'];

/** Rows in the bell's dropdown (W-NOTIF-01). */
export const LATEST = 5;

/**
 * Where a notification is acted on, or `null` when there is nothing left to open (a removal).
 * The targets are other areas' pages: the film twins (recommender), rooms (chat), Movie Nights
 * and Film Events (screenings), the user's own verified account page for a decision on their
 * blue tick application (identity, W-VERIFIED-03), and a film released today (catalog).
 */
export function linkOf(notification: Notification): string | null {
  const id = encodeURIComponent(notification.target_id);
  switch (notification.kind) {
    case 'match_requested':
      return '/twins?tab=requests';
    case 'match_approved':
      return '/twins?tab=matches';
    // The room; `spoiler_marked`: a room moderator marked the user's message (FR-11.17);
    // `room_owner`: the user now owns the room (BG-CHAT-13).
    case 'direct_message':
    case 'room_moderator':
    case 'room_owner':
    case 'spoiler_marked':
      return `/rooms/${id}`;
    case 'verification_approved':
    case 'verification_rejected':
    case 'verification_revoked':
      return '/settings/verified';
    // A film on the watchlist is out today (FR-06.7): its page (catalog).
    case 'release_reminder':
      return notification.film === undefined ? null : `/film/${notification.film}`;
    // A removal opens nothing. Neither does a reviewed report: the reporter's own report list
    // has no page yet, and the content is never opened from here (moderation design, D7).
    case 'removed_from_room':
    case 'content_removed':
    case 'report_reviewed':
      return null;
  }
  switch (notification.target_kind) {
    case 'movie_night':
      return `/movie-nights/${id}`;
    case 'film_event':
      return `/film-events/${id}`;
    default:
      return null;
  }
}

/** The notification frames (`Topic::User`); their `data` types come from the contract. */
export type NotificationFrame =
  | { type: 'notification.created' | 'notification.updated'; data: Schemas['NotificationFrame'] }
  | { type: 'notification.read'; data: Schemas['NotificationReadFrame'] }
  | { type: 'notification.deleted'; data: Schemas['NotificationDeletedFrame'] };

/** `frame` as a notification frame, or `null` for another area's frame. */
export function notificationFrame(frame: LiveFrame): NotificationFrame | null {
  const data = frame.data as { unread?: unknown; notification?: unknown; ids?: unknown } | null;
  if (typeof data !== 'object' || data === null || typeof data.unread !== 'number') return null;
  switch (frame.type) {
    case 'notification.created':
    case 'notification.updated':
      return typeof data.notification === 'object' && data.notification !== null
        ? (frame as NotificationFrame)
        : null;
    case 'notification.read':
      return frame as NotificationFrame;
    case 'notification.deleted':
      return Array.isArray(data.ids) ? (frame as NotificationFrame) : null;
    default:
      return null;
  }
}

/** `arrived` at the top: new, or a combined message notice moving up (newest first). */
export function withArrived(items: Notification[], arrived: Notification): Notification[] {
  return [arrived, ...items.filter((item) => item.id !== arrived.id)];
}

/** `id` read, or every row when `id` is `null` ("Mark all as read"). */
export function withRead(items: Notification[], id: string | null | undefined): Notification[] {
  return items.map((item) => (id == null || item.id === id ? { ...item, read: true } : item));
}

/** Without the rows the server deleted (`notification.deleted`). */
export function withoutDeleted(items: Notification[], ids: string[]): Notification[] {
  return items.filter((item) => !ids.includes(item.id));
}

export type Group = 'Today' | 'This week' | 'Earlier';
export const GROUPS: Group[] = ['Today', 'This week', 'Earlier'];

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

const dayStart = (at: Date) => new Date(at.getFullYear(), at.getMonth(), at.getDate()).getTime();

/** The heading a notification's time falls under (W-NOTIF-02), in the viewer's time zone. */
export function groupOf(time: string, now = new Date()): Group {
  const at = new Date(time);
  if (at.toDateString() === now.toDateString()) return 'Today';
  return now.getTime() - at.getTime() < 7 * DAY ? 'This week' : 'Earlier';
}

/**
 * A notification's time as `copy.md` writes it, in the viewer's time zone (UI-099): "now",
 * "5 min", "2 h" today, "Yesterday", a weekday this week, then "28 Nov" (with the year when it
 * is not this year). The bell's dropdown (W-NOTIF-01) and the notifications page (W-NOTIF-02).
 */
export function relativeTime(iso: string, now = new Date()): string {
  const at = new Date(iso);
  const ago = now.getTime() - at.getTime();
  if (ago < MINUTE) return 'now';
  if (ago < HOUR) return `${Math.floor(ago / MINUTE)} min`;
  const days = Math.round((dayStart(now) - dayStart(at)) / DAY);
  if (days <= 0) return `${Math.floor(ago / HOUR)} h`;
  if (days === 1) return 'Yesterday';
  if (days < 7) return WEEKDAYS[at.getDay()];
  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    ...(now.getFullYear() !== at.getFullYear() ? { year: 'numeric' } : {}),
  }).format(at);
}

/**
 * The bold key part of a notification's text (C-NOTIF-ROW, UI-103): the person's name wherever
 * the text names them ("Match request from cem"), else its first sentence when there are more,
 * else nothing: a whole text in bold read louder than an unread row (RR-011). The API sends one
 * text; the row bolds this part of it.
 */
export function keyPart(text: string, actor?: string | null): string | null {
  if (actor && new RegExp(`(^|\\W)${escape(actor)}(\\W|$)`).test(text)) return actor;
  const stop = text.indexOf('. ');
  return stop > 0 ? text.slice(0, stop + 1) : null;
}

export type TextRun = Schemas['NotificationTextPart'];

/**
 * A notification's text in runs, `strong` ones bold (C-NOTIF-ROW). The server's `parts` when they
 * mark a key part and join to exactly `text` (BG-SOC-07); otherwise (one plain run, the
 * contract's placeholder, or an older server) the key part is guessed with `keyPart`.
 */
export function textRuns(notification: Notification): TextRun[] {
  const { text, parts } = notification;
  if (parts.some((part) => part.strong) && parts.map((part) => part.text).join('') === text) {
    return parts;
  }
  const key = keyPart(text, notification.actor?.username);
  const at = key ? text.indexOf(key) : -1;
  if (!key || at === -1) return [{ text, strong: false }];
  return [
    { text: text.slice(0, at), strong: false },
    { text: key, strong: true },
    { text: text.slice(at + key.length), strong: false },
  ].filter((run) => run.text !== '');
}

const escape = (value: string) => value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
