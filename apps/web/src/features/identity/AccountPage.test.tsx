import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { getSession, signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { empty, FakeChannel, failure, fakeApi, json, tokenResponse, user } from './testing.ts';

function renderAccount(me: Schemas['Me'] = user()) {
  startSessionWith(tokenResponse('t', me));
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/settings/account'] });
  render(<RouterProvider router={router} />);
  return router;
}

const meRoute = (me: Schemas['Me'] = user()) => ({ 'GET /api/auth/me': json(me) });

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('W-ACCOUNT-01 · Account', () => {
  test('a guest is sent to Log in and comes back here afterwards', async () => {
    const router = createMemoryRouter(appRoutes, { initialEntries: ['/settings/account'] });
    render(<RouterProvider router={router} />);

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?next=%2Fsettings%2Faccount');
  });

  test('/settings opens the Account section', async () => {
    fakeApi(meRoute());
    startSessionWith(tokenResponse('t'));
    const router = createMemoryRouter(appRoutes, { initialEntries: ['/settings'] });
    render(<RouterProvider router={router} />);

    expect(await screen.findByTestId('W-ACCOUNT-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/account');
  });

  test('shows the e-mail (read-only), the username and the sign-in actions, without passkeys or Google', async () => {
    fakeApi(meRoute());
    renderAccount();

    const page = await screen.findByTestId('W-ACCOUNT-01');
    expect(within(page).getByRole('heading', { level: 1, name: 'Account' })).toBeInTheDocument();
    expect(within(page).getByTestId('W-ACCOUNT-01.email')).toHaveTextContent('ada@solaris.test');
    expect(within(page).getByText("Your e-mail can't be changed.")).toBeInTheDocument();
    expect(within(page).getByTestId('W-ACCOUNT-01.username')).toHaveTextContent('@ada');
    expect(within(page).getByTestId('W-ACCOUNT-01.change-password')).toBeInTheDocument();
    expect(within(page).queryByText(/passkey/i)).not.toBeInTheDocument();
    expect(within(page).queryByText(/google/i)).not.toBeInTheDocument();
    const nav = screen.getByRole('navigation', { name: 'Settings' });
    expect(within(nav).getByRole('link', { name: 'Account' })).toHaveAttribute(
      'aria-current',
      'page',
    );
    expect(within(nav).getByRole('link', { name: 'Region' })).toHaveAttribute(
      'href',
      '/settings/region',
    );
  });

  test('the account is read fresh even after the access token expired', async () => {
    fakeApi({
      'GET /api/auth/me': [failure(401, 'unauthorized'), json(user({ username: 'ada_r' }))],
      'POST /api/auth/refresh': json(tokenResponse('fresh')),
    });
    renderAccount();

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-ACCOUNT-01.username')).toHaveTextContent('@ada_r'),
    );
  });

  test('the account is read fresh from /api/auth/me', async () => {
    fakeApi(meRoute(user({ username: 'ada_l' })));
    renderAccount();

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-ACCOUNT-01.username')).toHaveTextContent('@ada_l'),
    );
  });

  describe('change username', () => {
    test('saves the new username everywhere in the app', async () => {
      const server = fakeApi({
        ...meRoute(),
        'PATCH /api/users/me/username': json(user({ username: 'ada_lovelace' })),
      });
      renderAccount();

      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-username'));
      const field = screen.getByLabelText('New username');
      await userEvent.clear(field);
      await userEvent.type(field, 'ada_lovelace');
      await userEvent.click(screen.getByTestId('W-ACCOUNT-01.save-username'));

      await vi.waitFor(() =>
        expect(screen.getByTestId('W-ACCOUNT-01.username')).toHaveTextContent('@ada_lovelace'),
      );
      expect(server.bodies('PATCH /api/users/me/username')).toEqual([{ username: 'ada_lovelace' }]);
      expect(getSession()).toMatchObject({ user: { username: 'ada_lovelace' } });
      expect(screen.getByRole('button', { name: '@ada_lovelace' })).toBeInTheDocument();
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });

    test('a taken username stays in the dialog with the reason', async () => {
      fakeApi({
        ...meRoute(),
        'PATCH /api/users/me/username': failure(409, 'conflict', 'that username is taken'),
      });
      renderAccount();

      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-username'));
      const field = screen.getByLabelText('New username');
      await userEvent.clear(field);
      await userEvent.type(field, 'grace');
      await userEvent.click(screen.getByTestId('W-ACCOUNT-01.save-username'));

      expect(await screen.findByTestId('W-ACCOUNT-01.new-username-error')).toHaveTextContent(
        'That username is taken.',
      );
      expect(screen.getByRole('dialog')).toBeInTheDocument();
    });
  });

  describe('W-ACCOUNT-02 · Change password', () => {
    async function openAndFill(current: string, next: string) {
      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-password'));
      const dialog = screen.getByTestId('W-ACCOUNT-02');
      expect(within(dialog).getByRole('heading', { name: 'Change password' })).toBeVisible();
      expect(
        within(dialog).getByText('Changing it logs you out on every other device.'),
      ).toBeVisible();
      if (current) await userEvent.type(within(dialog).getByLabelText('Current password'), current);
      await userEvent.type(within(dialog).getByLabelText('New password'), next);
      await userEvent.click(within(dialog).getByTestId('W-ACCOUNT-02.change-password'));
      return dialog;
    }

    test('changes it and says the other devices were logged out', async () => {
      const server = fakeApi({ ...meRoute(), 'POST /api/auth/password/change': empty(204) });
      renderAccount();

      await openAndFill('old password 123', 'projector velvet harbour');

      expect(await screen.findByRole('status')).toHaveTextContent(
        'Password changed. Other devices were logged out.',
      );
      expect(screen.queryByTestId('W-ACCOUNT-02')).not.toBeInTheDocument();
      expect(server.bodies('POST /api/auth/password/change')).toEqual([
        { current_password: 'old password 123', new_password: 'projector velvet harbour' },
      ]);
      expect(getSession()).toMatchObject({ status: 'authenticated' });
    });

    test('a wrong current password is shown under it, and the user stays logged in', async () => {
      const server = fakeApi({
        ...meRoute(),
        'POST /api/auth/password/change': failure(401, 'unauthorized'),
        'POST /api/auth/refresh': json(tokenResponse('t2')),
      });
      renderAccount();

      await openAndFill('not my password', 'projector velvet harbour');

      expect(await screen.findByTestId('W-ACCOUNT-02.current-password-error')).toHaveTextContent(
        'Your current password is incorrect.',
      );
      expect(getSession()).toMatchObject({ status: 'authenticated' });
      // Sent once: every attempt counts against the limit of 5 per 15 minutes.
      expect(server.count('POST /api/auth/password/change')).toBe(1);
      expect(server.count('POST /api/auth/refresh')).toBe(0);
    });

    test('an empty current password asks for it, without sending anything', async () => {
      const server = fakeApi(meRoute());
      renderAccount();

      await openAndFill('', 'projector velvet harbour');

      expect(await screen.findByTestId('W-ACCOUNT-02.current-password-error')).toHaveTextContent(
        'Enter your current password.',
      );
      expect(server.count('POST /api/auth/password/change')).toBe(0);
    });

    test('an access token about to expire is refreshed before the change is sent', async () => {
      const server = fakeApi({
        ...meRoute(),
        'POST /api/auth/password/change': empty(204),
        'POST /api/auth/refresh': json(tokenResponse('fresh')),
      });
      startSessionWith({ ...tokenResponse('stale'), expires_in: 30 });
      render(
        <RouterProvider
          router={createMemoryRouter(appRoutes, { initialEntries: ['/settings/account'] })}
        />,
      );

      await openAndFill('old password 123', 'projector velvet harbour');

      expect(await screen.findByRole('status')).toHaveTextContent('Password changed.');
      const [change] = server.calls('POST /api/auth/password/change');
      expect(new Headers(change.init.headers).get('Authorization')).toBe('Bearer fresh');
      expect(server.count('POST /api/auth/password/change')).toBe(1);
    });

    test('a weak new password: the reason goes under the new password', async () => {
      fakeApi({
        ...meRoute(),
        'POST /api/auth/password/change': failure(422, 'validation', 'password is too weak'),
      });
      renderAccount();

      await openAndFill('old password 123', 'aaaaaaaaaaaa');

      expect(await screen.findByTestId('W-ACCOUNT-02.new-password-error')).toHaveTextContent(
        'Password is too weak.',
      );
    });

    test('Escape closes the dialog and gives the focus back', async () => {
      fakeApi(meRoute());
      renderAccount();
      const opener = await screen.findByTestId('W-ACCOUNT-01.change-password');

      await userEvent.click(opener);
      expect(within(screen.getByRole('dialog')).getByLabelText('Current password')).toHaveFocus();
      await userEvent.keyboard('{Escape}');

      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
      expect(opener).toHaveFocus();
    });

    test('an account without a password is offered a link to set one instead', async () => {
      const noPassword = user({ has_password: false, google_linked: true });
      const server = fakeApi({
        ...meRoute(noPassword),
        'POST /api/auth/password/forgot': empty(202),
      });
      renderAccount(noPassword);

      const page = await screen.findByTestId('W-ACCOUNT-01');
      expect(within(page).queryByTestId('W-ACCOUNT-01.change-password')).not.toBeInTheDocument();
      await userEvent.click(within(page).getByTestId('W-ACCOUNT-01.set-password'));

      expect(await screen.findByRole('status')).toHaveTextContent(
        "We'll e-mail you a link to set a password.",
      );
      expect(server.bodies('POST /api/auth/password/forgot')).toEqual([
        { email: 'ada@solaris.test' },
      ]);
    });
  });

  describe('sessions', () => {
    test('Log out ends this browser only', async () => {
      const server = fakeApi({ ...meRoute(), 'POST /api/auth/logout': empty(204) });
      const router = renderAccount();

      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.log-out'));

      expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
      expect(server.count('POST /api/auth/logout')).toBe(1);
      expect(router.state.location.pathname).toBe('/');
    });

    test('Log out of all devices asks first, then ends every session and goes to the landing page', async () => {
      const otherTab = new FakeChannel('solaris-session');
      const heard: unknown[] = [];
      otherTab.onmessage = (event) => heard.push(event.data);
      const server = fakeApi({ ...meRoute(), 'POST /api/auth/logout-all': empty(204) });
      const router = renderAccount();

      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.log-out-everywhere'));
      const dialog = screen.getByRole('dialog', { name: 'Log out of all devices?' });
      expect(dialog).toHaveTextContent(
        "You'll be logged out everywhere, including this browser. Log back in with your password.",
      );
      expect(server.count('POST /api/auth/logout-all')).toBe(0);
      await userEvent.click(within(dialog).getByRole('button', { name: 'Log out everywhere' }));

      expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
      expect(server.count('POST /api/auth/logout-all')).toBe(1);
      expect(router.state.location.pathname).toBe('/');
      expect(getSession()).toEqual({ status: 'anonymous' });
      expect(heard).toEqual([{ type: 'logged-out' }]);
    });

    test('Cancel keeps everyone logged in', async () => {
      const server = fakeApi(meRoute());
      renderAccount();

      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.log-out-everywhere'));
      await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));

      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
      expect(server.count('POST /api/auth/logout-all')).toBe(0);
    });
  });

  describe('delete account', () => {
    async function openDelete() {
      await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.delete-account'));
      return screen.getByRole('dialog', { name: 'Delete your account?' });
    }

    test('asks for the password, deletes, and the landing page says so', async () => {
      const server = fakeApi({ ...meRoute(), 'DELETE /api/auth/account': empty(204) });
      const router = renderAccount();

      const dialog = await openDelete();
      expect(dialog).toHaveTextContent(
        "Your cinema, diary, ratings, reviews, lists, matches and messages are deleted now. This can't be undone. Rooms you own pass to another member.",
      );
      expect(dialog).toHaveTextContent('Enter your password to confirm.');
      await userEvent.type(within(dialog).getByLabelText('Password'), 'my password 123');
      await userEvent.click(within(dialog).getByRole('button', { name: 'Delete account' }));

      expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
      expect(screen.getByRole('status')).toHaveTextContent('Your account was deleted.');
      expect(router.state.location.pathname).toBe('/');
      // Shown once: a reload or Back does not say it again.
      await vi.waitFor(() => expect(router.state.location.state).toBeNull());
      expect(server.bodies('DELETE /api/auth/account')).toEqual([{ password: 'my password 123' }]);
      expect(getSession()).toEqual({ status: 'anonymous' });
    });

    test('a wrong password deletes nothing and says so', async () => {
      fakeApi({
        ...meRoute(),
        'DELETE /api/auth/account': failure(422, 'validation', 'wrong password'),
      });
      renderAccount();

      const dialog = await openDelete();
      await userEvent.type(within(dialog).getByLabelText('Password'), 'not it at all');
      await userEvent.click(within(dialog).getByRole('button', { name: 'Delete account' }));

      expect(await within(dialog).findByRole('alert')).toHaveTextContent(
        'Your password is incorrect. Nothing was deleted.',
      );
      expect(getSession()).toMatchObject({ status: 'authenticated' });
    });

    test('an account without a password confirms with its username, never a password', async () => {
      const noPassword = user({ has_password: false, google_linked: true });
      const server = fakeApi({
        ...meRoute(noPassword),
        'DELETE /api/auth/account': failure(422, 'validation', 'the username does not match'),
      });
      renderAccount(noPassword);

      const dialog = await openDelete();
      expect(dialog).toHaveTextContent('Type your username to confirm.');
      expect(within(dialog).queryByLabelText('Password')).not.toBeInTheDocument();
      await userEvent.type(within(dialog).getByLabelText('Username'), 'adaa');
      await userEvent.click(within(dialog).getByRole('button', { name: 'Delete account' }));

      expect(await within(dialog).findByRole('alert')).toHaveTextContent(
        "The username doesn't match. Nothing was deleted.",
      );
      expect(server.bodies('DELETE /api/auth/account')).toEqual([{ username: 'adaa' }]);
    });

    test('too many attempts says how many minutes to wait', async () => {
      fakeApi({
        ...meRoute(),
        'DELETE /api/auth/account': failure(429, 'rate_limited', 'too many requests', {
          'Retry-After': '600',
        }),
      });
      renderAccount();

      const dialog = await openDelete();
      await userEvent.type(within(dialog).getByLabelText('Password'), 'my password 123');
      await userEvent.click(within(dialog).getByRole('button', { name: 'Delete account' }));

      expect(await within(dialog).findByRole('alert')).toHaveTextContent(
        'Too many attempts. Try again in 10 minutes.',
      );
    });

    test('a wait of a minute or less says "1 minute"', async () => {
      fakeApi({
        ...meRoute(),
        'DELETE /api/auth/account': failure(429, 'rate_limited', 'too many requests', {
          'Retry-After': '45',
        }),
      });
      renderAccount();

      const dialog = await openDelete();
      await userEvent.type(within(dialog).getByLabelText('Password'), 'my password 123');
      await userEvent.click(within(dialog).getByRole('button', { name: 'Delete account' }));

      expect(await within(dialog).findByRole('alert')).toHaveTextContent(
        'Too many attempts. Try again in 1 minute.',
      );
    });

    test('an Admin cannot delete their account, and is told why', async () => {
      const admin = user({ role: 'admin' });
      fakeApi(meRoute(admin));
      renderAccount(admin);

      const button = await screen.findByTestId('W-ACCOUNT-01.delete-account');
      expect(button).toHaveAttribute('aria-disabled', 'true');
      expect(
        screen.getByText("You're an Admin. Another Admin has to remove your Admin role first."),
      ).toBeInTheDocument();
      await userEvent.click(button);
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });
  });
});
