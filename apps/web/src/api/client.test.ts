import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { api } from './client.ts';
import { ApiError } from './errors.ts';
import type { Schemas } from '@solaris/api-types';
import {
  accessTokenExpiresSoon,
  endSession,
  getAccessToken,
  getSession,
  logOut,
  refreshSession,
  setUser,
  signIn,
  sessionRevoked,
  signOutLocally,
  startSession,
  startSessionWith,
} from './session.ts';

type Handler = (init: RequestInit) => Response | Promise<Response>;

/**
 * A fake API: `fetch` answers from `routes` (by "METHOD /path") and records every call. A route
 * given as an array answers its items in turn, then repeats the last one.
 */
function fakeApi(routes: Record<string, Handler | Handler[]>) {
  const calls: { key: string; init: RequestInit }[] = [];
  const served = new Map<string, number>();
  const fetch = vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
    const key = `${init.method ?? 'GET'} ${String(input)}`;
    calls.push({ key, init });
    const route = routes[key];
    if (!route) return new Response('no such route in the test', { status: 404 });
    const handlers = Array.isArray(route) ? route : [route];
    const index = served.get(key) ?? 0;
    served.set(key, index + 1);
    return handlers[Math.min(index, handlers.length - 1)](init);
  });
  vi.stubGlobal('fetch', fetch);
  return {
    calls: (key: string) => calls.filter((call) => call.key === key),
    count: (key: string) => calls.filter((call) => call.key === key).length,
  };
}

const json =
  (body: unknown, status = 200, headers?: HeadersInit) =>
  () =>
    Response.json(body, { status, headers });
const error = (status: number, code: string, message = code, headers?: HeadersInit) =>
  json({ error: { code, message } }, status, headers);
const authorization = (init: RequestInit) => new Headers(init.headers).get('Authorization');

const ada: Schemas['Me'] = {
  id: '0190e6c0-0000-7000-8000-00000000000a',
  email: 'ada@solaris.test',
  username: 'ada',
  role: 'user',
  country: 'TR',
  created_at: '2026-11-01T00:00:00Z',
  google_linked: false,
  has_password: true,
  passkey_count: 0,
};
const tokenResponse = (token: string, user = ada): Schemas['TokenResponse'] => ({
  access_token: token,
  token_type: 'Bearer',
  expires_in: 900,
  user,
});

/**
 * A fake `BroadcastChannel`: a message posted on one instance reaches every other instance with
 * the same name, as between browser tabs. `new FakeChannel(name)` in a test plays another tab.
 */
class FakeChannel {
  static all: FakeChannel[] = [];
  onmessage: ((event: MessageEvent) => void) | null = null;
  readonly sent: unknown[] = [];
  readonly name: string;
  constructor(name: string) {
    this.name = name;
    FakeChannel.all.push(this);
  }
  postMessage(data: unknown) {
    this.sent.push(data);
    for (const other of FakeChannel.all) {
      if (other !== this && other.name === this.name) {
        other.onmessage?.(new MessageEvent('message', { data }));
      }
    }
  }
  close() {}
}

