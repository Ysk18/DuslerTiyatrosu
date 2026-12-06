import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { getAccessToken, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import {
  empty,
  FakeChannel,
  failure,
  fakeApi,
  fakeGoogle,
  json,
  tokenResponse,
  user,
} from './testing.ts';

function renderAt(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

async function fillIn(email: string, username: string, password: string) {
  if (email) await userEvent.type(await screen.findByTestId('W-AUTH-03.email'), email);
  if (username) await userEvent.type(screen.getByTestId('W-AUTH-03.username'), username);
  if (password) await userEvent.type(screen.getByTestId('W-AUTH-03.password'), password);
}

const submit = () => userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
});

describe('W-AUTH-03 · Create account', () => {
  test('shows e-mail, username and password with the autocomplete password managers need', async () => {
    renderAt('/register');

    const page = await screen.findByTestId('W-AUTH-03');
    expect(within(page).getByRole('heading', { name: 'Create account' })).toBeInTheDocument();
    expect(within(page).getByLabelText('E-mail')).toHaveAttribute('autocomplete', 'email');
    expect(within(page).getByLabelText('Username')).toHaveAttribute('autocomplete', 'username');
    expect(within(page).getByLabelText('Password')).toHaveAttribute('autocomplete', 'new-password');
    expect(within(page).getByText('3–30 characters: a–z, 0–9 and _')).toBeInTheDocument();
    expect(within(page).getByRole('link', { name: 'Log in' })).toHaveAttribute('href', '/login');
    // No Google client id configured: Google is not offered.
    expect(within(page).queryByText(/google/i)).not.toBeInTheDocument();
  });

  test('offers signing up with Google first, then e-mail', async () => {
    const gis = fakeGoogle();
    renderAt('/register');

    const page = await screen.findByTestId('W-AUTH-03');
    const google = within(page).getByTestId('W-AUTH-03.google');
    expect(
      await within(google).findByRole('button', { name: 'Sign up with Google' }),
    ).toBeInTheDocument();
    expect(within(page).getByText('or with e-mail')).toBeInTheDocument();
    expect(gis.id.renderButton).toHaveBeenCalledWith(
      google,
      expect.objectContaining({ text: 'signup_with' }),
    );
  });

  test('signing up with Google opens Choose your username', async () => {
    fakeGoogle('sign-up-token');
    const ece = user({ username: 'ece', has_password: false, google_linked: true });
    const server = fakeApi({
      'POST /api/auth/google': json({ ...tokenResponse('access-g', ece), created: true }),
    });
    const router = renderAt('/register');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign up with Google' }));

    expect(await screen.findByTestId('W-AUTH-06')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/welcome/username');
    expect(server.bodies('POST /api/auth/google')).toEqual([{ id_token: 'sign-up-token' }]);
    expect(getAccessToken()).toBe('access-g');
  });

  test('a failed Google sign-up says so', async () => {
    fakeGoogle();
    fakeApi({ 'POST /api/auth/google': failure(500, 'internal') });
    renderAt('/register');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign up with Google' }));

    expect(await screen.findByTestId('W-AUTH-03.banner')).toHaveTextContent(
      "Couldn't sign in with Google",
    );
  });

  test('a new account is sent, then Check your inbox names the e-mail', async () => {
    const server = fakeApi({ 'POST /api/auth/register': empty(202) });
    const router = renderAt('/register');

    await fillIn('grace@solaris.test', 'grace_h', 'projector velvet harbour');
    await submit();

    const inbox = await screen.findByTestId('W-AUTH-04');
    expect(router.state.location.pathname).toBe('/register/check-inbox');
    expect(inbox).toHaveTextContent(
      "We sent a link to grace@solaris.test. It works for 24 hours. If you don't verify within 7 days, the account is removed.",
    );
    expect(server.bodies('POST /api/auth/register')).toEqual([
      { email: 'grace@solaris.test', username: 'grace_h', password: 'projector velvet harbour' },
    ]);
  });

  test('the username is sent in lowercase, as the server stores it', async () => {
    const server = fakeApi({ 'POST /api/auth/register': empty(202) });
    renderAt('/register');

    await fillIn('grace@solaris.test', 'Grace_H', 'projector velvet harbour');
    await submit();

    await screen.findByTestId('W-AUTH-04');
    expect(server.bodies('POST /api/auth/register')[0].username).toBe('grace_h');
  });

  test('field errors are checked before sending, each tied to its field', async () => {
    const server = fakeApi({});
    renderAt('/register');

    await fillIn('ece@itu', 'Ece.Y', 'short');
    await submit();

    const cases = [
      ['E-mail', 'W-AUTH-03.email-error', 'Enter an e-mail like name@example.com'],
      ['Username', 'W-AUTH-03.username-error', 'Use 3–30 lowercase letters, numbers or _.'],
      ['Password', 'W-AUTH-03.password-error', 'Use at least 10 characters.'],
    ] as const;
    for (const [label, id, text] of cases) {
      const message = await screen.findByTestId(id);
      expect(message).toHaveTextContent(text);
      const field = screen.getByLabelText(label);
      expect(field).toHaveAttribute('aria-invalid', 'true');
      expect(field.getAttribute('aria-describedby')).toContain(message.id);
    }
    expect(server.count('POST /api/auth/register')).toBe(0);
  });

  test('a taken username is shown under the username', async () => {
    fakeApi({ 'POST /api/auth/register': failure(409, 'conflict', 'that username is taken') });
    renderAt('/register');

    await fillIn('grace@solaris.test', 'ada', 'projector velvet harbour');
    await submit();

    expect(await screen.findByTestId('W-AUTH-03.username-error')).toHaveTextContent(
      'That username is taken.',
    );
  });

  test("a weak password: the estimator's warning and suggestion go under the password", async () => {
    fakeApi({
      'POST /api/auth/register': failure(
        422,
        'validation',
        'This is a very common password. Add another word or two. Uncommon words are better.',
      ),
    });
    renderAt('/register');

    await fillIn('grace@solaris.test', 'grace_h', 'password1234');
    await submit();

    expect(await screen.findByTestId('W-AUTH-03.password-error')).toHaveTextContent(
      'This is a very common password. Add another word or two. Uncommon words are better.',
    );
  });

  test('a reserved username refused by the server goes under the username', async () => {
    fakeApi({
      'POST /api/auth/register': failure(422, 'validation', 'that username is not available'),
    });
    renderAt('/register');

    await fillIn('grace@solaris.test', 'admin', 'projector velvet harbour');
    await submit();

    expect(await screen.findByTestId('W-AUTH-03.username-error')).toHaveTextContent(
      'That username is not available.',
    );
  });

  test('too many sign-ups from here: the button counts down', async () => {
    fakeApi({
      'POST /api/auth/register': failure(429, 'rate_limited', 'too many requests', {
        'Retry-After': '30',
      }),
    });
    renderAt('/register');

    await fillIn('grace@solaris.test', 'grace_h', 'projector velvet harbour');
    await submit();

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-AUTH-03.create-account')).toHaveTextContent('Try again in 0:30'),
    );
    expect(screen.getByTestId('W-AUTH-03.create-account')).toBeDisabled();
  });
});

