import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';

type Me = Schemas['Me'];

/** The signed-in user of the identity tests: Ada, a verified user with a password. */
export function user(overrides: Partial<Me> = {}): Me {
  return {
    id: '0190e6c0-0000-7000-8000-00000000000a',
    email: 'ada@solaris.test',
    username: 'ada',
    role: 'user',
    country: 'TR',
    created_at: '2026-11-01T00:00:00Z',
    google_linked: false,
    has_password: true,
    passkey_count: 0,
    ...overrides,
  };
}

/** What `POST /api/auth/login`, `refresh` and `web-handoff/redeem` answer on the web. */
export function tokenResponse(token: string, me: Me = user()): Schemas['TokenResponse'] {
  return { access_token: token, token_type: 'Bearer', expires_in: 900, user: me };
}

type Handler = (init: RequestInit) => Response | Promise<Response>;

export const json =
  (body: unknown, status = 200, headers?: HeadersInit): Handler =>
  () =>
    Response.json(body, { status, headers });
export const empty =
  (status: number): Handler =>
  () =>
    new Response(null, { status });
export const failure = (
  status: number,
  code: string,
  message = code,
  headers?: HeadersInit,
): Handler => json({ error: { code, message } }, status, headers);

/**
 * A fake API: `fetch` answers from `routes` (keys `"METHOD /path"`), anything else `404`. A
 * route given as an array answers its items in turn, then repeats the last one.
 */
export function fakeApi(routes: Record<string, Handler | Handler[]>) {
  const calls: { key: string; init: RequestInit }[] = [];
  const served = new Map<string, number>();
  const fetch = vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
    const key = `${init.method ?? 'GET'} ${String(input)}`;
    calls.push({ key, init });
    const route = routes[key];
    if (!route) {
      return Response.json({ error: { code: 'not_found', message: key } }, { status: 404 });
    }
    const handlers = Array.isArray(route) ? route : [route];
    const index = served.get(key) ?? 0;
    served.set(key, index + 1);
    return handlers[Math.min(index, handlers.length - 1)](init);
  });
  vi.stubGlobal('fetch', fetch);
  return {
    count: (key: string) => calls.filter((call) => call.key === key).length,
    /** The JSON bodies sent to `key`, in order. */
    bodies: (key: string) =>
      calls.filter((call) => call.key === key).map((call) => JSON.parse(String(call.init.body))),
    calls: (key: string) => calls.filter((call) => call.key === key),
  };
}

/**
 * A fake `BroadcastChannel`: a message posted on one instance reaches every other instance with
 * the same name, as between browser tabs.
 */
export class FakeChannel {
  static all: FakeChannel[] = [];
  onmessage: ((event: MessageEvent) => void) | null = null;
  readonly name: string;
  constructor(name: string) {
    this.name = name;
    FakeChannel.all.push(this);
  }
  postMessage(data: unknown) {
    for (const other of FakeChannel.all) {
      if (other !== this && other.name === this.name) {
        other.onmessage?.(new MessageEvent('message', { data }));
      }
    }
  }
  close() {}
}