beforeEach(() => {
  signOutLocally();
  localStorage.clear();
  // jsdom has no Web Locks; tests that need it stub it.
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => {
  signOutLocally();
});

describe('requests', () => {
  test('sends JSON with a relative path and same-origin credentials, and parses the answer', async () => {
    const server = fakeApi({ 'POST /api/lists': json({ id: 'l1' }, 201) });

    const created = await api<{ id: string }>('/api/lists', {
      method: 'POST',
      body: { title: 'Rainy Sunday films' },
    });

    expect(created).toEqual({ id: 'l1' });
    const [{ init }] = server.calls('POST /api/lists');
    expect(init.credentials).toBe('same-origin');
    expect(new Headers(init.headers).get('Content-Type')).toBe('application/json');
    expect(JSON.parse(String(init.body))).toEqual({ title: 'Rainy Sunday films' });
  });

  test('a file is sent as it is with its own type, and an image comes back as a Blob', async () => {
    const server = fakeApi({
      'PUT /api/profiles/me/photo': json({ photo_version: 'v1' }),
      'GET /api/profiles/ada/photo?v=v1': () =>
        new Response('png-bytes', { headers: { 'Content-Type': 'image/png' } }),
    });
    const file = new Blob(['webp-bytes'], { type: 'image/webp' });

    await api('/api/profiles/me/photo', { method: 'PUT', file });
    const image = await api<Blob>('/api/profiles/ada/photo?v=v1', { answer: 'blob' });

    const [{ init }] = server.calls('PUT /api/profiles/me/photo');
    expect(new Headers(init.headers).get('Content-Type')).toBe('image/webp');
    expect(init.body).toBe(file);
    expect(image.type).toBe('image/png');
    expect(await image.text()).toBe('png-bytes');
  });

  test('a 204 answer gives undefined', async () => {
    fakeApi({ 'DELETE /api/lists/l1': () => new Response(null, { status: 204 }) });

    await expect(api('/api/lists/l1', { method: 'DELETE' })).resolves.toBeUndefined();
  });

  test('a 202 answer without a body (register, resend, forgot) gives undefined', async () => {
    fakeApi({ 'POST /api/auth/register': () => new Response(null, { status: 202 }) });

    await expect(api('/api/auth/register', { method: 'POST', body: {} })).resolves.toBeUndefined();
  });

  test('only relative /api paths are allowed', async () => {
    fakeApi({});

    await expect(api('https://evil.example/api/x')).rejects.toThrow(/\/api\//);
    await expect(api('/other')).rejects.toThrow(/\/api\//);
  });

  test('sends the access token only while signed in', async () => {
    const server = fakeApi({ 'GET /api/films': json([]) });

    await api('/api/films');
    signIn('token-1');
    await api('/api/films');

    const [anonymous, signedIn] = server.calls('GET /api/films');
    expect(authorization(anonymous.init)).toBeNull();
    expect(authorization(signedIn.init)).toBe('Bearer token-1');
  });
});

describe('errors', () => {
  test('the error shape of the API becomes one ApiError', async () => {
    fakeApi({ 'POST /api/lists': error(422, 'validation', 'The title is too long.') });

    const failure = await api('/api/lists', { method: 'POST', body: {} }).catch((e) => e);

    expect(failure).toBeInstanceOf(ApiError);
    expect(failure).toMatchObject({
      status: 422,
      code: 'validation',
      message: 'The title is too long.',
    });
  });

  test('an answer without the error shape still becomes an ApiError', async () => {
    fakeApi({ 'GET /api/films': () => new Response('Bad gateway', { status: 502 }) });

    await expect(api('/api/films')).rejects.toMatchObject({ status: 502, code: 'unknown' });
  });

  test('a network failure becomes an ApiError with status 0', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));

    await expect(api('/api/films')).rejects.toMatchObject({ status: 0, code: 'network' });
  });

  test('429 carries the waiting time from Retry-After', async () => {
    fakeApi({
      'POST /api/auth/login': error(429, 'rate_limited', 'too many requests', {
        'Retry-After': '30',
      }),
    });

    await expect(api('/api/auth/login', { method: 'POST', body: {} })).rejects.toMatchObject({
      status: 429,
      code: 'rate_limited',
      retryAfterSeconds: 30,
    });
  });

  test('403 account_suspended and email_not_verified keep their codes', async () => {
    fakeApi({
      'POST /api/auth/login': [error(403, 'email_not_verified'), error(403, 'account_suspended')],
    });

    await expect(api('/api/auth/login', { method: 'POST', body: {} })).rejects.toMatchObject({
      code: 'email_not_verified',
    });
    await expect(api('/api/auth/login', { method: 'POST', body: {} })).rejects.toMatchObject({
      code: 'account_suspended',
    });
  });
});