describe('W-AUTH-04 · Check your inbox', () => {
  test('Resend link waits a minute, then sends a new link to the same e-mail', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const server = fakeApi({
      'POST /api/auth/register': empty(202),
      'POST /api/auth/verify-email/resend': empty(202),
    });
    renderAt('/register');
    await fillIn('grace@solaris.test', 'grace_h', 'projector velvet harbour');
    await submit();

    const resend = await screen.findByTestId('W-AUTH-04.resend-link');
    expect(resend).toHaveTextContent('Resend in 1:00');
    expect(resend).toBeDisabled();
    await act(() => vi.advanceTimersByTimeAsync(60_000));
    expect(resend).toHaveTextContent('Resend link');
    await userEvent.click(resend);

    expect(server.bodies('POST /api/auth/verify-email/resend')).toEqual([
      { email: 'grace@solaris.test' },
    ]);
    await vi.waitFor(() => expect(resend).toHaveTextContent('Resend in 1:00'));
  });

  test('opened without an e-mail (a reload), it explains without one and offers to start again', async () => {
    renderAt('/register/check-inbox');

    const page = await screen.findByTestId('W-AUTH-04');
    expect(page).toHaveTextContent(
      'We sent you a link. Open it to verify your e-mail and activate your account.',
    );
    expect(within(page).queryByTestId('W-AUTH-04.resend-link')).not.toBeInTheDocument();
    expect(within(page).getByRole('link', { name: 'Change it' })).toHaveAttribute(
      'href',
      '/register',
    );
  });

  test('says where to look when the mail is missing', async () => {
    renderAt('/register/check-inbox');

    expect(await screen.findByText("Can't find it? Check spam or promotions.")).toBeInTheDocument();
  });
});
