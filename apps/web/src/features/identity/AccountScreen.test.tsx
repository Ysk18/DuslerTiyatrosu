import type { Schemas } from '@solaris/api-types';
import { act, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { getSession, signOutLocally } from '../../api/session.ts';
import { admin, empty, failure, fakeApi, type Handler, json, user } from '../../test/api.ts';
import { fakeGoogle } from '../../test/google.ts';
import { renderApp } from '../../test/render.tsx';
import { resizeTo } from '../../test/screen.ts';

type Me = Schemas['Me'];

afterEach(() => {
  vi.unstubAllEnvs();
  signOutLocally();
});

/** The account page as `me`; `/api/auth/me` answers the same account. */
function openAccount(me: Me = user(), routes: Record<string, Handler | Handler[]> = {}) {
  const server = fakeApi({ 'GET /api/auth/me': json(me), ...routes });
  const router = renderApp('/settings/account', { as: me });
  return { server, router };
}

// WID-012, WDI-006: the phone layout was another tree, so the open section was mounted again.
test('a dialog keeps its text when the window crosses a layout width', async () => {
  openAccount();
  await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-password'));
  const dialog = screen.getByTestId('W-ACCOUNT-02');
  const field = within(dialog).getAllByLabelText(/password/i, { selector: 'input' })[0];
  await userEvent.type(field, 'half-typed');

  for (const width of [390, 800, 1100]) {
    act(() => resizeTo(width));
    expect(screen.getByTestId('W-ACCOUNT-02')).toBeInTheDocument();
    expect(field).toBeInTheDocument();
    expect(field).toHaveValue('half-typed');
  }
});

describe('W-ACCOUNT-01 · Account', () => {
  test('shows the sign-in details, sessions and deletion in the settings column', async () => {
    const { server } = openAccount();

    const page = await screen.findByTestId('W-ACCOUNT-01');
    expect(within(page).getByRole('heading', { name: 'Account' })).toBeInTheDocument();
    expect(screen.getByTestId('W-ACCOUNT-01.email')).toHaveTextContent('ada@solaris.test');
    expect(page).toHaveTextContent("Your e-mail can't be changed.");
    expect(screen.getByTestId('W-ACCOUNT-01.username')).toHaveTextContent('@ada');
    expect(screen.getByTestId('W-ACCOUNT-01.change-password')).toBeInTheDocument();
    expect(screen.getByTestId('W-ACCOUNT-01.log-out')).toBeInTheDocument();
    expect(screen.getByTestId('W-ACCOUNT-01.log-out-everywhere')).toBeInTheDocument();
    expect(screen.getByTestId('W-ACCOUNT-01.delete-account')).toBeInTheDocument();
    // No Google client id and no Google account: no connected accounts; no passkeys (ADR 0032).
    expect(screen.queryByTestId('W-ACCOUNT-01.google')).not.toBeInTheDocument();
    expect(page).not.toHaveTextContent(/passkey/i);
    // The settings column, with every section and Log out.
    const nav = screen.getByTestId('W-SETTINGS-NAV');
    for (const name of ['Account', 'Privacy', 'Blocked users', 'Verified account', 'Region']) {
      expect(within(nav).getByRole('link', { name })).toBeInTheDocument();
    }
    expect(within(nav).getByRole('link', { name: 'Account' })).toHaveAttribute(
      'aria-current',
      'page',
    );
    // The session's copy is read again.
    await vi.waitFor(() => expect(server.count('GET /api/auth/me')).toBe(1));
  });

  test('changing the username saves it and says Saved.', async () => {
    const { server } = openAccount(user(), {
      'PATCH /api/users/me/username': json(user({ username: 'ada_l' })),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-username'));
    const field = screen.getByTestId('W-ACCOUNT-01.new-username');
    await userEvent.clear(field);
    await userEvent.type(field, 'Ada_L');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.save-username'));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent('Saved.');
    expect(server.bodies('PATCH /api/users/me/username')).toEqual([{ username: 'ada_l' }]);
    expect(screen.getByTestId('W-ACCOUNT-01.username')).toHaveTextContent('@ada_l');
  });

  test('a verified account is told why it keeps its username (SR-34)', async () => {
    openAccount(user(), {
      'PATCH /api/users/me/username': failure(
        409,
        'conflict',
        'A verified account keeps its username. Ask an admin if it needs to change.',
      ),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-username'));
    const field = screen.getByTestId('W-ACCOUNT-01.new-username');
    await userEvent.clear(field);
    await userEvent.type(field, 'festival');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.save-username'));

    expect(await screen.findByTestId('W-ACCOUNT-01.new-username-error')).toHaveTextContent(
      'A verified account keeps its username. Ask an admin if it needs to change.',
    );
    expect(screen.queryByText('That username is taken.')).not.toBeInTheDocument();
  });

  test('a taken username is said under the field', async () => {
    openAccount(user(), { 'PATCH /api/users/me/username': failure(409, 'conflict') });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-username'));
    const field = screen.getByTestId('W-ACCOUNT-01.new-username');
    await userEvent.clear(field);
    await userEvent.type(field, 'deniz');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.save-username'));

    expect(await screen.findByTestId('W-ACCOUNT-01.new-username-error')).toHaveTextContent(
      'That username is taken.',
    );
  });

  test('the password row says when it was last changed, else just Set (BG-ID-05)', async () => {
    openAccount(user({ password_changed_at: '2026-11-03T09:00:00Z' }));
    expect(await screen.findByTestId('W-ACCOUNT-01.password-changed')).toHaveTextContent(
      'Last changed 3 Nov 2026',
    );
  });

  test('without the date the password row says Set', async () => {
    openAccount(user({ password_changed_at: null }));
    expect(await screen.findByTestId('W-ACCOUNT-01.password-changed')).toHaveTextContent('Set');
  });

  test('a new username is checked while typing; the current one is not (BG-ID-01)', async () => {
    const { server } = openAccount(user(), {
      'GET /api/users/username-available?username=deniz': json({
        available: false,
        reason: 'taken',
      }),
      'GET /api/users/username-available?username=ada_l': json({ available: true }),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-username'));
    const field = screen.getByTestId('W-ACCOUNT-01.new-username');
    await userEvent.clear(field);
    await userEvent.type(field, 'deniz');
    expect(await screen.findByTestId('W-ACCOUNT-01.new-username-error')).toHaveTextContent(
      'That username is taken.',
    );
    await userEvent.clear(field);
    await userEvent.type(field, 'ada_l');
    expect(await screen.findByTestId('W-ACCOUNT-01.username-available')).toHaveTextContent(
      'Available',
    );
    expect(server.count('GET /api/users/username-available?username=ada')).toBe(0);
  });

  test('the new password gets the strength meter with the account as hints (BG-ID-02)', async () => {
    const { server } = openAccount(user(), {
      'POST /api/auth/password-strength': json({ score: 4, ok: true, reason: null }),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-password'));
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.new-password'), 'a much longer password');

    expect(await screen.findByTestId('W-ACCOUNT-02.new-password-strength')).toHaveTextContent(
      'Strong · 4/4',
    );
    expect(server.bodies('POST /api/auth/password-strength').at(-1)).toEqual({
      password: 'a much longer password',
      email: 'ada@solaris.test',
      username: 'ada',
    });
  });

  test('a wrong current password is said under it, and the change is sent once', async () => {
    const { server } = openAccount(user(), {
      'POST /api/auth/password/change': failure(401, 'unauthorized'),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-password'));
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.current-password'), 'not my password');
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.new-password'), 'a brand new password');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-02.change-password'));

    expect(await screen.findByTestId('W-ACCOUNT-02.current-password-error')).toHaveTextContent(
      'Your current password is incorrect.',
    );
    expect(server.count('POST /api/auth/password/change')).toBe(1);
  });

  test('a short new password is explained before anything is sent', async () => {
    const { server } = openAccount();

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-password'));
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.current-password'), 'my password!');
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.new-password'), 'short');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-02.change-password'));

    expect(await screen.findByTestId('W-ACCOUNT-02.new-password-error')).toHaveTextContent(
      'Use at least 10 characters.',
    );
    expect(server.count('POST /api/auth/password/change')).toBe(0);
  });

  test('a changed password closes the dialog and says other devices were logged out', async () => {
    const { server } = openAccount(user(), { 'POST /api/auth/password/change': empty(204) });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.change-password'));
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.current-password'), 'my password!');
    await userEvent.type(screen.getByTestId('W-ACCOUNT-02.new-password'), 'a brand new password');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-02.change-password'));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent(
      'Password changed. Other devices were logged out.',
    );
    expect(screen.queryByTestId('W-ACCOUNT-02')).not.toBeInTheDocument();
    expect(server.bodies('POST /api/auth/password/change')).toEqual([
      { current_password: 'my password!', new_password: 'a brand new password' },
    ]);
  });

  test('without a password: Set a password e-mails a link', async () => {
    const me = user({ has_password: false, google_linked: true, google_email: 'ada@gmail.com' });
    const { server } = openAccount(me, { 'POST /api/auth/password/forgot': empty(202) });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.set-password'));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent(
      "We'll e-mail you a link to set a password.",
    );
    expect(server.bodies('POST /api/auth/password/forgot')).toEqual([
      { email: 'ada@solaris.test' },
    ]);
    // Google cannot be disconnected without a password, and the reason is said.
    const disconnect = screen.getByTestId('W-ACCOUNT-01.disconnect-google');
    expect(disconnect).toHaveAttribute('aria-disabled', 'true');
    expect(screen.getByTestId('W-ACCOUNT-01.google')).toHaveTextContent(
      'Set a password first, so you can still log in.',
    );
    expect(disconnect).toHaveAccessibleDescription(
      'Set a password first, so you can still log in.',
    );
  });

  test('disconnecting Google says other devices were logged out', async () => {
    const linked = user({ google_linked: true, google_email: 'ada@gmail.com' });
    const { server } = openAccount(linked, {
      'GET /api/auth/me': [json(linked), json(user())],
      'DELETE /api/auth/google/link': empty(204),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.disconnect-google'));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent(
      'Google disconnected. Other devices were logged out.',
    );
    expect(server.count('DELETE /api/auth/google/link')).toBe(1);
    // The account is read again (the toast comes after it): the connected row is gone.
    expect(screen.queryByText('Connected · ada@gmail.com')).not.toBeInTheDocument();
  });

  test('connecting Google sends the ID token and says so', async () => {
    fakeGoogle('google-token');
    const linked = user({ google_linked: true, google_email: 'ada@gmail.com' });
    const { server } = openAccount(user(), {
      'GET /api/auth/me': [json(user()), json(linked)],
      'POST /api/auth/google/link': empty(204),
    });

    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    expect(row).toHaveTextContent('Not connected');
    await userEvent.click(await within(row).findByRole('button', { name: 'Continue with Google' }));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent('Google connected.');
    expect(server.bodies('POST /api/auth/google/link')).toEqual([{ id_token: 'google-token' }]);
    expect(await screen.findByText('Connected · ada@gmail.com')).toBeInTheDocument();
  });

  test("a Google account that is someone else's is said", async () => {
    fakeGoogle();
    openAccount(user(), { 'POST /api/auth/google/link': failure(409, 'conflict') });

    const row = await screen.findByTestId('W-ACCOUNT-01.google');
    await userEvent.click(await within(row).findByRole('button', { name: 'Continue with Google' }));

    expect(await screen.findByTestId('W-ACCOUNT-01.toast')).toHaveTextContent(
      'That Google account is connected to another Solaris account.',
    );
  });

  test('Log out ends the session and goes to the landing page', async () => {
    const { router } = openAccount(user(), { 'POST /api/auth/logout': empty(204) });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.log-out'));

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/');
    expect(getSession().status).toBe('anonymous');
  });

  test('Log out everywhere confirms by the sign-in methods, then ends every session', async () => {
    const me = user({ google_linked: true, google_email: 'ada@gmail.com' });
    const { server, router } = openAccount(me, { 'POST /api/auth/logout-all': empty(204) });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.log-out-everywhere'));
    const dialog = screen.getByRole('dialog', { name: 'Log out of all devices?' });
    expect(dialog).toHaveTextContent(
      "You'll be logged out everywhere, including this browser. Log back in with your password or Google.",
    );
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.confirm-log-out-everywhere'));

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/');
    expect(server.count('POST /api/auth/logout-all')).toBe(1);
    expect(getSession().status).toBe('anonymous');
  });

  test('a wrong password does not delete the account', async () => {
    openAccount(user(), { 'DELETE /api/auth/account': failure(422, 'validation', 'wrong') });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.delete-account'));
    expect(screen.getByTestId('W-ACCOUNT-01.delete-dialog')).toHaveTextContent(
      "Your cinema, diary, ratings, reviews, lists, matches and messages are deleted now. This can't be undone.",
    );
    await userEvent.type(screen.getByTestId('W-ACCOUNT-01.delete-confirmation'), 'not it');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.confirm-delete'));

    expect(await screen.findByTestId('W-ACCOUNT-01.delete-confirmation-error')).toHaveTextContent(
      'Your password is incorrect. Nothing was deleted.',
    );
    expect(getSession().status).toBe('authenticated');
  });

  test.each([
    ['42', 'Too many attempts. Try again in 42 seconds.'],
    ['900', 'Too many attempts. Try again in 15 minutes.'],
  ])('too many deletion attempts name the Retry-After wait (UI-122): %s s', async (wait, text) => {
    openAccount(user(), {
      'DELETE /api/auth/account': failure(429, 'rate_limited', 'slow down', {
        'Retry-After': wait,
      }),
    });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.delete-account'));
    await userEvent.type(screen.getByTestId('W-ACCOUNT-01.delete-confirmation'), 'my password!');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.confirm-delete'));

    expect(await screen.findByTestId('W-ACCOUNT-01.delete-confirmation-error')).toHaveTextContent(
      text,
    );
    expect(getSession().status).toBe('authenticated');
  });

  test('deleting the account ends the session and the landing page says so', async () => {
    const { server, router } = openAccount(user(), { 'DELETE /api/auth/account': empty(204) });

    await userEvent.click(await screen.findByTestId('W-ACCOUNT-01.delete-account'));
    await userEvent.type(screen.getByTestId('W-ACCOUNT-01.delete-confirmation'), 'my password!');
    await userEvent.click(screen.getByTestId('W-ACCOUNT-01.confirm-delete'));

    expect(await screen.findByTestId('W-AUTH-01.toast')).toHaveTextContent(
      'Your account was deleted.',
    );
    expect(router.state.location.pathname).toBe('/');
    expect(server.bodies('DELETE /api/auth/account')).toEqual([{ password: 'my password!' }]);
    expect(getSession().status).toBe('anonymous');
  });

  test('an Admin cannot delete the account and is told why', async () => {
    openAccount(admin());

    const button = await screen.findByTestId('W-ACCOUNT-01.delete-account');
    expect(button).toHaveAttribute('aria-disabled', 'true');
    expect(screen.getByText(/another Admin has to remove your Admin role first/i)).toBeVisible();
    await userEvent.click(button);
    expect(screen.queryByTestId('W-ACCOUNT-01.delete-dialog')).not.toBeInTheDocument();
  });

  test('a long e-mail (40+ characters, no spaces) wraps on a phone', async () => {
    const long = `${'cinephile'.repeat(6)}@solaris.test`;
    fakeApi({ 'GET /api/auth/me': json(user({ email: long })) });
    renderApp('/settings/account', { as: user({ email: long }), width: 360 });

    const email = await screen.findByTestId('W-ACCOUNT-01.email');
    expect(email).toHaveTextContent(long);
    expect(email.closest('[class*="overflow-wrap:anywhere"]')).not.toBeNull();
    // On a phone the section has a way back to the settings list.
    expect(screen.getByTestId('W-ACCOUNT-01.back')).toHaveAttribute('href', '/settings');
  });
});
