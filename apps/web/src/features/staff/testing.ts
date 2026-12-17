import type { Schemas } from '@solaris/api-types';
import { json, type Handler } from '../../test/api.ts';

/**
 * Fake answers for the staff pages' tests (ADR 0018). `staffShell()` answers what every staff
 * page asks besides its own data: the shell's rooms and bell, the pending verification count of
 * the admin navigation and the moderation settings (flag-only mode).
 */
export function staffShell(
  overrides: {
    pending?: Schemas['Application'][];
    /** `total` of the pending page (BG-STAFF-01); 0, the contract placeholder, by default. */
    pendingTotal?: number;
    settings?: Schemas['ModerationSettings'];
  } = {},
): Record<string, Handler | Handler[]> {
  return {
    'GET /api/rooms/mine': json([]),
    'GET /api/notifications/unread': json({ unread: 0 }),
    'GET /api/admin/verification/applications?page=0': json({
      applications: overrides.pending ?? [],
      page_size: 50,
      total: overrides.pendingTotal ?? 0,
    }),
    'GET /api/moderation/settings': json(overrides.settings ?? { flag_only: false }),
  };
}

export const MERT_ID = '01900000-0000-7000-8000-0000000000a1';
export const ME_ADMIN_ID = '0190e6c0-0000-7000-8000-0000000000b0';

/** A row of the admin user list: Mert, an active, unverified user. */
export function adminUser(overrides: Partial<Schemas['AdminUser']> = {}): Schemas['AdminUser'] {
  return {
    id: MERT_ID,
    username: 'mertkaya',
    email: 'mert.kaya@example.com',
    role: 'user',
    verified: false,
    registered_at: '2026-03-12T09:00:00Z',
    suspension: null,
    ...overrides,
  };
}

export function userPage(
  users: Schemas['AdminUser'][],
  overrides: Partial<Schemas['UserPage']> = {},
): Schemas['UserPage'] {
  return { users, total: users.length, page: 1, per_page: 25, ...overrides };
}

export const STATISTICS: Schemas['PlatformStatistics'] = {
  users: 12486,
  logged_films: 184203,
  reviews: 41377,
  rooms: 2318,
  movie_nights: 946,
  film_events: 212,
  reports: 57,
};

export function application(
  overrides: Partial<Schemas['Application']> = {},
): Schemas['Application'] {
  return {
    id: '01900000-0000-7000-8000-000000000302',
    user: '01900000-0000-7000-8000-000000000007',
    username: 'ece',
    account_type: 'film_club',
    description: 'We run weekly screenings and discussions for students on campus since 2019.',
    link: 'https://campus-film-club.test',
    status: 'pending',
    created_at: '2026-11-13T10:00:00Z',
    registered_at: '2026-01-04T10:00:00Z',
    ...overrides,
  } as Schemas['Application'];
}

export function historyEntry(
  overrides: Partial<Schemas['HistoryEntry']> = {},
): Schemas['HistoryEntry'] {
  return {
    kind: 'suspended',
    at: '2026-11-14T10:12:00Z',
    by: {
      name: 'deniz',
      role: 'moderator',
      deleted: false,
      id: '0190e6c0-0000-7000-8000-0000000000d1',
    },
    reason: 'Harassment in Horror Thursdays after two warnings',
    ends_at: '2026-11-21T10:12:00Z',
    origin: 'moderation_queue',
    ...overrides,
  } as Schemas['HistoryEntry'];
}

export const ITEM_ID = '01900000-0000-7000-8000-0000000000c1';

export function queueItem(overrides: Partial<Schemas['QueueItem']> = {}): Schemas['QueueItem'] {
  return {
    id: ITEM_ID,
    target: { kind: 'list', id: '01900000-0000-7000-8000-0000000000e1' },
    author_id: MERT_ID,
    author_name: 'mertkaya',
    text: 'Films for people with taste',
    report_count: 1,
    flag_count: 0,
    spoiler_mark_count: 0,
    report_reasons: ['spam'],
    filter_reasons: [],
    opened_at: '2026-11-14T08:00:00Z',
    updated_at: '2026-11-14T08:00:00Z',
    ...overrides,
  } as Schemas['QueueItem'];
}

