import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { failure, fakeApi, json, tokenResponse, user } from '../../test/api.ts';
import { fakeGoogle } from '../../test/google.ts';
import { renderApp } from '../../test/render.tsx';

const accepted = () => new Response(null, { status: 202 });

async function fillIn(email: string, username: string, password: string) {
  if (email) await userEvent.type(await screen.findByTestId('W-AUTH-03.email'), email);
  if (username) await userEvent.type(screen.getByTestId('W-AUTH-03.username'), username);
  if (password) await userEvent.type(screen.getByTestId('W-AUTH-03.password'), password);
}

afterEach(() => {
  vi.unstubAllEnvs();
  signOutLocally();
});

describe('W-AUTH-03 · Create account', () => {
  test('a valid form creates the account and opens Check your inbox with the e-mail', async () => {
    const server = fakeApi({ 'POST /api/auth/register': accepted });
    const router = renderApp('/register');

    await fillIn('ece@solaris.test', 'Ece_Watches', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

    expect(await screen.findByTestId('W-AUTH-04')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/register/check-inbox');
    expect(server.bodies('POST /api/auth/register')).toEqual([
      { email: 'ece@solaris.test', username: 'ece_watches', password: 'correct horse battery' },
    ]);
    expect(screen.getByText('ece@solaris.test')).toBeInTheDocument();
    expect(screen.getByTestId('W-AUTH-04.resend-link')).toHaveTextContent(/Resend in (1:00|0:5\d)/);
  });

  test('invalid fields are explained before anything is sent, under each field', async () => {
    const server = fakeApi({ 'POST /api/auth/register': accepted });
    renderApp('/register');

    await fillIn('ece@itu', 'Ece.Y', 'short');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

    expect(await screen.findByTestId('W-AUTH-03.email-error')).toHaveTextContent(
      'Enter an e-mail like name@example.com',
    );
    expect(screen.getByTestId('W-AUTH-03.username-error')).toHaveTextContent(
      'Use 3–30 lowercase letters, numbers or _.',
    );
    expect(screen.getByTestId('W-AUTH-03.password-error')).toHaveTextContent(
      'Use at least 10 characters.',
    );
    expect(server.count('POST /api/auth/register')).toBe(0);
    await vi.waitFor(() => expect(screen.getByLabelText('E-mail')).toHaveFocus());
  });

  test('the way back goes on through Check your inbox to Log in (WID-005)', async () => {
    fakeApi({ 'POST /api/auth/register': accepted });
    const router = renderApp('/register?next=%2Ffilm%2F27205');
    const next = '?next=%2Ffilm%2F27205';

    expect(await screen.findByTestId('W-AUTH-03.log-in')).toHaveAttribute('href', `/login${next}`);
    await fillIn('ece@solaris.test', 'ece', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

    expect(await screen.findByTestId('W-AUTH-04.back-to-log-in')).toHaveAttribute(
      'href',
      `/login${next}`,
    );
    expect(screen.getByTestId('W-AUTH-04.change-email')).toHaveAttribute(
      'href',
      `/register${next}`,
    );
    expect(router.state.location.search).toBe(next);
  });

  test('a next to another site is ignored after signing up (WID-005)', async () => {
    const router = renderApp('/register?next=https%3A%2F%2Fevil.example', { as: user() });
    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });

  test('Change it keeps what was typed and says why the name is held (WID-008)', async () => {
    fakeApi({
      'POST /api/auth/register': [accepted, failure(409, 'conflict', 'username taken')],
      'GET /api/users/username-available?username=ece_y': json({
        available: false,
        reason: 'taken',
      }),
    });
    renderApp('/register');
    await fillIn('ece@solaris.tst', 'ece_y', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));
    await userEvent.click(await screen.findByTestId('W-AUTH-04.change-email'));

    expect(await screen.findByTestId('W-AUTH-03.email')).toHaveValue('ece@solaris.tst');
    expect(screen.getByTestId('W-AUTH-03.username')).toHaveValue('ece_y');
    expect(screen.getByTestId('W-AUTH-03.password')).toHaveValue('');
    expect(await screen.findByTestId('W-AUTH-03.username-error')).toHaveTextContent(
      'That username is taken. Your first sign-up holds it for up to 7 days. Pick another for now.',
    );

    // Any other taken name gets the plain message.
    await userEvent.type(screen.getByTestId('W-AUTH-03.username'), 'z');
    expect(screen.queryByText(/first sign-up/)).not.toBeInTheDocument();
  });

  test('a message clears as soon as its field is fine (UI-058)', async () => {
    renderApp('/register');
    await fillIn('', '', 'short');
    await userEvent.click(screen.getByLabelText('E-mail'));

    expect(await screen.findByTestId('W-AUTH-03.password-error')).toBeInTheDocument();
    await userEvent.type(screen.getByTestId('W-AUTH-03.password'), ' and longer');

    expect(screen.queryByTestId('W-AUTH-03.password-error')).not.toBeInTheDocument();
  });

  test('a taken username is said under the username', async () => {
    fakeApi({ 'POST /api/auth/register': failure(409, 'conflict', 'username taken') });
    renderApp('/register');

    await fillIn('ece@solaris.test', 'deniz', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

    expect(await screen.findByTestId('W-AUTH-03.username-error')).toHaveTextContent(
      'That username is taken.',
    );
  });

  test("a weak password: the server's reason under the password", async () => {
    fakeApi({
      'POST /api/auth/register': failure(422, 'validation', 'this is a very common password'),
    });
    renderApp('/register');

    await fillIn('ece@solaris.test', 'ece', 'password123');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

    expect(await screen.findByTestId('W-AUTH-03.password-error')).toHaveTextContent(
      'This is a very common password.',
    );
  });

  test('a rate limit counts down on the button', async () => {
    fakeApi({
      'POST /api/auth/register': failure(429, 'rate_limited', 'x', { 'Retry-After': '42' }),
    });
    renderApp('/register');

    await fillIn('ece@solaris.test', 'ece', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-03.create-account'));

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-AUTH-03.create-account')).toHaveTextContent(
        /Try again in 0:4\d/,
      ),
    );
  });

  test('the consent line and the way to Log in', async () => {
    renderApp('/register');
    const page = await screen.findByTestId('W-AUTH-03');

    expect(page).toHaveTextContent(
      'By creating an account you agree to our Terms and Privacy Policy.',
    );
    expect(within(page).getByRole('link', { name: 'Log in' })).toHaveAttribute('href', '/login');
  });

  test('Google comes first when configured', async () => {
    fakeGoogle();
    fakeApi({ 'POST /api/auth/google': json({ ...tokenResponse('g', user()), created: false }) });
    const router = renderApp('/register');

    const google = await screen.findByTestId('W-AUTH-03.google');
    expect(google).toHaveTextContent('Sign up with Google');
    await userEvent.click(within(google).getByRole('button'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });
});

describe('W-AUTH-03 · server checks while typing (BG-ID-01, BG-ID-02)', () => {
  const available = (answer: object) => json(answer);
  const AVAILABLE = 'GET /api/users/username-available?username=ece_y';

  test('the username is checked after a pause: Checking, then Available', async () => {
    const server = fakeApi({ [AVAILABLE]: available({ available: true, reason: null }) });
    renderApp('/register');

    await userEvent.type(await screen.findByTestId('W-AUTH-03.username'), 'ece_y');

    expect(screen.getByTestId('W-AUTH-03.username-checking')).toHaveTextContent(
      'Checking availability…',
    );
    expect(await screen.findByTestId('W-AUTH-03.username-available')).toHaveTextContent(
      'Available',
    );
    expect(server.count(AVAILABLE)).toBe(1);
  });

  test('a taken or reserved username says so under the field before sending', async () => {
    fakeApi({ [AVAILABLE]: available({ available: false, reason: 'taken' }) });
    renderApp('/register');

    await userEvent.type(await screen.findByTestId('W-AUTH-03.username'), 'ece_y');

    expect(await screen.findByTestId('W-AUTH-03.username-error')).toHaveTextContent(
      'That username is taken.',
    );
  });

  test('a failed check shows nothing: the server decides when the form is sent', async () => {
    fakeApi({ [AVAILABLE]: failure(429, 'rate_limited') });
    renderApp('/register');

    await userEvent.type(await screen.findByTestId('W-AUTH-03.username'), 'ece_y');

    await vi.waitFor(() =>
      expect(screen.queryByTestId('W-AUTH-03.username-checking')).not.toBeInTheDocument(),
    );
    expect(screen.queryByTestId('W-AUTH-03.username-available')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-AUTH-03.username-error')).not.toBeInTheDocument();
  });

  test('the strength meter shows the score and the reason, with the hints sent', async () => {
    const server = fakeApi({
      'POST /api/auth/password-strength': json({
        score: 1,
        ok: false,
        reason: 'this is a very common password',
      }),
    });
    renderApp('/register');

    await fillIn('ece@solaris.test', 'ece_y', 'password1234');

    expect(await screen.findByTestId('W-AUTH-03.password-strength')).toHaveTextContent(
      'Too weak · 1/4',
    );
    expect(screen.getByTestId('W-AUTH-03.password-reason')).toHaveTextContent(
      'This is a very common password.',
    );
    expect(screen.getByText('Needs to be Good (3 of 4) or stronger')).toBeInTheDocument();
    expect(server.bodies('POST /api/auth/password-strength').at(-1)).toEqual({
      password: 'password1234',
      email: 'ece@solaris.test',
      username: 'ece_y',
    });
    expect(screen.getByTestId('W-AUTH-03.create-account')).toBeEnabled();
  });

  test('a strong password reads STRONG · 4/4 and Strong password', async () => {
    fakeApi({ 'POST /api/auth/password-strength': json({ score: 4, ok: true, reason: null }) });
    renderApp('/register');

    await fillIn('', '', 'correct horse battery staple');

    expect(await screen.findByTestId('W-AUTH-03.password-strength')).toHaveTextContent(
      'Strong · 4/4',
    );
    expect(screen.getByTestId('W-AUTH-03.password-ok')).toHaveTextContent('Strong password');
  });

  test('an answer without a verdict leaves the plain hint and no meter', async () => {
    const server = fakeApi({
      'POST /api/auth/password-strength': json({ score: 0, ok: false, reason: null }),
    });
    renderApp('/register');

    await fillIn('', '', 'correct horse battery');

    await vi.waitFor(() => expect(server.count('POST /api/auth/password-strength')).toBe(1));
    expect(screen.queryByTestId('W-AUTH-03.password-strength')).not.toBeInTheDocument();
    expect(screen.getByText('At least 10 characters.')).toBeInTheDocument();
  });
});
