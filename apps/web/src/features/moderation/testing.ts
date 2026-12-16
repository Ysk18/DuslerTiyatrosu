import type { Schemas } from '@solaris/api-types';
import { onTestFinished, vi } from 'vitest';
import { endSession, signIn } from '../../api/session.ts';

/** A fake answer with a status; `body` is sent as JSON (none for `204`). */
export interface Reply {
  status: number;
  body?: unknown;
}

export const reply = (status: number, body?: unknown): Reply => ({ status, body });

/** The error shape the API answers with. */
export const failure = (status: number, code: string, message: string) =>
  reply(status, { error: { code, message } });

/**
 * A fake API for the moderation tests (ADR 0018). Keys are paths for `GET`
 * (`/api/moderation/queue`) or `METHOD path` for writes; values are JSON for `200` or a
 * `reply(...)`, or a promise of either for an answer that arrives late. Anything else answers
 * `404 not_found`.
 */
export function stubApi(answers: Record<string, unknown>) {
  const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = typeof input === 'string' ? input : input.toString();
    const method = init?.method ?? 'GET';
    const key = method === 'GET' ? url : `${method} ${url}`;
    if (!(key in answers)) {
      return Response.json(
        { error: { code: 'not_found', message: 'Not found.' } },
        { status: 404 },
      );
    }
    // A promise answers when the test resolves it (an answer that arrives late).
    const answer: unknown = await answers[key];
    if (answer && typeof answer === 'object' && 'status' in answer) {
      const { status, body } = answer as Reply;
      return body === undefined ? new Response(null, { status }) : Response.json(body, { status });
    }
    return Response.json(answer);
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

/** The paths the fake API was asked for, in order (`METHOD path` for writes). */
export function requestedPaths(fetchMock: ReturnType<typeof stubApi>): string[] {
  return fetchMock.mock.calls.map(([input, init]) => {
    const url = typeof input === 'string' ? input : input.toString();
    const method = init?.method ?? 'GET';
    return method === 'GET' ? url : `${method} ${url}`;
  });
}

/** The JSON body sent with the first `METHOD path` request. */
export function sentBody(fetchMock: ReturnType<typeof stubApi>, key: string): unknown {
  const call = fetchMock.mock.calls.find(([input, init]) => {
    const url = typeof input === 'string' ? input : input.toString();
    return `${init?.method ?? 'GET'} ${url}` === key;
  });
  const body = call?.[1]?.body;
  return typeof body === 'string' ? JSON.parse(body) : undefined;
}

/** An open queue item: a message by ada, reported once for spam. */
export function item(id: string, overrides: Partial<Schemas['QueueItem']> = {}) {
  return {
    id,
    target: { kind: 'message', id: `m-${id}` },
    author_id: 'u-ada',
    author_name: 'ada',
    text: 'buy cheap tickets',
    report_reasons: ['spam'],
    filter_reasons: [],
    report_count: 1,
    flag_count: 0,
    spoiler_mark_count: 0,
    opened_at: '2026-12-01T10:00:00Z',
    updated_at: '2026-12-01T10:00:00Z',
    ...overrides,
  } satisfies Schemas['QueueItem'];
}

export function page(items: Schemas['QueueItem'][], next: string | null = null) {
  return { items, next, total: items.length } satisfies Schemas['QueuePage'];
}

/** The detail of `queueItem`: one report by bob, and the filter's flags and spoiler marks if any. */
export function detail(
  queueItem: Schemas['QueueItem'],
  flags: Schemas['QueueFlag'][] = [],
  spoilerMarks: Schemas['QueueSpoilerMark'][] = [],
): Schemas['QueueItemDetail'] {
  return {
    item: queueItem,
    reports: [
      {
        reporter_id: 'u-bob',
        reporter_name: 'bob',
        reason: 'spam',
        comment: 'Sells tickets in every room.',
        text: queueItem.text,
        created_at: '2026-12-01T10:00:00Z',
      },
    ],
    flags,
    spoiler_marks: spoilerMarks,
  };
}

/** A decision as the server records it. */
export function decision(
  itemId: string,
  overrides: Partial<Schemas['Decision']> = {},
): Schemas['Decision'] {
  return {
    id: `d-${itemId}`,
    item_id: itemId,
    action: 'remove',
    reason: 'spam',
    details: 'Ticket spam.',
    suspended_until: null,
    decided_by: 'u-deniz',
    decided_by_name: 'deniz',
    decided_at: '2026-12-01T11:00:00Z',
    ...overrides,
  };
}

/** Signs in as a staff member for a test; the session ends when the test does. */
export function signInAs(role: 'moderator' | 'admin', username = 'deniz') {
  signIn('token', {
    id: `u-${username}`,
    email: `${username}@solaris.test`,
    username,
    role,
    country: 'TR',
    created_at: '2026-11-01T00:00:00Z',
    google_linked: false,
    has_password: true,
    passkey_count: 0,
  });
  onTestFinished(endSession);
}

/** A word list entry added by deniz. */
export function word(
  id: string,
  text: string,
  overrides: Partial<Schemas['WordEntry']> = {},
): Schemas['WordEntry'] {
  return {
    id,
    list: 'en',
    word: text,
    action: 'flag',
    added_by: 'u-deniz',
    added_by_name: 'deniz',
    added_at: '2026-11-14T10:00:00Z',
    ...overrides,
  };
}

/** A blocked domain added by deniz, whose scan of stored links has finished. */
export function blockedDomain(
  domain: string,
  overrides: Partial<Schemas['BlockedDomain']> = {},
): Schemas['BlockedDomain'] {
  return {
    domain,
    added_by: 'u-deniz',
    added_by_name: 'deniz',
    added_at: '2026-11-14T10:00:00Z',
    scanning: false,
    scan_queued: 0,
    ...overrides,
  };
}

/** Flag-only mode as the server answers it; off and never changed by default. */
export function settings(
  overrides: Partial<Schemas['ModerationSettings']> = {},
): Schemas['ModerationSettings'] {
  return { flag_only: false, changed_by_name: null, changed_at: null, ...overrides };
}
