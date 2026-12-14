import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { user } from '../identity/testing.ts';
import { admin, FakeChannel, fakeApi, screenIs, tokenResponse } from './testing.ts';

function renderAt(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

function adminCalls(api: ReturnType<typeof fakeApi>, keys: string[]) {
  return keys.reduce((sum, key) => sum + api.count(key), 0);
}

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
  screenIs({ width: 1440 });
});

afterEach(() => signOutLocally());

describe('the admin area', () => {
  test('a guest goes to Log in, and comes back to the admin area after it', async () => {
    const router = renderAt('/admin/users');

    await screen.findByTestId('W-AUTH-02');
    expect(router.state.location.pathname).toBe('/login');
    expect(new URLSearchParams(router.state.location.search).get('next')).toBe('/admin/users');
  });

  test.each(['user', 'moderator'] as const)(
    'a %s gets the not-found page and no admin request is sent',
    async (role) => {
      const api = fakeApi({});
      startSessionWith(tokenResponse('t', user({ role })));

      renderAt('/admin');

      expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
      expect(screen.queryByRole('navigation', { name: 'Staff' })).not.toBeInTheDocument();
      expect(
        adminCalls(api, ['GET /api/admin/statistics', 'GET /api/admin/users?page=1&per_page=25']),
      ).toBe(0);
    },
  );

  test('an Admin gets the staff area with its navigation', async () => {
    fakeApi({});
    startSessionWith(tokenResponse('t', admin()));

    renderAt('/admin');

    const nav = await screen.findByRole('navigation', { name: 'Staff' });
    expect(within(nav).getByRole('link', { name: 'Statistics' })).toHaveAttribute('href', '/admin');
    expect(within(nav).getByRole('link', { name: 'Users' })).toHaveAttribute(
      'href',
      '/admin/users',
    );
    expect(screen.getByText('Staff area · actions are logged')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Back to Solaris' })).toHaveAttribute('href', '/');
  });

  test('an unknown admin address is the not-found page', async () => {
    fakeApi({});
    startSessionWith(tokenResponse('t', admin()));

    renderAt('/admin/nothing-here');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});

describe('desktop only (W-SYSTEM-04)', () => {
  test('on a phone or tablet an Admin is asked to use a computer', async () => {
    const api = fakeApi({});
    screenIs({ touch: true, width: 1280 });
    startSessionWith(tokenResponse('t', admin()));

    renderAt('/admin/users');

    const gate = await screen.findByTestId('W-SYSTEM-04.admin-on-phone-or-tablet');
    expect(within(gate).getByRole('heading', { name: 'Use a computer' })).toBeInTheDocument();
    expect(
      within(gate).getByText(
        'The admin panel opens on a computer. Open solaris.app/admin on a laptop or desktop browser.',
      ),
    ).toBeInTheDocument();
    expect(within(gate).getByRole('link', { name: 'Back to Solaris' })).toHaveAttribute(
      'href',
      '/',
    );
    expect(api.count('GET /api/admin/users?page=1&per_page=25')).toBe(0);
  });

  test('in a window narrower than 1024 px an Admin is asked to make it wider', async () => {
    fakeApi({});
    screenIs({ width: 1000 });
    startSessionWith(tokenResponse('t', admin()));

    renderAt('/admin');

    const gate = await screen.findByTestId('W-SYSTEM-04.admin-window-too-narrow');
    expect(within(gate).getByRole('heading', { name: 'Make the window wider' })).toBeVisible();
    expect(
      within(gate).getByText(
        'Make the window wider to use the admin panel. It needs at least 1024 px.',
      ),
    ).toBeInTheDocument();
    expect(screen.queryByRole('navigation', { name: 'Staff' })).not.toBeInTheDocument();
  });

  test('a non-Admin on a phone still gets the not-found page, not the gate', async () => {
    fakeApi({});
    screenIs({ touch: true });
    startSessionWith(tokenResponse('t', user()));

    renderAt('/admin');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(screen.queryByTestId('W-SYSTEM-04.admin-on-phone-or-tablet')).not.toBeInTheDocument();
  });
});

describe('the account menu', () => {
  test('shows Admin for an Admin', async () => {
    fakeApi({});
    startSessionWith(tokenResponse('t', admin()));
    renderAt('/settings/account');

    await userEvent.click(await screen.findByTestId('W-SYSTEM-05.user-menu'));

    expect(screen.getByTestId('W-SYSTEM-05.admin')).toHaveAttribute('href', '/admin');
    expect(screen.getByTestId('W-SYSTEM-05.admin')).toHaveTextContent('Admin');
  });

  test.each(['user', 'moderator'] as const)('has no Admin entry for a %s', async (role) => {
    fakeApi({});
    startSessionWith(tokenResponse('t', user({ role })));
    renderAt('/settings/account');

    await userEvent.click(await screen.findByTestId('W-SYSTEM-05.user-menu'));

    expect(screen.getByTestId('W-SYSTEM-05.settings')).toBeInTheDocument();
    expect(screen.queryByTestId('W-SYSTEM-05.admin')).not.toBeInTheDocument();
  });
});
