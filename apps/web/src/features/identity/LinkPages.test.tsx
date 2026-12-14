import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { StrictMode } from 'react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { empty, FakeChannel, failure, fakeApi } from './testing.ts';

/** Renders like `main.tsx`, in StrictMode, so effects run twice as in development. */
function renderAt(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(
    <StrictMode>
      <RouterProvider router={router} />
    </StrictMode>,
  );
  return router;
}

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('W-AUTH-05 · Forgot password', () => {
  test('sends the link and shows Check your inbox, the same for any e-mail', async () => {
    const server = fakeApi({ 'POST /api/auth/password/forgot': empty(202) });
    const router = renderAt('/forgot-password');

    const page = await screen.findByTestId('W-AUTH-05');
    expect(within(page).getByRole('heading', { name: 'Forgot password?' })).toBeInTheDocument();
    await userEvent.type(within(page).getByLabelText('E-mail'), 'ada@solaris.test');
    await userEvent.click(within(page).getByTestId('W-AUTH-05.send-link'));

    const inbox = await screen.findByTestId('W-AUTH-04');
    expect(router.state.location.pathname).toBe('/forgot-password/sent');
    expect(inbox).toHaveTextContent(
      "If there's an account for ada@solaris.test, we sent a link. It works for 30 minutes and opens in your browser.",
    );
    expect(server.bodies('POST /api/auth/password/forgot')).toEqual([
      { email: 'ada@solaris.test' },
    ]);
    expect(within(inbox).getByRole('link', { name: 'Back to log in' })).toHaveAttribute(
      'href',
      '/login',
    );
  });

  test('a malformed e-mail is caught before sending', async () => {
    const server = fakeApi({});
    renderAt('/forgot-password');

    await userEvent.type(await screen.findByLabelText('E-mail'), 'ada@');
    await userEvent.click(screen.getByTestId('W-AUTH-05.send-link'));

    expect(await screen.findByTestId('W-AUTH-05.email-error')).toHaveTextContent(
      'Enter an e-mail like name@example.com',
    );
    expect(server.count('POST /api/auth/password/forgot')).toBe(0);
  });

  test('No e-mail? Resend link waits its cooldown, so one click sends one mail', async () => {
    const server = fakeApi({ 'POST /api/auth/password/forgot': empty(202) });
    renderAt('/forgot-password');
    await userEvent.type(await screen.findByLabelText('E-mail'), 'ada@solaris.test');
    await userEvent.click(screen.getByTestId('W-AUTH-05.send-link'));

    const resend = await screen.findByTestId('W-AUTH-04.resend-link');
    expect(resend).toBeDisabled();
    await userEvent.click(resend);
    expect(server.count('POST /api/auth/password/forgot')).toBe(1);
  });
});

describe('W-AUTH-07 · /verify-email', () => {
  test('posts the token from the fragment once, removes it from the address, and says verified', async () => {
    const server = fakeApi({ 'POST /api/auth/verify-email': empty(204) });

    const router = renderAt('/verify-email#token=tok-123');

    const page = await screen.findByTestId('W-AUTH-07');
    expect(await within(page).findByRole('heading', { name: "You're verified" })).toBeVisible();
    expect(server.bodies('POST /api/auth/verify-email')).toEqual([{ token: 'tok-123' }]);
    expect(router.state.location.hash).toBe('');
    expect(within(page).getByRole('link', { name: 'Log in on the web' })).toHaveAttribute(
      'href',
      '/login',
    );
  });

  test('a used or expired link offers a new one, sent to the e-mail the user types', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email': failure(422, 'validation', 'invalid or expired link'),
      'POST /api/auth/verify-email/resend': empty(202),
    });
    renderAt('/verify-email#token=old');

    const page = await screen.findByTestId('W-AUTH-07');
    expect(
      await within(page).findByRole('heading', {
        name: 'This link has expired or was already used.',
      }),
    ).toBeVisible();
    await userEvent.click(within(page).getByTestId('W-AUTH-07.send-new-link'));
    await userEvent.type(within(page).getByLabelText('E-mail'), 'grace@solaris.test');
    await userEvent.click(within(page).getByTestId('W-AUTH-07.send'));

    expect(await screen.findByTestId('W-AUTH-04')).toHaveTextContent('grace@solaris.test');
    expect(server.bodies('POST /api/auth/verify-email/resend')).toEqual([
      { email: 'grace@solaris.test' },
    ]);
  });

  test('without a token it is an expired link, and nothing is sent', async () => {
    const server = fakeApi({});

    renderAt('/verify-email');

    expect(
      await screen.findByRole('heading', { name: 'This link has expired or was already used.' }),
    ).toBeVisible();
    expect(server.count('POST /api/auth/verify-email')).toBe(0);
  });

  test('no connection: the page says so and can try the same link again', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email': [failure(503, 'unknown'), empty(204)],
    });
    renderAt('/verify-email#token=tok-9');

    await userEvent.click(await screen.findByRole('button', { name: 'Try again' }));

    expect(await screen.findByRole('heading', { name: "You're verified" })).toBeVisible();
    expect(server.bodies('POST /api/auth/verify-email')).toEqual([
      { token: 'tok-9' },
      { token: 'tok-9' },
    ]);
  });
});

