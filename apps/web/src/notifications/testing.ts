import type { Schemas } from '@solaris/api-types';
import { act } from '@testing-library/react';
import { vi } from 'vitest';

type Notification = Schemas['NotificationView'];

/** One answer of the fake API, given the request body. */
export type Handler = (body: unknown) => Response | Promise<Response>;

/**
 * A fake API for the notification tests: `fetch` answers from `routes` by "METHOD /path?query"
 * and records each call. An unknown route answers `404`.
 */
export function fakeApi(routes: Record<string, Handler>) {
  const calls: string[] = [];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      calls.push(key);
      const route = routes[key];
      const body: unknown = typeof init.body === 'string' ? JSON.parse(init.body) : undefined;
      return route ? route(body) : new Response('no such route in the test', { status: 404 });
    }),
  );
  return {
    keys: () => [...calls],
    count: (key: string) => calls.filter((call) => call === key).length,
  };
}

export const json =
  (body: unknown, status = 200) =>
  () =>
    Response.json(body, { status });

export const noContent = () => () => new Response(null, { status: 204 });

/** Lets answers that already arrived reach the screen. */
export const settle = () => act(() => new Promise<void>((resolve) => setTimeout(resolve, 0)));

const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

/**
 * The tests' "now": noon today, so "30 minutes ago" is today at any hour the tests run. Taken
 * from the real time, it moved to yesterday just after midnight and the groups failed. Tests
 * that check the groups set the clock to it (`vi.setSystemTime(NOW)`).
 */
export const NOW = new Date(new Date().setHours(12, 0, 0, 0));

/** A time `ms` before [`NOW`], as the API writes it. */
export const ago = (ms: number) => new Date(NOW.getTime() - ms).toISOString();
export { DAY, MINUTE };

export const mert: Schemas['NotificationUser'] = { id: 'u-mert', username: 'mert', verified: true };
export const deniz: Schemas['NotificationUser'] = {
  id: 'u-deniz',
  username: 'deniz',
  verified: false,
};

export const matchRequest: Notification = {
  id: 'n-match',
  kind: 'match_requested',
  text: 'Match request from mert',
  parts: [{ text: 'Match request from mert', strong: false }],
  actor: mert,
  target_kind: 'user',
  target_id: 'u-mert',
  room: null,
  count: 1,
  read: false,
  time: ago(5 * MINUTE),
};

export const messages: Notification = {
  id: 'n-messages',
  kind: 'direct_message',
  text: '3 new messages from deniz',
  parts: [{ text: '3 new messages from deniz', strong: false }],
  actor: deniz,
  target_kind: 'conversation',
  target_id: 'r-deniz',
  room: 'r-deniz',
  count: 3,
  read: false,
  time: ago(30 * MINUTE),
};

export const voteReminder: Notification = {
  id: 'n-vote',
  kind: 'vote_reminder',
  text: 'Voting closes in 1 hour',
  parts: [{ text: 'Voting closes in 1 hour', strong: false }],
  actor: null,
  target_kind: 'movie_night',
  target_id: 'night-1',
  room: 'r-club',
  count: 1,
  read: true,
  time: ago(3 * DAY),
};

export const removedReview: Notification = {
  id: 'n-removed',
  kind: 'content_removed',
  text: 'Your review was removed because it broke the community rules. Spam.',
  parts: [
    { text: 'Your review was removed because it broke the community rules. Spam.', strong: false },
  ],
  actor: null,
  target_kind: 'review',
  target_id: 'review-1',
  room: null,
  count: 1,
  read: true,
  time: ago(20 * DAY),
};

export const blueTickRemoved: Notification = {
  id: 'n-revoked',
  kind: 'verification_revoked',
  text: 'Your blue tick was removed. The club is no longer active.',
  parts: [{ text: 'Your blue tick was removed. The club is no longer active.', strong: false }],
  actor: null,
  target_kind: 'verification',
  target_id: 'application-1',
  room: null,
  count: 1,
  read: false,
  time: ago(DAY),
};

export const releasedToday: Notification = {
  id: 'n-release',
  kind: 'release_reminder',
  text: 'Today in cinemas: Inception',
  parts: [{ text: 'Today in cinemas: Inception', strong: false }],
  actor: null,
  target_kind: 'film',
  target_id: '00000000-0000-0000-0000-000000006a45',
  film: 27205,
  room: null,
  count: 1,
  read: false,
  time: ago(DAY),
};

export const reportReviewed: Notification = {
  id: 'n-report',
  kind: 'report_reviewed',
  text: 'Your report was reviewed. Thanks for helping keep Solaris kind.',
  parts: [
    { text: 'Your report was reviewed. Thanks for helping keep Solaris kind.', strong: false },
  ],
  actor: null,
  target_kind: 'report',
  target_id: 'item-1',
  room: null,
  count: 1,
  read: false,
  time: ago(DAY),
};

/** A page answer of `GET /api/notifications`. */
/** A page of `GET /api/notifications`: page 1 without more, unless `more` says otherwise. */
export const page = (
  items: Notification[],
  unread: number,
  more: { page?: number; has_more?: boolean } = {},
): Schemas['NotificationPage'] => ({
  items,
  unread,
  page: more.page ?? 1,
  has_more: more.has_more ?? false,
});
