import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { StrictMode } from 'react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import {
  getAccessToken,
  getSession,
  signOutLocally,
  startSession,
  startSessionWith,
} from '../api/session.ts';
import { appRoutes } from '../app/router.tsx';
import { redeemHandoffCode } from './handoff.ts';
import { FakeChannel, empty, failure, fakeApi, json, tokenResponse, user } from '../test/api.ts';

/** Like `main.tsx`: StrictMode runs effects twice, and the code must still be sent once. */
function renderAt(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(
    <StrictMode>
      <RouterProvider router={router} />
    </StrictMode>,
  );
  return router;
}

/** The cinema page the statistics live on (`features/profile`), answered loosely. */
const cinema = {
  'GET /api/profiles/ada': failure(404, 'not_found'),
};

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('redeemHandoffCode', () => {
  test('a valid code starts a web session with the user', async () => {
    const server = fakeApi({ 'POST /api/auth/web-handoff/redeem': json(tokenResponse('web-1')) });

    await expect(redeemHandoffCode('code-1')).resolves.toBe('signed-in');

    expect(server.bodies('POST /api/auth/web-handoff/redeem')).toEqual([{ code: 'code-1' }]);
    expect(server.calls('POST /api/auth/web-handoff/redeem')[0].init.credentials).toBe(
      'same-origin',
    );
    expect(getSession()).toEqual({ status: 'authenticated', user: user() });
    expect(getAccessToken()).toBe('web-1');
  });

  test('waits for a startup refresh in flight, so its answer cannot replace the session', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    const server = fakeApi({
      'POST /api/auth/refresh': async () => {
        await answered;
        return Response.json({ error: { code: 'unauthorized', message: 'x' } }, { status: 401 });
      },
      'POST /api/auth/web-handoff/redeem': json(tokenResponse('web-1')),
    });
    const started = startSession();

    const redeemed = redeemHandoffCode('code-1');
    await Promise.resolve();
    expect(server.count('POST /api/auth/web-handoff/redeem')).toBe(0);
    answer();
    await started;

    await expect(redeemed).resolves.toBe('signed-in');
    expect(getAccessToken()).toBe('web-1');
  });

  // SR-09 (#262): while the startup refresh failed only for now (a 429, a 5xx, no connection),
  // this browser may still hold a session. Sent without its bearer, the code would replace it.
  test.each([
    ['rate-limited', failure(429, 'rate_limited')],
    ['a server error', failure(503, 'internal')],
  ])('a startup refresh that is %s sends no code and is "failed"', async (_, refresh) => {
    const server = fakeApi({
      'POST /api/auth/refresh': refresh,
      'POST /api/auth/web-handoff/redeem': json(tokenResponse('web-1')),
    });
    await startSession();
    expect(getSession().status).toBe('unknown');

    await expect(redeemHandoffCode('code-1')).resolves.toBe('failed');

    expect(server.count('POST /api/auth/web-handoff/redeem')).toBe(0);
    expect(getAccessToken()).toBeNull();
  });

  // SR-09 (#262): a link from someone else's app must not log this browser out or plant
  // their session in it.
  test('a logged-in browser sends its session with the code and never logs out first', async () => {
    const server = fakeApi({
      'POST /api/auth/logout': empty(204),
      // The same user: a new access token for this session, no cookie.
      'POST /api/auth/web-handoff/redeem': json(
        tokenResponse('fresh', user({ username: 'grace' })),
      ),
    });
    startSessionWith(tokenResponse('old', user({ username: 'grace' })));

    await expect(redeemHandoffCode('code-2')).resolves.toBe('signed-in');

    expect(server.count('POST /api/auth/logout')).toBe(0);
    const [{ init }] = server.calls('POST /api/auth/web-handoff/redeem');
    expect(new Headers(init.headers).get('Authorization')).toBe('Bearer old');
    expect(getAccessToken()).toBe('fresh');
    expect(getSession()).toEqual({ status: 'authenticated', user: user({ username: 'grace' }) });
  });

  test("another user's code is refused and the browser keeps its own session", async () => {
    const server = fakeApi({
      'POST /api/auth/logout': empty(204),
      'POST /api/auth/web-handoff/redeem': failure(401, 'unauthorized'),
    });
    startSessionWith(tokenResponse('old', user({ username: 'grace' })));

    await expect(redeemHandoffCode('someone-elses')).resolves.toBe('expired');

    expect(server.count('POST /api/auth/logout')).toBe(0);
    expect(getAccessToken()).toBe('old');
    expect(getSession()).toEqual({ status: 'authenticated', user: user({ username: 'grace' }) });
  });

  test('a guest browser has no old session to end', async () => {
    const server = fakeApi({ 'POST /api/auth/web-handoff/redeem': json(tokenResponse('web-1')) });

    await expect(redeemHandoffCode('code-1')).resolves.toBe('signed-in');

    expect(server.count('POST /api/auth/logout')).toBe(0);
  });

  test('a used or expired code is "expired" and signs nobody in', async () => {
    fakeApi({ 'POST /api/auth/web-handoff/redeem': failure(401, 'unauthorized') });

    await expect(redeemHandoffCode('old')).resolves.toBe('expired');
    expect(getSession()).toEqual({ status: 'anonymous' });
  });

  test('a suspended account is "suspended"', async () => {
    fakeApi({ 'POST /api/auth/web-handoff/redeem': failure(403, 'account_suspended') });

    await expect(redeemHandoffCode('c')).resolves.toBe('suspended');
    expect(getSession()).toEqual({ status: 'suspended' });
  });

  test('no connection is "failed"', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));

    await expect(redeemHandoffCode('c')).resolves.toBe('failed');
  });
});