describe('W-AUTH-08 · /reset-password', () => {
  test('takes the token from the fragment and removes it before anything is typed', async () => {
    fakeApi({});

    const router = renderAt('/reset-password#token=reset-1');

    const page = await screen.findByTestId('W-AUTH-08');
    expect(within(page).getByRole('heading', { name: 'Set a new password' })).toBeVisible();
    expect(
      within(page).getByText('At least 10 characters. After saving, other devices are logged out.'),
    ).toBeVisible();
    expect(router.state.location.hash).toBe('');
  });

  test('saves the new password and says so', async () => {
    const server = fakeApi({ 'POST /api/auth/password/reset': empty(204) });
    renderAt('/reset-password#token=reset-1');

    const field = await screen.findByLabelText('New password');
    expect(field).toHaveAttribute('autocomplete', 'new-password');
    await userEvent.type(field, 'projector velvet harbour');
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByRole('heading', { name: 'Password saved' })).toBeVisible();
    expect(screen.getByRole('status')).toHaveTextContent(
      'Password changed. Other devices were logged out.',
    );
    expect(server.bodies('POST /api/auth/password/reset')).toEqual([
      { token: 'reset-1', new_password: 'projector velvet harbour' },
    ]);
    expect(
      within(screen.getByTestId('W-AUTH-08')).getByRole('link', { name: 'Log in' }),
    ).toHaveAttribute('href', '/login');
  });

  test('a short password is caught before sending', async () => {
    const server = fakeApi({});
    renderAt('/reset-password#token=reset-1');

    await userEvent.type(await screen.findByLabelText('New password'), 'short');
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByTestId('W-AUTH-08.new-password-error')).toHaveTextContent(
      'Use at least 10 characters.',
    );
    expect(server.count('POST /api/auth/password/reset')).toBe(0);
  });

  test('a weak password keeps the link usable: the reason is shown under the field', async () => {
    fakeApi({
      'POST /api/auth/password/reset': failure(422, 'validation', 'password is too weak'),
    });
    renderAt('/reset-password#token=reset-1');

    await userEvent.type(await screen.findByLabelText('New password'), 'aaaaaaaaaaaa');
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByTestId('W-AUTH-08.new-password-error')).toHaveTextContent(
      'Password is too weak.',
    );
    expect(screen.getByLabelText('New password')).toBeInTheDocument();
  });

  test('an expired link offers a new reset link', async () => {
    fakeApi({
      'POST /api/auth/password/reset': failure(422, 'validation', 'invalid or expired link'),
    });
    renderAt('/reset-password#token=old');

    await userEvent.type(await screen.findByLabelText('New password'), 'projector velvet harbour');
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByRole('heading', { name: 'This link has expired' })).toBeVisible();
    expect(screen.getByTestId('W-AUTH-08.send-new-reset-link')).toHaveAttribute(
      'href',
      '/forgot-password',
    );
  });

  test('without a token the link is expired at once', async () => {
    renderAt('/reset-password');

    expect(await screen.findByRole('heading', { name: 'This link has expired' })).toBeVisible();
  });
});
