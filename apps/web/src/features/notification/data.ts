import type { Schemas } from '@solaris/api-types';
import type { LiveFrame } from '../../api/live.ts';

export type Notification = Schemas['NotificationView'];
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

const DAY = 24 * 60 * 60 * 1000;

/** The heading a notification's time falls under (W-NOTIF-02), in the viewer's time zone. */
export function groupOf(time: string, now = new Date()): Group {
  const at = new Date(time);
  if (at.toDateString() === now.toDateString()) return 'Today';
  return now.getTime() - at.getTime() < 7 * DAY ? 'This week' : 'Earlier';
}

/** "14:05" today, otherwise "28 Nov". */
export function timeLabel(time: string, now = new Date()): string {
  const at = new Date(time);
  return at.toDateString() === now.toDateString()
    ? at.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
    : at.toLocaleDateString([], { day: 'numeric', month: 'short' });
}