describe('refresh on 401', () => {
  test('refreshes once and retries the request with the new token', async () => {
    signIn('old');
    const server = fakeApi({
      'GET /api/films': [error(401, 'unauthorized'), json(['Dune'])],
      'POST /api/auth/refresh': json({ access_token: 'new' }),
    });

    await expect(api('/api/films')).resolves.toEqual(['Dune']);

    expect(server.count('POST /api/auth/refresh')).toBe(1);
    const [first, retry] = server.calls('GET /api/films');
    expect(authorization(first.init)).toBe('Bearer old');
    expect(authorization(retry.init)).toBe('Bearer new');
    expect(getSession()).toEqual({ status: 'authenticated' });
  });

  test('many requests that get 401 at the same time share one refresh', async () => {
    signIn('old');
    let releaseRefresh!: () => void;
    const refreshAnswered = new Promise<void>((resolve) => (releaseRefresh = resolve));
    const server = fakeApi({
      'GET /api/a': [error(401, 'unauthorized'), json('a')],
      'GET /api/b': [error(401, 'unauthorized'), json('b')],
      'GET /api/c': [error(401, 'unauthorized'), json('c')],
      'POST /api/auth/refresh': async () => {
        await refreshAnswered;
        return Response.json({ access_token: 'new' });
      },
    });

    const results = Promise.all([api('/api/a'), api('/api/b'), api('/api/c')]);
    await vi.waitFor(() => expect(server.count('POST /api/auth/refresh')).toBe(1));
    releaseRefresh();

    await expect(results).resolves.toEqual(['a', 'b', 'c']);
    expect(server.count('POST /api/auth/refresh')).toBe(1);
  });

  test('a failed refresh signs out and does not retry again', async () => {
    signIn('old');
    const server = fakeApi({
      'GET /api/films': error(401, 'unauthorized'),
      'POST /api/auth/refresh': error(401, 'unauthorized'),
    });

    await expect(api('/api/films')).rejects.toMatchObject({ status: 401 });

    expect(server.count('POST /api/auth/refresh')).toBe(1);
    expect(server.count('GET /api/films')).toBe(1);
    // The session was revoked (logout elsewhere, password change): Log in says so.
    expect(getSession()).toEqual({ status: 'anonymous', ended: 'elsewhere' });
  });

  test('a retry that gets 401 again is not refreshed a second time', async () => {
    signIn('old');
    const server = fakeApi({
      'GET /api/films': error(401, 'unauthorized'),
      'POST /api/auth/refresh': json({ access_token: 'new' }),
    });

    await expect(api('/api/films')).rejects.toMatchObject({ status: 401 });

    expect(server.count('POST /api/auth/refresh')).toBe(1);
    expect(server.count('GET /api/films')).toBe(2);
  });

  test('a suspended account ends in the suspended state', async () => {
    signIn('old');
    fakeApi({
      'GET /api/films': error(401, 'unauthorized'),
      'POST /api/auth/refresh': error(403, 'account_suspended'),
    });

    await expect(api('/api/films')).rejects.toMatchObject({ code: 'account_suspended' });

    expect(getSession()).toEqual({ status: 'suspended' });
  });

  test('a 401 from an auth route is returned as it is, without a refresh', async () => {
    const server = fakeApi({ 'POST /api/auth/login': error(401, 'unauthorized') });

    await expect(api('/api/auth/login', { method: 'POST', body: {} })).rejects.toMatchObject({
      status: 401,
    });

    expect(server.count('POST /api/auth/refresh')).toBe(0);
  });

  test('the refresh runs inside the cross-tab lock when the browser has one', async () => {
    signIn('old');
    const request = vi.fn((_name: string, callback: () => Promise<unknown>) => callback());
    vi.stubGlobal('navigator', { ...navigator, locks: { request } });
    fakeApi({
      'GET /api/films': [error(401, 'unauthorized'), json([])],
      'POST /api/auth/refresh': json({ access_token: 'new' }),
    });

    await api('/api/films');

    expect(request).toHaveBeenCalledTimes(1);
    expect(request.mock.calls[0][0]).toBe('solaris-refresh');
  });

  test('the refresh sends the cookie and no stale access token', async () => {
    signIn('old');
    const server = fakeApi({
      'GET /api/films': [error(401, 'unauthorized'), json([])],
      'POST /api/auth/refresh': json({ access_token: 'new' }),
    });

    await api('/api/films');

    const [{ init }] = server.calls('POST /api/auth/refresh');
    expect(init.credentials).toBe('same-origin');
    expect(authorization(init)).toBeNull();
  });
});