export function itemDetail(
  item: Schemas['QueueItem'],
  overrides: Partial<Schemas['QueueItemDetail']> = {},
): Schemas['QueueItemDetail'] {
  return {
    item,
    reports: [
      {
        reporter_id: '0190e6c0-0000-7000-8000-0000000000e9',
        reporter_name: 'zeynep',
        reason: 'spam',
        comment: 'Ticket spam again.',
        created_at: '2026-11-14T08:00:00Z',
        text: item.text,
      },
    ],
    flags: [],
    spoiler_marks: [],
    ...overrides,
  };
}

/** The moderation tools' card of a user (BG-STAFF-04, BG-STAFF-07): Mert, a plain user. */
export function moderatedUser(
  overrides: Partial<Schemas['ModeratedUser']> = {},
): Schemas['ModeratedUser'] {
  return {
    id: MERT_ID,
    username: 'mertkaya',
    display_name: null,
    photo_version: null,
    role: 'user',
    joined_at: '2025-06-10T09:00:00Z',
    removals: 0,
    suspensions: 0,
    suspended_now: false,
    ...overrides,
  };
}

export function decision(overrides: Partial<Schemas['Decision']> = {}): Schemas['Decision'] {
  return {
    id: '01900000-0000-7000-8000-0000000000f1',
    item_id: ITEM_ID,
    action: 'remove',
    reason: 'harassment',
    details: 'Insults aimed at another member.',
    decided_by: '0190e6c0-0000-7000-8000-0000000000d1',
    decided_by_name: 'deniz',
    decided_at: '2026-11-14T10:11:00Z',
    ...overrides,
  } as Schemas['Decision'];
}

export function wordEntry(overrides: Partial<Schemas['WordEntry']> = {}): Schemas['WordEntry'] {
  return {
    id: '01900000-0000-7000-8000-000000000a01',
    list: 'tr',
    word: 'kumar',
    action: 'flag',
    added_at: '2026-11-10T09:00:00Z',
    added_by: '0190e6c0-0000-7000-8000-0000000000b0',
    added_by_name: 'bkoc',
    ...overrides,
  } as Schemas['WordEntry'];
}

export function blockedDomain(
  overrides: Partial<Schemas['BlockedDomain']> = {},
): Schemas['BlockedDomain'] {
  return {
    domain: 'tix-free.example',
    added_at: '2026-11-10T09:00:00Z',
    added_by: '0190e6c0-0000-7000-8000-0000000000b0',
    added_by_name: 'bkoc',
    scanning: false,
    scan_queued: 0,
    ...overrides,
  } as Schemas['BlockedDomain'];
}

/** 44 characters without a space: a name or text that must wrap or truncate, not overflow. */
export const LONG = 'a'.repeat(44);

/**
 * The answers the route table (`src/app/routes.test.tsx`) needs to open every staff path with
 * its screen: the staff pages read real data and show the not-found page on a `404`, as the
 * API answers for something hidden. The route table's `quiet()` fakes spread it.
 */
export function staffRouteFakes(): Record<string, Handler | Handler[]> {
  const user = adminUser({ id: 'u-1', username: 'mertkaya' });
  const app = application({ id: 'a-1' });
  return {
    ...staffShell({ pending: [app] }),
    'GET /api/admin/statistics': json(STATISTICS),
    'GET /api/admin/users?page=1&per_page=25': json(userPage([user])),
    'GET /api/admin/users/u-1': json({ user, suspension: null, verification: null }),
    'GET /api/admin/users/u-1/history?page=1': json({ entries: [], page: 1, page_size: 20 }),
    'GET /api/admin/verification/applications/a-1': json(app),
    'GET /api/moderation/queue': json({ items: [], next: null }),
    'GET /api/moderation/users/u-1/decisions': json({ decisions: [], next: null }),
    'GET /api/moderation/content/review/c-1/history': json([]),
    'GET /api/moderation/words?list=tr': json({ list: 'tr', entries: [] }),
    'GET /api/moderation/domains': json({ entries: [] }),
  };
}