describe('/stats, opened from the app (FR-01.20)', () => {
  test('redeems the code once, removes it from the address and opens the statistics', async () => {
    const server = fakeApi({
      ...cinema,
      'POST /api/auth/web-handoff/redeem': json(tokenResponse('web-1')),
    });

    const router = renderAt('/stats#code=code-1');

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/ada'));
    expect(router.state.location.search).toBe('?tab=stats');
    expect(router.state.location.hash).toBe('');
    expect(server.bodies('POST /api/auth/web-handoff/redeem')).toEqual([{ code: 'code-1' }]);
    expect(getSession()).toMatchObject({ status: 'authenticated' });
  });

  // The Log in page (W-AUTH-02) is rebuilt by the identity area: its "You're in your browser"
  // line and the way back to /stats after logging in are tested there.
  test('a used or expired code asks to log in first, coming back to /stats', async () => {
    fakeApi({
      ...cinema,
      'POST /api/auth/web-handoff/redeem': failure(401, 'unauthorized'),
    });
    const router = renderAt('/stats#code=used');

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/login');
    expect(router.state.location.search).toBe('?next=%2Fstats');
    expect(router.state.location.hash).toBe('');
  });

  test('a logged-in user without a code goes straight to their statistics', async () => {
    fakeApi(cinema);
    startSessionWith(tokenResponse('t', user({ username: 'grace' })));

    const router = renderAt('/stats');

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/grace'));
    expect(router.state.location.search).toBe('?tab=stats');
  });

  test("a logged-in browser opened with another user's code stays logged in as itself", async () => {
    const server = fakeApi({
      ...cinema,
      'GET /api/profiles/grace': failure(404, 'not_found'),
      'POST /api/auth/web-handoff/redeem': failure(401, 'unauthorized'),
    });
    startSessionWith(tokenResponse('old', user({ username: 'grace' })));

    const router = renderAt('/stats#code=someone-elses');

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/grace'));
    expect(router.state.location.search).toBe('?tab=stats');
    expect(router.state.location.hash).toBe('');
    expect(server.count('POST /api/auth/logout')).toBe(0);
    expect(getAccessToken()).toBe('old');
  });

  test('a suspended account gets the suspended screen', async () => {
    fakeApi({ 'POST /api/auth/web-handoff/redeem': failure(403, 'account_suspended') });

    renderAt('/stats#code=c');

    expect(await screen.findByTestId('W-AUTH-09')).toBeInTheDocument();
  });

  test('no connection: the page says so and can try the same code again', async () => {
    const server = fakeApi({
      ...cinema,
      'POST /api/auth/web-handoff/redeem': [failure(503, 'unknown'), json(tokenResponse('t'))],
    });
    const router = renderAt('/stats#code=c-9');

    await userEvent.click(await screen.findByRole('button', { name: 'Try again' }));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/ada'));
    expect(server.bodies('POST /api/auth/web-handoff/redeem')).toEqual([
      { code: 'c-9' },
      { code: 'c-9' },
    ]);
  });
});