describe('session', () => {
  test('on startup a valid refresh cookie signs the user in, with who they are', async () => {
    fakeApi({ 'POST /api/auth/refresh': json(tokenResponse('from-cookie')) });

    await startSession();

    expect(getSession()).toEqual({ status: 'authenticated', user: ada });
    expect(getAccessToken()).toBe('from-cookie');
  });

  test('a login answer starts the session with its user', () => {
    startSessionWith(tokenResponse('from-login'));

    expect(getSession()).toEqual({ status: 'authenticated', user: ada });
    expect(getAccessToken()).toBe('from-login');
  });

  test('a changed account (new username or country) replaces the user, keeping the token', () => {
    startSessionWith(tokenResponse('t'));

    setUser({ ...ada, username: 'ada_l', country: 'DE' });

    expect(getSession()).toEqual({
      status: 'authenticated',
      user: { ...ada, username: 'ada_l', country: 'DE' },
    });
    expect(getAccessToken()).toBe('t');
  });

  test('a request refused because the account is suspended shows the suspended state', async () => {
    startSessionWith(tokenResponse('t'));
    fakeApi({ 'GET /api/films': error(403, 'account_suspended') });

    await expect(api('/api/films')).rejects.toMatchObject({ code: 'account_suspended' });

    expect(getSession()).toEqual({ status: 'suspended' });
    expect(getAccessToken()).toBeNull();
  });

  test('a suspended account that logs in gets the suspended state too', async () => {
    fakeApi({ 'POST /api/auth/login': error(403, 'account_suspended') });

    await expect(api('/api/auth/login', { method: 'POST', body: {} })).rejects.toBeInstanceOf(
      ApiError,
    );

    expect(getSession()).toEqual({ status: 'suspended' });
  });

  test('on startup no session, or no auth route yet, means anonymous', async () => {
    fakeApi({ 'POST /api/auth/refresh': [error(401, 'unauthorized'), error(404, 'not_found')] });

    await startSession();
    expect(getSession()).toEqual({ status: 'anonymous' });
    await startSession();
    expect(getSession()).toEqual({ status: 'anonymous' });
  });

  // UI-159: only a definite 401 (or 404: no auth route yet) means anonymous. A rate limit, an
  // unreachable server or a server error says nothing about the cookie, so the session stays
  // unknown, tells the shell it is retrying, and asks again.
  test.each([
    [
      'rate limited',
      error(429, 'rate_limited', 'too many', { 'Retry-After': '3' }),
      'rate-limited',
      3000,
    ],
    ['offline', () => Promise.reject(new TypeError('Failed to fetch')), 'offline', 2000],
    ['a server error', error(503, 'unavailable'), 'offline', 2000],
  ] as const)(
    'on startup, %s keeps the session unknown and tries again',
    async (_name, first, reason, wait) => {
      vi.useFakeTimers();
      try {
        const server = fakeApi({
          'POST /api/auth/refresh': [first as Handler, json(tokenResponse('t'))],
        });

        await startSession();
        const now = Date.now();
        expect(getSession()).toEqual({
          status: 'unknown',
          retrying: { reason, at: now + wait },
        });
        expect(getAccessToken()).toBeNull();

        await vi.advanceTimersByTimeAsync(wait);

        expect(server.count('POST /api/auth/refresh')).toBe(2);
        expect(getSession()).toEqual({ status: 'authenticated', user: ada });
      } finally {
        vi.useRealTimers();
      }
    },
  );

  test('on startup, a 401 after a failed try means anonymous', async () => {
    vi.useFakeTimers();
    try {
      fakeApi({
        'POST /api/auth/refresh': [error(429, 'rate_limited'), error(401, 'unauthorized')],
      });

      await startSession();
      expect(getSession().status).toBe('unknown');
      await vi.advanceTimersByTimeAsync(2000);

      expect(getSession()).toEqual({ status: 'anonymous' });
    } finally {
      vi.useRealTimers();
    }
  });

  test('a login while the startup refresh waits to try again stops the retry', async () => {
    vi.useFakeTimers();
    try {
      const server = fakeApi({ 'POST /api/auth/refresh': error(429, 'rate_limited') });

      await startSession();
      startSessionWith(tokenResponse('from-login'));
      await vi.advanceTimersByTimeAsync(60_000);

      expect(server.count('POST /api/auth/refresh')).toBe(1);
      expect(getAccessToken()).toBe('from-login');
    } finally {
      vi.useRealTimers();
    }
  });

  test('until the startup refresh answers, the session is unknown', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    fakeApi({
      'POST /api/auth/refresh': async () => {
        await answered;
        return Response.json(tokenResponse('t'));
      },
    });

    const started = startSession();
    expect(getSession()).toEqual({ status: 'unknown' });
    answer();
    await started;

    expect(getSession()).toEqual({ status: 'authenticated', user: ada });
  });

  // A page opened by a reload asks right away; sent before the startup refresh answers it would go
  // without the token and get the guest's answer (a cinema the user blocked, their own cinema as a
  // visitor's), which the page keeps.
  test('a request made while the startup refresh answers waits for it and carries the token', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    const server = fakeApi({
      'POST /api/auth/refresh': async () => {
        await answered;
        return Response.json(tokenResponse('t'));
      },
      'GET /api/profiles/deniz': json({ username: 'deniz' }),
    });

    const started = startSession();
    const lobby = api('/api/profiles/deniz');
    await Promise.resolve();
    expect(server.count('GET /api/profiles/deniz')).toBe(0);
    answer();
    await started;
    await lobby;

    const [call] = server.calls('GET /api/profiles/deniz');
    expect(authorization(call.init)).toBe('Bearer t');
  });

  test('a request while the startup refresh waits to try again is not held back', async () => {
    vi.useFakeTimers();
    try {
      const server = fakeApi({
        'POST /api/auth/refresh': [error(503, 'unavailable'), json(tokenResponse('t'))],
        'GET /api/films': json([]),
      });
      await startSession();

      await api('/api/films');

      expect(server.count('GET /api/films')).toBe(1);
    } finally {
      vi.useRealTimers();
    }
  });

  test('a login that answers before the startup refresh keeps its session', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    fakeApi({
      'POST /api/auth/refresh': async () => {
        await answered;
        return error(401, 'unauthorized')();
      },
    });

    const started = startSession();
    startSessionWith(tokenResponse('from-login'));
    answer();
    await started;

    expect(getSession()).toEqual({ status: 'authenticated', user: ada });
    expect(getAccessToken()).toBe('from-login');
  });

  test('a refresh still in flight when the user logs out does not sign them back in', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    fakeApi({
      'POST /api/auth/refresh': async () => {
        await answered;
        return Response.json(tokenResponse('late'));
      },
    });
    signIn('old', ada);

    const refreshing = refreshSession();
    signOutLocally();
    answer();
    await refreshing;

    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(getAccessToken()).toBeNull();
  });

  test('a refused refresh after a logout elsewhere keeps the reason for Log in', async () => {
    fakeApi({ 'POST /api/auth/refresh': error(401, 'unauthorized') });
    signIn('t', ada);
    new FakeChannel('solaris-session').postMessage({ type: 'logged-out' });
    expect(getSession()).toEqual({ status: 'anonymous', ended: 'other-tab' });

    await refreshSession();

    expect(getSession()).toEqual({ status: 'anonymous', ended: 'other-tab' });
  });

  test('a session knows when its access token is about to expire', () => {
    vi.useFakeTimers();
    startSessionWith({ ...tokenResponse('t'), expires_in: 900 });
    expect(accessTokenExpiresSoon()).toBe(false);

    vi.advanceTimersByTime(850_000);
    expect(accessTokenExpiresSoon()).toBe(true);
    vi.useRealTimers();
  });

  test('the access token is never written to browser storage', async () => {
    const setItem = vi.spyOn(Storage.prototype, 'setItem');
    fakeApi({
      'POST /api/auth/refresh': json({ access_token: 'secret' }),
      'GET /api/films': json([]),
    });

    await startSession();
    await api('/api/films');

    expect(setItem).not.toHaveBeenCalled();
    expect(JSON.stringify({ ...localStorage, ...sessionStorage })).not.toContain('secret');
  });
});

