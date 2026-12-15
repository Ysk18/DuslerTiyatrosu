import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter, Outlet, type RouteObject } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import {
  getSession,
  markSuspended,
  signOutLocally,
  startSession,
  startSessionWith,
} from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import RequireLogin from './RequireLogin.tsx';
import { empty, FakeChannel, fakeApi, json, tokenResponse, user } from './testing.ts';

function renderAt(path: string, routes: RouteObject[] = appRoutes) {
  const router = createMemoryRouter(routes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

/** A protected page and a stand-in Log in page, to test the guard alone. */
const guarded: RouteObject[] = [
  {
    path: '/',
    element: <Outlet />,
    children: [
      { element: <RequireLogin />, children: [{ path: 'rooms', element: <p>Your rooms</p> }] },
      { path: 'login', element: <p>Log in page</p> },
    ],
  },
];

const health = { 'GET /api/health': json({ status: 'ok', database: 'ok' }) };

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('protected routes', () => {
  test('a guest who opens a page that needs login goes to Log in, with the page in next', async () => {
    const router = renderAt('/rooms?tab=mine', guarded);

    expect(await screen.findByText('Log in page')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/login');
    expect(new URLSearchParams(router.state.location.search).get('next')).toBe('/rooms?tab=mine');
  });

  test('a signed-in user sees the page', async () => {
    startSessionWith(tokenResponse('t'));

    renderAt('/rooms', guarded);

    expect(await screen.findByText('Your rooms')).toBeInTheDocument();
  });

  test('after a reload, the page waits for the refresh instead of sending to Log in', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    fakeApi({
      'POST /api/auth/refresh': async () => {
        await answered;
        return Response.json(tokenResponse('t'));
      },
    });
    const started = startSession();

    const router = renderAt('/rooms', guarded);
    expect(screen.queryByText('Log in page')).not.toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/rooms');

    await act(async () => {
      answer();
      await started;
    });
    expect(await screen.findByText('Your rooms')).toBeInTheDocument();
  });

  test('a logout in another tab moves a protected page to Log in', async () => {
    fakeApi({ 'POST /api/auth/refresh': json(tokenResponse('t')) });
    await startSession();
    const router = renderAt('/rooms', guarded);
    expect(await screen.findByText('Your rooms')).toBeInTheDocument();

    act(() => new FakeChannel('solaris-session').postMessage({ type: 'logged-out' }));

    expect(await screen.findByText('Log in page')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?next=%2Frooms');
  });
});

describe('the root address', () => {
  test('a guest gets the landing page, not Home', async () => {
    fakeApi(health);

    renderAt('/');

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(screen.queryByTestId('W-HOME-01')).not.toBeInTheDocument();
  });

  test('a signed-in user gets Home', async () => {
    fakeApi(health);
    startSessionWith(tokenResponse('t'));

    renderAt('/');

    expect(await screen.findByTestId('W-HOME-01')).toBeInTheDocument();
    expect(screen.queryByTestId('W-AUTH-01')).not.toBeInTheDocument();
  });
});

describe('the header', () => {
  test('offers Log in and Create account to guests', async () => {
    fakeApi(health);

    renderAt('/');

    const header = await screen.findByRole('banner');
    expect(within(header).getByTestId('W-SYSTEM-05.log-in')).toHaveAttribute('href', '/login');
    expect(within(header).getByRole('link', { name: 'Create account' })).toHaveAttribute(
      'href',
      '/register',
    );
  });

  test('Log in from a public page comes back to it', async () => {
    renderAt('/no/such/page');

    const header = await screen.findByRole('banner');
    expect(within(header).getByRole('link', { name: 'Log in' })).toHaveAttribute(
      'href',
      '/login?next=%2Fno%2Fsuch%2Fpage',
    );
  });

  test('shows a signed-in user their menu: My cinema, Settings, Log out', async () => {
    fakeApi(health);
    startSessionWith(tokenResponse('t'));
    renderAt('/');

    const header = await screen.findByRole('banner');
    expect(within(header).queryByRole('link', { name: 'Log in' })).not.toBeInTheDocument();
    await userEvent.click(within(header).getByRole('button', { name: 'Account menu, @ada' }));

    expect(within(header).getByRole('link', { name: 'My cinema' })).toHaveAttribute(
      'href',
      '/u/ada',
    );
    expect(within(header).getByRole('link', { name: 'Settings' })).toHaveAttribute(
      'href',
      '/settings/account',
    );
    expect(within(header).getByTestId('W-SYSTEM-05.log-out')).toBeInTheDocument();
  });

  test('Log out ends the session and shows the landing page', async () => {
    const server = fakeApi({ ...health, 'POST /api/auth/logout': empty(204) });
    startSessionWith(tokenResponse('t'));
    const router = renderAt('/');
    const header = await screen.findByRole('banner');
    await userEvent.click(within(header).getByRole('button', { name: 'Account menu, @ada' }));

    await userEvent.click(within(header).getByRole('button', { name: 'Log out' }));

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(server.count('POST /api/auth/logout')).toBe(1);
    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(router.state.location.pathname).toBe('/');
  });

  test('Escape closes the menu', async () => {
    fakeApi(health);
    startSessionWith(tokenResponse('t', user({ username: 'grace' })));
    renderAt('/');
    const header = await screen.findByRole('banner');
    const menuButton = within(header).getByRole('button', { name: 'Account menu, @grace' });

    await userEvent.click(menuButton);
    await userEvent.keyboard('{Escape}');

    expect(within(header).queryByRole('link', { name: 'Settings' })).not.toBeInTheDocument();
    expect(menuButton).toHaveAttribute('aria-expanded', 'false');
  });
});

describe('a suspended account', () => {
  test('replaces the whole app, header included, with the suspended screen', async () => {
    markSuspended();

    renderAt('/rooms');

    expect(await screen.findByTestId('W-AUTH-09')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Your account is suspended' })).toBeInTheDocument();
    expect(screen.queryByRole('banner')).not.toBeInTheDocument();
  });

  test('Log out leaves the suspended screen for the landing page', async () => {
    const server = fakeApi({ ...health, 'POST /api/auth/logout': empty(204) });
    markSuspended();
    renderAt('/');

    await userEvent.click(await screen.findByTestId('W-AUTH-09.log-out'));

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(server.count('POST /api/auth/logout')).toBe(1);
  });
});
