import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { api } from './client.ts';
import { ApiError } from './errors.ts';
import { getSession, signIn, signOutLocally, startSession } from './session.ts';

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

beforeEach(() => {
  signOutLocally();
  // jsdom has no Web Locks; tests that need it stub it.
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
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
    expect(getSession()).toEqual({ status: 'anonymous' });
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
  test('on startup a valid refresh cookie signs the user in', async () => {
    fakeApi({ 'POST /api/auth/refresh': json({ access_token: 'from-cookie' }) });

    await startSession();

    expect(getSession()).toEqual({ status: 'authenticated' });
  });

  test('on startup no session, or no auth route yet, means anonymous', async () => {
    fakeApi({ 'POST /api/auth/refresh': [error(401, 'unauthorized'), error(404, 'not_found')] });

    await startSession();
    expect(getSession()).toEqual({ status: 'anonymous' });
    await startSession();
    expect(getSession()).toEqual({ status: 'anonymous' });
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