describe('logging out', () => {
  test('log out ends the server session with the cookie, forgets the token and tells other tabs', async () => {
    startSessionWith(tokenResponse('t'));
    const otherTab = new FakeChannel('solaris-session');
    const heard: unknown[] = [];
    otherTab.onmessage = (event) => heard.push(event.data);
    const server = fakeApi({ 'POST /api/auth/logout': () => new Response(null, { status: 204 }) });

    await logOut();

    const [{ init }] = server.calls('POST /api/auth/logout');
    expect(init.credentials).toBe('same-origin');
    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(getAccessToken()).toBeNull();
    expect(heard).toEqual([{ type: 'logged-out' }]);
  });

  test('log out forgets the session even when the server cannot be reached', async () => {
    startSessionWith(tokenResponse('t'));
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));

    await logOut();

    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(getAccessToken()).toBeNull();
  });

  // SR-62: the refresh cookie is HttpOnly, so only the server's answer clears it. A logout the
  // server did not complete is remembered (never a token) and sent again before any refresh, so
  // the next page load cannot sign the same user back in.
  test.each([
    ['a server error', () => new Response(null, { status: 503 })],
    ['a proxy error', () => new Response(null, { status: 502 })],
    ['a rate limit', error(429, 'rate_limited', 'too many', { 'Retry-After': '3' })],
    ['no connection', () => Promise.reject(new TypeError('Failed to fetch'))],
  ] as const)(
    'a logout refused with %s is sent again before the next startup, which does not refresh',
    async (_name, refused) => {
      startSessionWith(tokenResponse('t'));
      const keys: string[] = [];
      const server = fakeApi({
        'POST /api/auth/logout': [
          () => (keys.push('logout'), refused()),
          () => (keys.push('logout'), new Response(null, { status: 204 })),
        ],
        'POST /api/auth/refresh': () => (
          keys.push('refresh'),
          Response.json(tokenResponse('back'))
        ),
      });

      await logOut();
      expect(getSession()).toEqual({ status: 'anonymous' });
      expect(JSON.stringify({ ...localStorage })).not.toContain('"t"');

      // The next page load: the pending logout goes first, and nobody is signed back in.
      await startSession();
      expect(keys).toEqual(['logout', 'logout']);
      expect(server.count('POST /api/auth/refresh')).toBe(0);
      expect(getSession()).toEqual({ status: 'anonymous' });
      expect(getAccessToken()).toBeNull();

      // Done now: the load after that refreshes as usual.
      await startSession();
      expect(keys).toEqual(['logout', 'logout', 'refresh']);
    },
  );

  test.each([
    ['204', 204],
    ['401 (no session left)', 401],
  ] as const)(
    'a logout answered %s is complete: the next startup only refreshes',
    async (_n, status) => {
      startSessionWith(tokenResponse('t'));
      const server = fakeApi({
        'POST /api/auth/logout': () => new Response(null, { status }),
        'POST /api/auth/refresh': error(401, 'unauthorized'),
      });

      await logOut();
      await startSession();

      expect(server.count('POST /api/auth/logout')).toBe(1);
      expect(server.count('POST /api/auth/refresh')).toBe(1);
      expect(localStorage.length).toBe(0);
    },
  );

  test('a pending logout that fails again stays pending, anonymous and without a refresh', async () => {
    startSessionWith(tokenResponse('t'));
    const server = fakeApi({
      'POST /api/auth/logout': () => new Response(null, { status: 503 }),
      'POST /api/auth/refresh': json(tokenResponse('back')),
    });
    await logOut();

    await startSession();
    expect(getSession()).toEqual({ status: 'anonymous' });
    await startSession();

    expect(server.count('POST /api/auth/logout')).toBe(3);
    expect(server.count('POST /api/auth/refresh')).toBe(0);
    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(getAccessToken()).toBeNull();
  });

  test('while a logout is pending, a refresh from anywhere sends the logout instead', async () => {
    startSessionWith(tokenResponse('t'));
    const server = fakeApi({
      'POST /api/auth/logout': [
        () => new Response(null, { status: 503 }),
        () => new Response(null, { status: 204 }),
      ],
      'POST /api/auth/refresh': json(tokenResponse('back')),
    });
    await logOut();

    await expect(refreshSession()).resolves.toBeInstanceOf(ApiError);

    expect(server.count('POST /api/auth/logout')).toBe(2);
    expect(server.count('POST /api/auth/refresh')).toBe(0);
    expect(getAccessToken()).toBeNull();
  });

  test('a login clears a pending logout: its new cookie is refreshed as usual', async () => {
    startSessionWith(tokenResponse('t'));
    const server = fakeApi({
      'POST /api/auth/logout': () => new Response(null, { status: 503 }),
      'POST /api/auth/refresh': json(tokenResponse('again')),
    });
    await logOut();

    startSessionWith(tokenResponse('from-login'));
    await startSession();

    expect(server.count('POST /api/auth/logout')).toBe(1);
    expect(server.count('POST /api/auth/refresh')).toBe(1);
    expect(getAccessToken()).toBe('again');
  });

  test('ending the session after "log out of all devices" or a deletion tells other tabs', () => {
    startSessionWith(tokenResponse('t'));
    const otherTab = new FakeChannel('solaris-session');
    const heard: unknown[] = [];
    otherTab.onmessage = (event) => heard.push(event.data);

    endSession();

    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(heard).toEqual([{ type: 'logged-out' }]);
  });

  test('the live connection closing first does not hide that it was another tab (WID-001)', async () => {
    fakeApi({ 'POST /api/auth/refresh': json(tokenResponse('t')) });
    await startSession();

    // The server closes this tab's connection (4001) before the other tab has its answer.
    sessionRevoked();
    expect(getSession()).toEqual({ status: 'anonymous', ended: 'elsewhere' });
    new FakeChannel('solaris-session').postMessage({ type: 'logged-out' });

    expect(getSession()).toEqual({ status: 'anonymous', ended: 'other-tab' });
  });

  test("another tab's logout gives no reason to a tab that logged out itself (WID-001)", async () => {
    fakeApi({
      'POST /api/auth/refresh': json(tokenResponse('t')),
      'POST /api/auth/logout': () => {
        // This tab's own logout also closes its live connection, before the answer.
        sessionRevoked();
        return new Response(null, { status: 204 });
      },
    });
    await startSession();
    await logOut();
    expect(getSession()).toEqual({ status: 'anonymous' });

    new FakeChannel('solaris-session').postMessage({ type: 'logged-out' });

    expect(getSession()).toEqual({ status: 'anonymous' });
  });

  test('a logout in another tab signs this tab out and says why', async () => {
    fakeApi({ 'POST /api/auth/refresh': json(tokenResponse('t')) });
    await startSession();

    new FakeChannel('solaris-session').postMessage({ type: 'logged-out' });

    expect(getSession()).toEqual({ status: 'anonymous', ended: 'other-tab' });
    expect(getAccessToken()).toBeNull();
  });

  test('a message that is not a logout changes nothing', async () => {
    fakeApi({ 'POST /api/auth/refresh': json(tokenResponse('t')) });
    await startSession();

    new FakeChannel('solaris-session').postMessage({ type: 'something-else' });
    new FakeChannel('solaris-session').postMessage('logged-out');

    expect(getSession()).toEqual({ status: 'authenticated', user: ada });
  });
});
