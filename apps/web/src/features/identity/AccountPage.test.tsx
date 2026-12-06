import type { Schemas } from '@solaris/api-types';
import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { getSession, signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import {
  empty,
  FakeChannel,
  failure,
  fakeApi,
  fakeGoogle,
  fakeWebAuthn,
  json,
  passkeyChallenge,
  registrationJson,
  TEST_GOOGLE_CLIENT_ID,
  tokenResponse,
  user,
} from './testing.ts';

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

    test('an account without a password confirms with Google, never a password or its username', async () => {
      fakeGoogle('confirm-token');
      const noPassword = user({ has_password: false, google_linked: true });
      const server = fakeApi({
        ...meRoute(noPassword),
        'DELETE /api/auth/account': failure(422, 'validation', "couldn't confirm with Google"),
      });
      renderAccount(noPassword);

      const dialog = await openDelete();
      expect(dialog).toHaveTextContent('Sign in with Google again to confirm.');
      expect(within(dialog).queryByLabelText('Password')).not.toBeInTheDocument();
      expect(within(dialog).queryByLabelText('Username')).not.toBeInTheDocument();
      const remove = within(dialog).getByRole('button', { name: 'Delete account' });
      expect(remove).toBeDisabled();

      await userEvent.click(within(dialog).getByRole('button', { name: 'Continue with Google' }));
      expect(dialog).toHaveTextContent('Confirmed with Google.');
      await userEvent.click(remove);

      expect(await within(dialog).findByRole('alert')).toHaveTextContent(
        "Couldn't confirm with Google. Use the Google account connected to Solaris. Nothing was deleted.",
      );
      expect(server.bodies('DELETE /api/auth/account')).toEqual([
        { google_id_token: 'confirm-token' },
      ]);
    });

    test('an account without a password deletes after confirming with Google', async () => {
      fakeGoogle('confirm-token');
      const noPassword = user({ has_password: false, google_linked: true });
      fakeApi({ ...meRoute(noPassword), 'DELETE /api/auth/account': empty(204) });
      const router = renderAccount(noPassword);

      const dialog = await openDelete();
      await userEvent.click(within(dialog).getByRole('button', { name: 'Continue with Google' }));
      await userEvent.click(within(dialog).getByRole('button', { name: 'Delete account' }));

      expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
      expect(router.state.location.pathname).toBe('/');
      expect(getSession()).toEqual({ status: 'anonymous' });
    });

    test('without Google on this site, an account without a password sets one first', async () => {
      const noPassword = user({ has_password: false, google_linked: true });
      fakeApi(meRoute(noPassword));
      renderAccount(noPassword);

      const dialog = await openDelete();
      expect(dialog).toHaveTextContent(
        'Google sign-in is not available here. Set a password first, then confirm with it.',
      );
      expect(within(dialog).getByRole('button', { name: 'Delete account' })).toBeDisabled();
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

describe('W-ACCOUNT-01 · Connected accounts (Google)', () => {
  const linked = (overrides = {}) =>
    user({ google_linked: true, google_email: 'ada.films@gmail.test', ...overrides });

  test('shows the connected Google account; Disconnect removes it', async () => {
    fakeGoogle();
    const server = fakeApi({
      'GET /api/auth/me': [json(linked()), json(user())],
      'DELETE /api/auth/google/link': empty(204),
    });
    renderAccount(linked());

    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    expect(screen.getByText('CONNECTED ACCOUNTS')).toBeInTheDocument();
    expect(row).toHaveTextContent('Connected · ada.films@gmail.test');
    await userEvent.click(within(row).getByRole('button', { name: 'Disconnect' }));

    expect(await screen.findByRole('status')).toHaveTextContent('Google disconnected.');
    expect(server.count('DELETE /api/auth/google/link')).toBe(1);
    expect(await within(row).findByText('Not connected')).toBeInTheDocument();
    expect(getSession()).toMatchObject({ user: { google_linked: false } });
  });

  test('without a password, Disconnect is disabled with the reason', async () => {
    const noPassword = linked({ has_password: false });
    const server = fakeApi(meRoute(noPassword));
    renderAccount(noPassword);

    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    const disconnect = within(row).getByRole('button', { name: 'Disconnect' });
    expect(disconnect).toHaveAttribute('aria-disabled', 'true');
    expect(disconnect).toHaveAccessibleDescription(
      'Set a password first, so you can still log in after disconnecting Google.',
    );
    await userEvent.click(disconnect);
    expect(server.count('DELETE /api/auth/google/link')).toBe(0);
  });

  test('a linked Google account still shows, and disconnects, when Google is off here', async () => {
    fakeApi({
      'GET /api/auth/me': [json(linked()), json(user())],
      'DELETE /api/auth/google/link': empty(204),
    });
    renderAccount(linked());

    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    await userEvent.click(within(row).getByRole('button', { name: 'Disconnect' }));

    expect(await screen.findByRole('status')).toHaveTextContent('Google disconnected.');
    expect(screen.queryByTestId('W-ACCOUNT-01.google')).not.toBeInTheDocument();
  });

  /**
   * Connect is one step (ADR 0027): Google's own button in the row, no password and no dialog.
   * Returns the row once it shows that button.
   */
  async function connectRow() {
    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    expect(row).toHaveTextContent('Not connected');
    return row;
  }

  test('connecting Google asks for no password and links the account in one step', async () => {
    fakeGoogle('link-token');
    const server = fakeApi({
      'GET /api/auth/me': [json(user()), json(linked({ google_email: 'ada@gmail.test' }))],
      'POST /api/auth/google/link': empty(204),
    });
    renderAccount();

    const row = await connectRow();
    expect(within(row).getByTestId('W-ACCOUNT-01.connect-google')).toBeInTheDocument();
    expect(screen.queryByLabelText('Password')).not.toBeInTheDocument();
    await userEvent.click(within(row).getByRole('button', { name: 'Continue with Google' }));

    expect(await screen.findByRole('status')).toHaveTextContent('Google connected.');
    expect(server.bodies('POST /api/auth/google/link')).toEqual([{ id_token: 'link-token' }]);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(screen.queryByLabelText('Password')).not.toBeInTheDocument();
    expect(await within(row).findByText('Connected · ada@gmail.test')).toBeInTheDocument();
  });

  test("a Google account that is someone else's is refused", async () => {
    fakeGoogle();
    fakeApi({
      ...meRoute(),
      'POST /api/auth/google/link': failure(409, 'conflict', 'linked to another account'),
    });
    renderAccount();

    const row = await connectRow();
    await userEvent.click(within(row).getByRole('button', { name: 'Continue with Google' }));

    expect(await screen.findByRole('status')).toHaveTextContent(
      'That Google account is connected to another Solaris account.',
    );
    expect(getSession()).toMatchObject({ status: 'authenticated' });
    expect(row).toHaveTextContent('Not connected');
  });

  test('a Google confirmation that fails keeps the session', async () => {
    fakeGoogle();
    fakeApi({
      ...meRoute(),
      'POST /api/auth/google/link': failure(422, 'validation', "couldn't confirm with Google"),
    });
    renderAccount();

    const row = await connectRow();
    await userEvent.click(within(row).getByRole('button', { name: 'Continue with Google' }));

    expect(await screen.findByRole('status')).toHaveTextContent(
      "Couldn't connect Google. Try again.",
    );
    expect(getSession()).toMatchObject({ status: 'authenticated' });
  });

  test('when Google cannot load, the row says so without a toast', async () => {
    // A blocker or no network: the page must not pop a toast on every visit (review of ADR 0027).
    const script = 'https://accounts.google.com/gsi/client';
    vi.stubEnv('VITE_GOOGLE_CLIENT_ID', TEST_GOOGLE_CLIENT_ID);
    vi.stubGlobal('google', undefined);
    fakeApi(meRoute());
    renderAccount();

    const row = await connectRow();
    await act(async () => {
      document.head.querySelector(`script[src="${script}"]`)?.dispatchEvent(new Event('error'));
    });

    expect(row).toHaveTextContent("Google sign-in isn't available right now.");
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
    document.head.querySelectorAll(`script[src="${script}"]`).forEach((tag) => tag.remove());
  });

  test('a refused Disconnect says to set a password, whatever the server wording', async () => {
    fakeApi({
      ...meRoute(linked()),
      'DELETE /api/auth/google/link': failure(409, 'conflict', 'no'),
    });
    renderAccount(linked());

    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    await userEvent.click(within(row).getByRole('button', { name: 'Disconnect' }));

    expect(await screen.findByRole('status')).toHaveTextContent(
      'Set a password first, so you can still log in after disconnecting Google.',
    );
  });

  test('Log out of all devices names Google when it is connected', async () => {
    fakeApi(meRoute(linked()));
    renderAccount(linked());

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.log-out-everywhere'));
    expect(screen.getByRole('dialog', { name: 'Log out of all devices?' })).toHaveTextContent(
      "You'll be logged out everywhere, including this browser. Log back in with your password or Google.",
    );
  });
});

describe('W-ACCOUNT-01 · Passkeys', () => {
  const list = 'GET /api/auth/passkeys';
  const start = 'POST /api/auth/passkeys/register/start';
  const finish = 'POST /api/auth/passkeys/register/finish';
  const today = new Date().toISOString();
  const macbook: Schemas['PasskeyInfo'] = {
    id: 'pk-1',
    name: 'MacBook Pro',
    provider: 'iCloud Keychain',
    created_at: '2026-11-02T09:00:00Z',
    last_used_at: today,
  };
  const pixel: Schemas['PasskeyInfo'] = {
    id: 'pk-2',
    name: 'Pixel 8',
    provider: null,
    created_at: '2026-10-20T09:00:00Z',
    last_used_at: null,
  };
  const added: Schemas['PasskeyInfo'] = {
    id: 'pk-3',
    name: 'Chrome on Windows',
    provider: 'Google Password Manager',
    created_at: today,
    last_used_at: null,
  };

  test('lists the passkeys with their provider and dates, between sign-in and connected accounts', async () => {
    fakeWebAuthn();
    fakeApi({ ...meRoute(user({ passkey_count: 2 })), [list]: json([macbook, pixel]) });
    renderAccount();

    const group = await screen.findByTestId('W-ACCOUNT-01.passkeys');
    const rows = await within(group).findAllByTestId('W-ACCOUNT-01.passkey');
    expect(rows).toHaveLength(2);
    expect(rows[0]).toHaveTextContent('MacBook Pro');
    expect(rows[0]).toHaveTextContent('iCloud Keychain');
    expect(rows[0]).toHaveTextContent('Created 2 Nov 2026 · last used today');
    expect(rows[1]).toHaveTextContent('Pixel 8');
    expect(rows[1]).toHaveTextContent('Created 20 Oct 2026 · not used yet');
    expect(within(rows[1]).getByTestId('W-ACCOUNT-01.remove-passkey')).toHaveTextContent('Remove');
    expect(within(group).getByRole('heading', { name: 'PASSKEYS' })).toBeInTheDocument();
    const headings = screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent);
    expect(headings.indexOf('PASSKEYS')).toBe(headings.indexOf('SIGN-IN') + 1);
  });

  test('without passkeys, one line explains them', async () => {
    fakeWebAuthn();
    fakeApi({ ...meRoute(), [list]: json([]) });
    renderAccount();

    const group = await screen.findByTestId('W-ACCOUNT-01.passkeys');
    expect(
      await within(group).findByText(
        'Passkeys let you log in with your fingerprint, face or screen lock instead of a password.',
      ),
    ).toBeInTheDocument();
    expect(within(group).getByTestId('W-ACCOUNT-01.add-passkey')).toHaveTextContent(
      'Add a passkey',
    );
  });

  test('without WebAuthn in the browser, or with passkeys off on the server, there is no group', async () => {
    const server = fakeApi({ ...meRoute(), [list]: json([macbook]) });
    renderAccount();
    await screen.findByTestId('W-ACCOUNT-01');
    expect(screen.queryByTestId('W-ACCOUNT-01.passkeys')).not.toBeInTheDocument();
    expect(server.count(list)).toBe(0);
  });

  test('passkeys off on the server: the group goes away', async () => {
    fakeWebAuthn();
    fakeApi({ ...meRoute(), [list]: failure(404, 'not_found') });
    renderAccount();
    await screen.findByTestId('W-ACCOUNT-01');
    await vi.waitFor(() =>
      expect(screen.queryByTestId('W-ACCOUNT-01.passkeys')).not.toBeInTheDocument(),
    );
  });

  test('adding: the browser asks, then the passkey is named; Save renames it', async () => {
    const browser = fakeWebAuthn({ holdCreate: true });
    const server = fakeApi({
      ...meRoute(),
      [list]: json([]),
      [start]: json(passkeyChallenge('c1')),
      [finish]: json(added, 201),
      'PATCH /api/auth/passkeys/pk-3': json({ ...added, name: 'Work laptop' }),
    });
    renderAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.add-passkey'));
    const asking = await screen.findByTestId('W-ACCOUNT-03.add-a-passkey-browser');
    expect(within(asking).getByRole('heading', { name: 'Add a passkey' })).toBeInTheDocument();
    expect(asking).toHaveTextContent(
      'Your browser will ask you to confirm with your fingerprint, face or screen lock.',
    );
    expect(within(asking).getByTestId('W-ACCOUNT-03.cancel')).toHaveFocus();
    await vi.waitFor(() => expect(browser.create).toHaveBeenCalledOnce());
    act(() => browser.confirm());

    const naming = await screen.findByTestId('W-ACCOUNT-03.name-the-passkey');
    expect(within(naming).getByRole('heading', { name: 'Passkey added' })).toBeInTheDocument();
    expect(naming).toHaveTextContent('Give it a name so you can recognise it later.');
    const name = within(naming).getByTestId('W-ACCOUNT-03.name');
    expect(name).toHaveValue('Chrome on Windows');
    expect(server.bodies(finish)).toEqual([
      {
        challenge_id: 'c1',
        credential: { ...registrationJson, extensions: { credProps: { rk: true } } },
        name: 'Chrome on Windows',
      },
    ]);
    expect(browser.create).toHaveBeenCalledOnce();

    await userEvent.clear(name);
    await userEvent.type(name, 'Work laptop');
    await userEvent.click(within(naming).getByTestId('W-ACCOUNT-03.save'));

    await vi.waitFor(() =>
      expect(screen.queryByTestId('W-ACCOUNT-03.name-the-passkey')).not.toBeInTheDocument(),
    );
    expect(server.bodies('PATCH /api/auth/passkeys/pk-3')).toEqual([{ name: 'Work laptop' }]);
    const rows = screen.getAllByTestId('W-ACCOUNT-01.passkey');
    expect(rows).toHaveLength(1);
    expect(rows[0]).toHaveTextContent('Work laptop');
    expect(getSession()).toMatchObject({ user: { passkey_count: 1 } });
  });

  test('Skip keeps the name the passkey was added with', async () => {
    fakeWebAuthn();
    const server = fakeApi({
      ...meRoute(),
      [list]: json([]),
      [start]: json(passkeyChallenge()),
      [finish]: json(added, 201),
    });
    renderAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.add-passkey'));
    await userEvent.click(await screen.findByTestId('W-ACCOUNT-03.skip'));

    expect(screen.queryByTestId('W-ACCOUNT-03.name-the-passkey')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-ACCOUNT-01.passkey')).toHaveTextContent('Chrome on Windows');
    expect(server.calls('PATCH /api/auth/passkeys/pk-3')).toHaveLength(0);
  });

  test('closing the browser dialog adds nothing and says nothing', async () => {
    const browser = fakeWebAuthn();
    const server = fakeApi({ ...meRoute(), [list]: json([]), [start]: json(passkeyChallenge()) });
    renderAccount();

    browser.cancelNext();
    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.add-passkey'));

    await vi.waitFor(() =>
      expect(screen.queryByTestId('W-ACCOUNT-03.add-a-passkey-browser')).not.toBeInTheDocument(),
    );
    expect(server.count(finish)).toBe(0);
    expect(screen.queryByTestId('W-ACCOUNT-01.toast')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-ACCOUNT-01.passkey')).not.toBeInTheDocument();
  });

  test('Cancel in the dialog stops the browser asking', async () => {
    const browser = fakeWebAuthn({ holdCreate: true });
    const server = fakeApi({ ...meRoute(), [list]: json([]), [start]: json(passkeyChallenge()) });
    renderAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.add-passkey'));
    await vi.waitFor(() => expect(browser.create).toHaveBeenCalledOnce());
    await userEvent.click(screen.getByTestId('W-ACCOUNT-03.cancel'));

    expect(screen.queryByTestId('W-ACCOUNT-03.add-a-passkey-browser')).not.toBeInTheDocument();
    expect(browser.create.mock.calls[0][0].signal?.aborted).toBe(true);
    expect(server.count(finish)).toBe(0);
  });

  test('ten passkeys already: the toast says to remove one', async () => {
    fakeWebAuthn();
    fakeApi({
      ...meRoute(),
      [list]: json([]),
      [start]: failure(409, 'conflict'),
    });
    renderAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.add-passkey'));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent(
      'You can have up to 10 passkeys. Remove one to add another.',
    );
    expect(screen.queryByTestId('W-ACCOUNT-03.add-a-passkey-browser')).not.toBeInTheDocument();
  });

  test('a passkey this account already has is refused by the browser and said so', async () => {
    const browser = fakeWebAuthn();
    browser.create.mockRejectedValueOnce(new DOMException('excluded', 'InvalidStateError'));
    fakeApi({ ...meRoute(), [list]: json([macbook]), [start]: json(passkeyChallenge()) });
    renderAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.add-passkey'));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent(
      'This passkey is already added to your account.',
    );
  });

  test('Remove asks first; Remove passkey removes it', async () => {
    fakeWebAuthn();
    const server = fakeApi({
      ...meRoute(user({ passkey_count: 2 })),
      [list]: json([macbook, pixel]),
      'DELETE /api/auth/passkeys/pk-2': empty(204),
    });
    renderAccount();

    const rows = await screen.findAllByTestId('W-ACCOUNT-01.passkey');
    await userEvent.click(within(rows[1]).getByTestId('W-ACCOUNT-01.remove-passkey'));
    const dialog = screen.getByTestId('W-ACCOUNT-03.remove-a-passkey');
    expect(within(dialog).getByRole('heading', { name: 'Remove "Pixel 8"?' })).toBeInTheDocument();
    expect(dialog).toHaveTextContent(
      "You won't be able to log in with this passkey any more. Your other ways to log in stay.",
    );
    expect(server.count('DELETE /api/auth/passkeys/pk-2')).toBe(0);

    await userEvent.click(within(dialog).getByTestId('W-ACCOUNT-03.remove'));

    await vi.waitFor(() => expect(screen.getAllByTestId('W-ACCOUNT-01.passkey')).toHaveLength(1));
    expect(screen.getByTestId('W-ACCOUNT-01.passkey')).toHaveTextContent('MacBook Pro');
    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent('Passkey removed.');
    expect(getSession()).toMatchObject({ user: { passkey_count: 1 } });
  });

  test('Cancel keeps the passkey', async () => {
    fakeWebAuthn();
    const server = fakeApi({ ...meRoute(), [list]: json([macbook]) });
    renderAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.remove-passkey'));
    await userEvent.click(screen.getByTestId('W-ACCOUNT-03.cancel'));

    expect(screen.queryByTestId('W-ACCOUNT-03.remove-a-passkey')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-ACCOUNT-01.passkey')).toBeInTheDocument();
    expect(server.count('DELETE /api/auth/passkeys/pk-1')).toBe(0);
  });
});
