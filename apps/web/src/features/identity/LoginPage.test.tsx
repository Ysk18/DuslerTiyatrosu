import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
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

const health = { 'GET /api/health': json({ status: 'ok', database: 'ok' }) };

function renderAt(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

async function fillIn(email: string, password: string) {
  await userEvent.type(await screen.findByTestId('W-AUTH-02.email'), email);
  await userEvent.type(screen.getByTestId('W-AUTH-02.password'), password);
}

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
});

describe('W-AUTH-02 · Log in', () => {
  test('shows the form with labelled fields, autocomplete, and the ways on', async () => {
    renderAt('/login');

    const page = await screen.findByTestId('W-AUTH-02');
    expect(within(page).getByRole('heading', { name: 'Log in' })).toBeInTheDocument();
    expect(within(page).getByLabelText('E-mail')).toHaveAttribute('autocomplete', 'username');
    expect(within(page).getByLabelText('Password')).toHaveAttribute(
      'autocomplete',
      'current-password',
    );
    expect(within(page).getByRole('link', { name: 'Forgot password?' })).toHaveAttribute(
      'href',
      '/forgot-password',
    );
    expect(within(page).getByRole('link', { name: 'Create account' })).toHaveAttribute(
      'href',
      '/register',
    );
    // No Google client id configured: Google is not offered. Passkeys come later (W-ACCOUNT-03).
    expect(within(page).queryByText(/google/i)).not.toBeInTheDocument();
    expect(within(page).queryByText(/passkey/i)).not.toBeInTheDocument();
  });

  test('the password can be shown and hidden again', async () => {
    renderAt('/login');
    const password = await screen.findByLabelText('Password');
    expect(password).toHaveAttribute('type', 'password');

    await userEvent.click(screen.getByRole('button', { name: 'Show password' }));
    expect(password).toHaveAttribute('type', 'text');
    await userEvent.click(screen.getByRole('button', { name: 'Hide password' }));
    expect(password).toHaveAttribute('type', 'password');
  });

  test('logging in starts the session with the user and opens Home', async () => {
    const server = fakeApi({
      ...health,
      'POST /api/auth/login': json(tokenResponse('access-1')),
    });
    const router = renderAt('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-HOME-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/');
    expect(server.bodies('POST /api/auth/login')).toEqual([
      { email: 'ada@solaris.test', password: 'correct horse battery' },
    ]);
    expect(getSession()).toEqual({ status: 'authenticated', user: user() });
    expect(getAccessToken()).toBe('access-1');
  });

  test('after logging in, the user goes back to the page in next', async () => {
    fakeApi({ 'POST /api/auth/login': json(tokenResponse('t')) });
    const router = renderAt('/login?next=%2Fno%2Fsuch%2Fpage%3Fx%3D1');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/no/such/page'));
    expect(router.state.location.search).toBe('?x=1');
  });

  test('a next that points to another site is ignored', async () => {
    fakeApi({ ...health, 'POST /api/auth/login': json(tokenResponse('t')) });
    const router = renderAt('/login?next=%2F%2Fevil.example%2Fphish');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });

  test('a logged-in user who opens Log in goes on to the page in next', async () => {
    startSessionWith(tokenResponse('t'));

    const router = renderAt('/login?next=%2Fno%2Fsuch%2Fpage');

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/no/such/page'));
  });

  test('wrong e-mail or password: one message under the password, the e-mail is kept', async () => {
    fakeApi({ 'POST /api/auth/login': failure(401, 'unauthorized') });
    renderAt('/login');

    await fillIn('ada@solaris.test', 'wrong password!');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const message = await screen.findByTestId('W-AUTH-02.password-error');
    expect(message).toHaveTextContent('E-mail or password is incorrect.');
    const password = screen.getByLabelText('Password');
    expect(password).toHaveAttribute('aria-invalid', 'true');
    expect(password.getAttribute('aria-describedby')).toContain(message.id);
    expect(screen.getByLabelText('E-mail')).toHaveValue('ada@solaris.test');
    expect(getSession()).toEqual({ status: 'anonymous' });
  });

  test('an unverified e-mail gets the banner, and Resend link sends a new one', async () => {
    const server = fakeApi({
      'POST /api/auth/login': failure(403, 'email_not_verified'),
      'POST /api/auth/verify-email/resend': empty(202),
    });
    const router = renderAt('/login');

    await fillIn('new@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const banner = await screen.findByTestId('W-AUTH-02.banner');
    expect(banner).toHaveTextContent('Verify your e-mail first');
    expect(banner).toHaveTextContent('We sent a link to new@solaris.test.');
    await userEvent.click(within(banner).getByRole('button', { name: 'Resend link' }));

    expect(await screen.findByTestId('W-AUTH-04')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/register/check-inbox');
    expect(server.bodies('POST /api/auth/verify-email/resend')).toEqual([
      { email: 'new@solaris.test' },
    ]);
  });

  test('too many attempts: the banner and a countdown on the button until it is over', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    fakeApi({
      'POST /api/auth/login': failure(429, 'rate_limited', 'too many requests', {
        'Retry-After': '62',
      }),
    });
    renderAt('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-02.banner')).toHaveTextContent('Too many attempts');
    const button = screen.getByTestId('W-AUTH-02.log-in');
    expect(button).toHaveTextContent('Try again in 1:02');
    expect(button).toBeDisabled();

    await act(() => vi.advanceTimersByTimeAsync(62_000));
    expect(button).toHaveTextContent('Log in');
    expect(button).toBeEnabled();
  });

  test('a suspended account sees the suspended screen', async () => {
    fakeApi({ 'POST /api/auth/login': failure(403, 'account_suspended') });
    renderAt('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-09')).toBeInTheDocument();
  });

  test('no connection: the banner says so', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    renderAt('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-02.banner')).toHaveTextContent('No connection');
  });

  test('while logging in, the button says so and cannot be pressed twice', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    const server = fakeApi({
      ...health,
      'POST /api/auth/login': async () => {
        await answered;
        return Response.json(tokenResponse('t'));
      },
    });
    renderAt('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));
    const button = screen.getByTestId('W-AUTH-02.log-in');
    expect(button).toHaveTextContent('Logging in');
    await userEvent.click(button);
    answer();

    expect(await screen.findByTestId('W-HOME-01')).toBeInTheDocument();
    expect(server.count('POST /api/auth/login')).toBe(1);
  });

  test('a login during the startup refresh waits for it, so it cannot undo the login', async () => {
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    const server = fakeApi({
      ...health,
      'POST /api/auth/refresh': async () => {
        await answered;
        return Response.json({ error: { code: 'unauthorized', message: 'x' } }, { status: 401 });
      },
      'POST /api/auth/login': json(tokenResponse('from-login')),
    });
    const started = startSession();
    renderAt('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));
    expect(server.count('POST /api/auth/login')).toBe(0);
    answer();
    await started;

    expect(await screen.findByTestId('W-HOME-01')).toBeInTheDocument();
    expect(server.count('POST /api/auth/login')).toBe(1);
    expect(getAccessToken()).toBe('from-login');
  });

  test('a logout in another tab: Log in says so', async () => {
    fakeApi({ 'POST /api/auth/refresh': json(tokenResponse('t')) });
    await startSession();
    act(() => new FakeChannel('solaris-session').postMessage({ type: 'logged-out' }));

    renderAt('/login?next=%2Frooms');

    const banner = await screen.findByTestId('W-AUTH-02.banner');
    expect(banner).toHaveTextContent('You were logged out in another tab.');
  });

  test('a session that ended elsewhere: Log in says so', async () => {
    startSessionWith(tokenResponse('old'));
    fakeApi({
      'GET /api/health': json({ status: 'ok', database: 'ok' }),
      'GET /api/films?q=x': failure(401, 'unauthorized'),
      'POST /api/auth/refresh': failure(401, 'unauthorized'),
    });
    const { api } = await import('../../api/client.ts');
    await api('/api/films?q=x').catch(() => {});

    renderAt('/login');

    const banner = await screen.findByTestId('W-AUTH-02.banner');
    expect(banner).toHaveTextContent("You've been logged out");
    expect(banner).toHaveTextContent(
      'Your session ended, or you logged out on another device. Log in again to continue.',
    );
  });
});

