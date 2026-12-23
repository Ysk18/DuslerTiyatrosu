import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createBrowserRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { getAccessToken, getSession, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { failure, fakeApi, json, tokenResponse, user } from '../../test/api.ts';
import { fakeGoogle } from '../../test/google.ts';
import { renderApp } from '../../test/render.tsx';
import { screenIs } from '../../test/screen.ts';

async function fillIn(email: string, password: string) {
  await userEvent.type(await screen.findByTestId('W-AUTH-02.email'), email);
  await userEvent.type(screen.getByTestId('W-AUTH-02.password'), password);
}

afterEach(() => {
  vi.unstubAllEnvs();
  signOutLocally();
});

describe('W-AUTH-02 · Log in', () => {
  test('the wordmark goes to the start page; a visit that began here also goes there with Back (RR-034)', async () => {
    renderApp('/login', { width: 390 });
    await screen.findByTestId('W-AUTH-02');
    expect(screen.getByRole('link', { name: 'Back' })).toHaveAttribute('href', '/');
    for (const link of screen.getAllByRole('link', { name: 'Solaris home' }))
      expect(link).toHaveAttribute('href', '/');
  });

  test.each([390, 800, 1440])(
    'at %i px the logo is one link, never a link inside a link (#406)',
    async (width) => {
      renderApp('/login', { width });
      await screen.findByTestId('W-AUTH-02');
      expect(document.querySelectorAll('a a')).toHaveLength(0);
      expect(screen.queryAllByRole('link', { name: 'Solaris' })).toHaveLength(0);
      for (const logo of screen.getAllByTestId('W-SYSTEM-05.logo'))
        expect(logo).toHaveAttribute('href', '/');
    },
  );

  test('shows the form outside the shell, with the logo, labelled fields and the ways on', async () => {
    renderApp('/login');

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
    // The acceptance logo scenario: the logo leads back to the landing page.
    expect(screen.getAllByTestId('W-SYSTEM-05.logo')[0]).toHaveAttribute('href', '/');
    expect(screen.queryByTestId('W-SYSTEM-05.header')).not.toBeInTheDocument();
    // No Google client id configured; passkeys are not built (ADR 0032).
    expect(within(page).queryByText(/google/i)).not.toBeInTheDocument();
    expect(within(page).queryByText(/passkey/i)).not.toBeInTheDocument();
    // The first field has the focus (UI-121).
    expect(within(page).getByLabelText('E-mail')).toHaveFocus();
  });

  test('logging in starts the session and goes back to the page in next', async () => {
    const server = fakeApi({ 'POST /api/auth/login': json(tokenResponse('access-1')) });
    const router = renderApp('/login?next=%2Fno%2Fsuch%2Fpage%3Fx%3D1');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/no/such/page'));
    expect(router.state.location.search).toBe('?x=1');
    expect(server.bodies('POST /api/auth/login')).toEqual([
      { email: 'ada@solaris.test', password: 'correct horse battery' },
    ]);
    expect(getSession()).toEqual({ status: 'authenticated', user: user() });
    expect(getAccessToken()).toBe('access-1');
  });

  test('a next that points to another site is ignored', async () => {
    fakeApi({ 'POST /api/auth/login': json(tokenResponse('t')) });
    const router = renderApp('/login?next=%2F%2Fevil.example%2Fphish');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });

  test('a logged-in user who opens Log in goes on to the page in next', async () => {
    const router = renderApp('/login?next=%2Fno%2Fsuch%2Fpage', { as: user() });

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/no/such/page'));
  });

  test('wrong e-mail or password: one message under the password, focused; the e-mail stays', async () => {
    fakeApi({ 'POST /api/auth/login': failure(401, 'unauthorized') });
    renderApp('/login');

    await fillIn('ada@solaris.test', 'wrong password!');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const message = await screen.findByTestId('W-AUTH-02.password-error');
    expect(message).toHaveTextContent('E-mail or password is incorrect.');
    const password = screen.getByLabelText('Password');
    expect(password).toHaveAttribute('aria-invalid', 'true');
    expect(password).toHaveFocus();
    expect(screen.getByLabelText('E-mail')).toHaveValue('ada@solaris.test');
    expect(getSession()).toEqual({ status: 'anonymous' });
  });

  // RR-007: an empty form is checked here: no login attempt is spent on it.
  test('empty fields are asked for before anything is sent', async () => {
    const server = fakeApi({ 'POST /api/auth/login': failure(401, 'unauthorized') });
    renderApp('/login');

    await userEvent.click(await screen.findByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-02.email-error')).toHaveTextContent(
      'Enter an e-mail like name@example.com',
    );
    expect(screen.getByTestId('W-AUTH-02.password-error')).toHaveTextContent(
      'Enter your password.',
    );
    expect(screen.getByLabelText('E-mail')).toHaveFocus();
    expect(server.count('POST /api/auth/login')).toBe(0);
  });

  test('an unverified e-mail gets the notice, and Resend link sends a new one', async () => {
    const server = fakeApi({
      'POST /api/auth/login': failure(403, 'email_not_verified'),
      'POST /api/auth/verify-email/resend': () => new Response(null, { status: 202 }),
    });
    const router = renderApp('/login');

    await fillIn('ece@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const notice = await screen.findByTestId('W-AUTH-02.banner');
    expect(notice).toHaveTextContent('Verify your e-mail first');
    expect(notice).toHaveTextContent('We sent a link to ece@solaris.test.');
    await userEvent.click(within(notice).getByTestId('W-AUTH-02.resend-link'));

    expect(await screen.findByTestId('W-AUTH-04')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/register/check-inbox');
    expect(server.bodies('POST /api/auth/verify-email/resend')).toEqual([
      { email: 'ece@solaris.test' },
    ]);
    expect(screen.getByText('ece@solaris.test')).toBeInTheDocument();
  });

  test('too many attempts: the notice, and the button counts down Retry-After', async () => {
    fakeApi({
      'POST /api/auth/login': failure(429, 'rate_limited', 'slow down', { 'Retry-After': '900' }),
    });
    renderApp('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const notice = await screen.findByTestId('W-AUTH-02.banner');
    expect(notice).toHaveTextContent('Too many attempts');
    // The sentence names the wait from Retry-After (UI-122).
    expect(notice).toHaveTextContent('Try again in 15 minutes.');
    expect(notice).not.toHaveTextContent('paused');
    expect(screen.getByTestId('W-AUTH-02.log-in')).toHaveTextContent(/Try again in 1[45]:\d\d/);
    expect(getSession()).toEqual({ status: 'anonymous' });
  });

  test('too many attempts: a short Retry-After is said in seconds (UI-122)', async () => {
    fakeApi({
      'POST /api/auth/login': failure(429, 'rate_limited', 'slow down', { 'Retry-After': '42' }),
    });
    renderApp('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const notice = await screen.findByTestId('W-AUTH-02.banner');
    expect(notice).toHaveTextContent('Too many attempts');
    expect(notice).toHaveTextContent('Try again in 42 seconds.');
  });

  test('the limit of one account leaves the other accounts free (WID-003)', async () => {
    const server = fakeApi({
      'POST /api/auth/login': [
        failure(429, 'rate_limited', 'slow down', { 'Retry-After': '780' }),
        json(tokenResponse('t')),
      ],
    });
    renderApp('/login');

    await fillIn('ada@solaris.test', 'wrong password!');
    const button = screen.getByTestId('W-AUTH-02.log-in');
    await userEvent.click(button);
    await vi.waitFor(() => expect(button).toHaveTextContent(/Try again in/));

    const email = screen.getByTestId('W-AUTH-02.email');
    await userEvent.clear(email);
    await userEvent.type(email, 'cem@solaris.test');
    expect(button).toHaveTextContent('Log in');
    expect(screen.queryByTestId('W-AUTH-02.banner')).not.toBeInTheDocument();

    // Back to the limited account: it still waits.
    await userEvent.clear(email);
    await userEvent.type(email, 'Ada@solaris.test');
    expect(button).toHaveTextContent(/Try again in/);
    expect(screen.getByTestId('W-AUTH-02.banner')).toHaveTextContent('Too many attempts');
    await userEvent.click(button);
    expect(server.count('POST /api/auth/login')).toBe(1);

    await userEvent.clear(email);
    await userEvent.type(email, 'cem@solaris.test');
    await userEvent.click(button);
    await vi.waitFor(() => expect(getSession().status).toBe('authenticated'));
  });

  test('a limited resend says how long to wait and keeps the notice (WID-007)', async () => {
    const server = fakeApi({
      'POST /api/auth/login': failure(403, 'email_not_verified'),
      'POST /api/auth/verify-email/resend': failure(429, 'rate_limited', 'x', {
        'Retry-After': '600',
      }),
    });
    renderApp('/login');
    await fillIn('ece@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));
    const link = await screen.findByTestId('W-AUTH-02.resend-link');
    await userEvent.click(link);

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-AUTH-02.resend-link')).toHaveTextContent(
        /Resend in (10:00|9:5\d)/,
      ),
    );
    expect(screen.getByTestId('W-AUTH-02.banner')).toHaveTextContent('Verify your e-mail first');
    expect(screen.queryByText(/Couldn't load this/)).not.toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-AUTH-02.resend-link'));
    expect(server.count('POST /api/auth/verify-email/resend')).toBe(1);
  });

  test('Create account, Forgot password and back keep the way back (WID-005)', async () => {
    fakeApi({ 'POST /api/auth/password/forgot': () => new Response(null, { status: 202 }) });
    renderApp('/login?next=%2Ffilm%2F27205');
    const next = '?next=%2Ffilm%2F27205';

    expect(await screen.findByTestId('W-AUTH-02.create-account')).toHaveAttribute(
      'href',
      `/register${next}`,
    );
    await userEvent.click(screen.getByTestId('W-AUTH-02.forgot-password'));
    expect(await screen.findByTestId('W-AUTH-05.log-in')).toHaveAttribute('href', `/login${next}`);
    await userEvent.type(screen.getByTestId('W-AUTH-05.email'), 'ada@solaris.test');
    await userEvent.click(screen.getByTestId('W-AUTH-05.send-link'));
    expect(await screen.findByTestId('W-AUTH-04.back-to-log-in')).toHaveAttribute(
      'href',
      `/login${next}`,
    );
  });

  test('a next to another site is not handed on (WID-005)', async () => {
    renderApp('/login?next=%2F%2Fevil.example%2Fphish');
    expect(await screen.findByTestId('W-AUTH-02.create-account')).toHaveAttribute(
      'href',
      '/register',
    );
    expect(screen.getByTestId('W-AUTH-02.forgot-password')).toHaveAttribute(
      'href',
      '/forgot-password',
    );
  });

  // Back reads the browser's own history, so these run on it and not on the memory router.
  describe('the Back arrow on a phone (WID-006)', () => {
    let router: ReturnType<typeof createBrowserRouter> | undefined;
    function openInNewTab(path: string) {
      signOutLocally();
      screenIs({ width: 390 });
      window.history.replaceState(null, '', path);
      router = createBrowserRouter(appRoutes);
      render(<RouterProvider router={router} />);
      return router;
    }
    afterEach(() => {
      router?.dispose();
      window.history.replaceState(null, '', '/');
    });

    test('goes to the page before', async () => {
      const router = openInNewTab('/coming-soon');
      await router.navigate('/login?next=%2Fcoming-soon');

      await userEvent.click(await screen.findByRole('link', { name: 'Back' }));

      await vi.waitFor(() => expect(router.state.location.pathname).toBe('/coming-soon'));
    });

    test('goes to the start page when a guest was sent here from the first page of the tab', async () => {
      fakeApi({ 'POST /api/auth/refresh': failure(401, 'unauthorized') });
      const router = openInNewTab('/settings/region');
      await vi.waitFor(() => expect(router.state.location.pathname).toBe('/login'));

      await userEvent.click(await screen.findByRole('link', { name: 'Back' }));

      await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
    });
  });

  test('no connection says so', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    renderApp('/login');

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-02.banner')).toHaveTextContent('No connection');
  });

  test('a suspended account gets the suspended screen', async () => {
    fakeApi({ 'POST /api/auth/login': failure(403, 'account_suspended') });
    renderApp('/login');

    await fillIn('gizem@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-09')).toBeInTheDocument();
  });

  test('a refused login asks the suspension notice with the typed e-mail and password', async () => {
    const server = fakeApi({
      'POST /api/auth/login': failure(403, 'account_suspended'),
      'POST /api/auth/suspension': json({
        reason: 'Spam links.',
        starts_at: '2026-12-01T10:00:00Z',
      }),
    });
    renderApp('/login');

    await fillIn('gizem@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    expect(await screen.findByTestId('W-AUTH-09.reason')).toHaveTextContent('Spam links.');
    expect(server.bodies('POST /api/auth/suspension')).toEqual([
      { email: 'gizem@solaris.test', password: 'correct horse battery' },
    ]);
  });

  // UI-014 / RR-038: the support line of the W-AUTH-09 frame, with the real address.
  test('the suspended screen names the support address as a mail link', async () => {
    fakeApi({ 'POST /api/auth/login': failure(403, 'account_suspended') });
    renderApp('/login');

    await fillIn('gizem@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const page = await screen.findByTestId('W-AUTH-09');
    expect(page).toHaveTextContent('Think this is a mistake? Write to solaris.sinema@gmail.com.');
    expect(screen.getByRole('link', { name: 'solaris.sinema@gmail.com' })).toHaveAttribute(
      'href',
      'mailto:solaris.sinema@gmail.com',
    );
  });

  test('Forgot password carries the e-mail typed so far', async () => {
    renderApp('/login');
    await userEvent.type(await screen.findByTestId('W-AUTH-02.email'), 'ada@solaris.test');

    await userEvent.click(screen.getByTestId('W-AUTH-02.forgot-password'));

    expect(await screen.findByTestId('W-AUTH-05.email')).toHaveValue('ada@solaris.test');
  });

  test('a first Google sign-in goes to Choose your username, then on to next', async () => {
    const google = fakeGoogle('google-token');
    fakeApi({
      'POST /api/auth/google': json({
        ...tokenResponse('g', user({ username: 'ada_lovelace' })),
        created: true,
      }),
    });
    const router = renderApp('/login?next=%2Fcoming-soon');

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    expect(await screen.findByTestId('W-AUTH-06')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/welcome/username');
    expect(screen.getByTestId('W-AUTH-06.username')).toHaveValue('ada_lovelace');
    expect(google.id.initialize).toHaveBeenCalled();
  });

  test('a long e-mail (40+ characters, no spaces) in the unverified notice wraps', async () => {
    const long = `${'a'.repeat(48)}@solaris.test`;
    fakeApi({ 'POST /api/auth/login': failure(403, 'email_not_verified') });
    renderApp('/login', { width: 360 });

    await fillIn(long, 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    const notice = await screen.findByTestId('W-AUTH-02.banner');
    expect(notice).toHaveTextContent(long);
    expect(notice.querySelector('[class*="overflow-wrap:anywhere"]')).not.toBeNull();
  });
});

describe('/stats opened from the app with a used or expired code (FR-01.20)', () => {
  test('asks to log in in the browser, then opens the statistics', async () => {
    fakeApi({
      'POST /api/auth/web-handoff/redeem': failure(401, 'unauthorized'),
      'POST /api/auth/login': json(tokenResponse('t')),
      'GET /api/profiles/ada': failure(404, 'not_found'),
    });
    const router = renderApp('/stats#code=used');

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?next=%2Fstats');
    expect(router.state.location.hash).toBe('');
    expect(screen.getByText(/You're in your browser\./)).toBeInTheDocument();
    expect(screen.getByText(/Close this tab to return to Solaris\./)).toBeInTheDocument();

    await fillIn('ada@solaris.test', 'correct horse battery');
    await userEvent.click(screen.getByTestId('W-AUTH-02.log-in'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/u/ada'));
    expect(router.state.location.search).toBe('?tab=stats');
  });
});
