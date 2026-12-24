import type { Schemas } from '@solaris/api-types';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import type { TwinsTab } from '../../app/paths.ts';
import type { Relation } from '../../design/index.ts';

export type TwinList = Schemas['TwinList'];
export type TwinCard = Schemas['TwinCard'];
export type TwinDetail = Schemas['TwinDetail'];
export type MatchRequests = Schemas['MatchRequests'];
export type RequestEntry = Schemas['RequestEntry'];
export type MatchList = Schemas['MatchList'];
export type UserCard = Schemas['UserCard'];
export type FilmCard = Schemas['FilmCard'];
export type MyApplication = Schemas['MyApplication'];
export type Notification = Schemas['NotificationView'];

const part = encodeURIComponent;

/** The social area's API routes (recommender, identity's verification, notification). */
export const endpoints = {
  twins: '/api/matches/twins',
  twin: (userId: string) => `/api/matches/twins/${part(userId)}`,
  requests: '/api/matches/requests',
  request: (userId: string) => `/api/matches/requests/${part(userId)}`,
  matches: '/api/matches',
  conversations: '/api/conversations',
  forYou: '/api/recommendations/for-you',
  rating: (filmId: number) => `/api/ratings/${filmId}`,
  watchlist: (filmId: number) => `/api/watchlist/${filmId}`,
  filmState: (filmId: number) => `/api/profiles/me/films/${filmId}`,
  verification: '/api/verification/me',
  applications: '/api/verification/applications',
  notifications: (page: number, unread: boolean) =>
    `/api/notifications?page=${page}${unread ? '&unread=true' : ''}`,
  readAll: '/api/notifications/read-all',
} as const;

export type { TwinsTab };

export function tabOf(search: URLSearchParams): TwinsTab {
  const tab = search.get('tab');
  return tab === 'requests' || tab === 'matches' ? tab : 'twins';
}

/** The API's relation as C-RELATION-BUTTON names it. */
export function toRelation(relation: Schemas['Relation']): Relation {
  switch (relation) {
    case 'request_sent':
      return 'sent';
    case 'request_received':
      return 'received';
    case 'matched':
      return 'matched';
    default:
      return 'none';
  }
}

/** What the match routes say went wrong, in the twins area's words. */
export function relationError(error: unknown, username: string): string {
  if (error instanceof ApiError) {
    if (error.status === 409)
      return `You’ve already sent ${username} a request, or you’re matched.`;
    if (error.status === 429) return 'You’ve sent a lot of match requests today. Try again later.';
    // A request that was withdrawn meanwhile, or a user who is gone or hidden (UI-182).
    if (error.status === 404) return 'This request is no longer there.';
    if (error.status === 0) return 'Couldn’t reach Solaris. Check your connection and try again.';
  }
  return 'Something went wrong. Please try again in a moment.';
}

/** A `Date.now()` time until which a `429` asks to wait, or `null`. */
export function rateLimitUntil(error: unknown): number | null {
  if (error instanceof ApiError && error.status === 429) {
    return Date.now() + (error.retryAfterSeconds ?? 30) * 1000;
  }
  return null;
}

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
export { relativeTime } from '../../notifications/data.ts';

/** "13 Nov 2026" (or "13 Nov"), in the viewer's time zone (UI-155: never shifted to UTC). */
export function shortDate(iso: string, withYear = true): string {
  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    ...(withYear ? { year: 'numeric' } : {}),
  }).format(new Date(iso));
}

/** How long ago, in words that read after "Sent" ("2 h ago", "3 days ago", "2 weeks ago"). */
export function sentAgo(iso: string, now = new Date()): string {
  const ago = now.getTime() - new Date(iso).getTime();
  if (ago < MINUTE) return 'just now';
  if (ago < HOUR) return `${Math.floor(ago / MINUTE)} min ago`;
  if (ago < DAY) return `${Math.floor(ago / HOUR)} h ago`;
  const days = Math.floor(ago / DAY);
  if (days === 1) return 'yesterday';
  if (days < 7) return `${days} days ago`;
  if (days < 35) return `${Math.floor(days / 7)} week${days < 14 ? '' : 's'} ago`;
  return `on ${shortDate(iso, new Date(iso).getFullYear() !== now.getFullYear())}`;
}

/** "{n} shared favorite(s)" for a twin. */
export function sharedFavorites(count: number): string {
  if (count === 0) return 'No shared favorites yet';
  return `${count} shared favorite${count === 1 ? '' : 's'}`;
}

/**
 * Marks the unread "Match request from {name}" notice of `userId` read once the request is
 * answered here, so the bell stops counting it (UI-157). Best effort: a failure changes nothing.
 */
export async function clearRequestNotice(userId: string) {
  try {
    const page = await api<Schemas['NotificationPage']>(endpoints.notifications(1, true));
    await Promise.all(
      page.items
        .filter((item) => item.kind === 'match_requested' && item.actor?.id === userId)
        .map((item) => api(`/api/notifications/${part(item.id)}/read`, { method: 'POST' })),
    );
  } catch {
    // The notice stays unread; opening it marks it read.
  }
}