describe('W-AUTH-02 · Log in with Google', () => {
  const googleAnswer = (token: string, created: boolean, me = user()) =>
    json({ ...tokenResponse(token, me), created });

  test('offers Google first, then e-mail', async () => {
    const gis = fakeGoogle();
    renderAt('/login');

    const page = await screen.findByTestId('W-AUTH-02');
    const google = within(page).getByTestId('W-AUTH-02.google');
    expect(
      await within(google).findByRole('button', { name: 'Sign in with Google' }),
    ).toBeInTheDocument();
    expect(within(page).getByText('or with e-mail')).toBeInTheDocument();
    expect(gis.id.renderButton).toHaveBeenCalledWith(
      google,
      expect.objectContaining({ text: 'signin_with' }),
    );
  });

  test('Google signs in an existing account and opens Home', async () => {
    fakeGoogle('id-token-1');
    const server = fakeApi({ ...health, 'POST /api/auth/google': googleAnswer('access-g', false) });
    const router = renderAt('/login');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    expect(await screen.findByTestId('W-HOME-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/');
    expect(server.bodies('POST /api/auth/google')).toEqual([{ id_token: 'id-token-1' }]);
    expect(getAccessToken()).toBe('access-g');
  });

  test('a first Google sign-in asks for a username, then goes on to next', async () => {
    fakeGoogle();
    const ece = user({ username: 'ece', has_password: false, google_linked: true });
    fakeApi({
      'POST /api/auth/google': googleAnswer('access-g', true, ece),
      'GET /api/auth/me': json(ece),
    });
    const router = renderAt('/login?next=%2Fsettings%2Faccount');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    const welcome = await screen.findByTestId('W-AUTH-06');
    expect(router.state.location.pathname).toBe('/welcome/username');
    expect(within(welcome).getByLabelText('Username')).toHaveValue('ece');
    await userEvent.click(within(welcome).getByRole('button', { name: 'Continue to Solaris' }));

    expect(await screen.findByTestId('W-ACCOUNT-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/account');
  });

  test('a failed Google sign-in says so and leaves e-mail open', async () => {
    fakeGoogle();
    fakeApi({ 'POST /api/auth/google': failure(401, 'unauthorized') });
    renderAt('/login');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    const banner = await screen.findByTestId('W-AUTH-02.banner');
    expect(banner).toHaveTextContent("Couldn't sign in with Google");
    expect(banner).toHaveTextContent(
      'Something went wrong on the way. Try again, or use your e-mail.',
    );
    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(screen.getByTestId('W-AUTH-02.email')).toBeEnabled();
  });

  test('an existing account that Google cannot open is told to use its e-mail', async () => {
    fakeGoogle();
    fakeApi({
      'POST /api/auth/google': failure(
        409,
        'conflict',
        'this account is linked to another Google account',
      ),
    });
    renderAt('/login');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    expect(await screen.findByTestId('W-AUTH-02.banner')).toHaveTextContent(
      "An account with this e-mail exists, and this Google account isn't connected to it. Log in with your e-mail.",
    );
  });

  test('too many Google attempts pause logging in', async () => {
    fakeGoogle();
    fakeApi({
      'POST /api/auth/google': failure(429, 'rate_limited', 'too many requests', {
        'Retry-After': '30',
      }),
    });
    renderAt('/login');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    expect(await screen.findByTestId('W-AUTH-02.banner')).toHaveTextContent('Too many attempts');
    expect(screen.getByTestId('W-AUTH-02.log-in')).toBeDisabled();
  });

  test('when Google cannot load, the page shows only e-mail', async () => {
    vi.stubEnv('VITE_GOOGLE_CLIENT_ID', 'test-web.apps.googleusercontent.com');
    renderAt('/login');
    await screen.findByTestId('W-AUTH-02');

    await act(async () => {
      document.head
        .querySelector('script[src="https://accounts.google.com/gsi/client"]')
        ?.dispatchEvent(new Event('error'));
    });

    expect(screen.queryByTestId('W-AUTH-02.google')).not.toBeInTheDocument();
    expect(screen.queryByText('or with e-mail')).not.toBeInTheDocument();
  });
});
