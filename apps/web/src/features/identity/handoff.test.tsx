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
} from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { redeemHandoffCode } from './handoff.ts';
import { FakeChannel, failure, fakeApi, json, tokenResponse, user } from './testing.ts';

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

  test('a browser that is already logged in ends its old session on the server first', async () => {
    const order: string[] = [];
    fakeApi({
      'POST /api/auth/logout': () => {
        order.push('logout');
        return new Response(null, { status: 204 });
      },
      'POST /api/auth/web-handoff/redeem': () => {
        order.push('redeem');
        return Response.json(tokenResponse('web-2'));
      },
    });
    startSessionWith(tokenResponse('old', user({ username: 'grace' })));

    await expect(redeemHandoffCode('code-2')).resolves.toBe('signed-in');

    expect(order).toEqual(['logout', 'redeem']);
    expect(getAccessToken()).toBe('web-2');
    expect(getSession()).toEqual({ status: 'authenticated', user: user() });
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

  test('a used or expired code asks to log in first, then comes back to the statistics', async () => {
    fakeApi({
      ...cinema,
      'POST /api/auth/web-handoff/redeem': failure(401, 'unauthorized'),
      'POST /api/auth/login': json(tokenResponse('t')),
    });
    const router = renderAt('/stats#code=used');

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?next=%2Fstats');
    expect(router.state.location.hash).toBe('');
    expect(
      screen.getByText("You're in your browser. Close this tab to return to Solaris."),
    ).toBeInTheDocument();

    await userEvent.type(screen.getByTestId('W-AUTH-02.email'), 'ada@solaris.test');
    await userEvent.type(screen.getByTestId('W-AUTH-02.password'), 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/ada'));
    expect(router.state.location.search).toBe('?tab=stats');
  });

  test('a logged-in user without a code goes straight to their statistics', async () => {
    fakeApi(cinema);
    startSessionWith(tokenResponse('t', user({ username: 'grace' })));

    const router = renderAt('/stats');

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/grace'));
    expect(router.state.location.search).toBe('?tab=stats');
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
