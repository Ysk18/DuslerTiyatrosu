import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { failure, fakeApi, json, tokenResponse, user } from '../../test/api.ts';
import { fakeGoogle } from '../../test/google.ts';
import { renderApp } from '../../test/render.tsx';
import SuspendedScreen from './SuspendedScreen.tsx';

const accepted = () => new Response(null, { status: 202 });

afterEach(() => {
  vi.unstubAllEnvs();
  signOutLocally();
});

describe('W-AUTH-04 · Check your inbox', () => {
  test('without an e-mail from the page before, it shows the general ticket and no resend', async () => {
    renderApp('/register/check-inbox');

    expect(await screen.findByTestId('W-AUTH-04')).toHaveTextContent('Check your inbox');
    expect(screen.getByText('Your e-mail')).toBeInTheDocument();
    expect(screen.queryByTestId('W-AUTH-04.resend-link')).not.toBeInTheDocument();
  });

  test('the reset variant says the same for every address and goes back to Log in', async () => {
    fakeApi({ 'POST /api/auth/password/forgot': accepted });
    const router = renderApp('/forgot-password');

    await userEvent.type(await screen.findByTestId('W-AUTH-05.email'), 'nobody@solaris.test');
    await userEvent.click(screen.getByTestId('W-AUTH-05.send-link'));

    const page = await screen.findByTestId('W-AUTH-04');
    expect(router.state.location.pathname).toBe('/forgot-password/sent');
    expect(page).toHaveTextContent(
      "If there's an account for this e-mail, we've sent a link to reset your password.",
    );
    expect(page).toHaveTextContent('Link valid for 30 minutes');
    expect(screen.getByTestId('W-AUTH-04.back-to-log-in')).toHaveAttribute('href', '/login');
  });
});

describe('W-AUTH-05 · Forgot password', () => {
  test('an address that is not an e-mail is explained before anything is sent', async () => {
    const server = fakeApi({ 'POST /api/auth/password/forgot': accepted });
    renderApp('/forgot-password');

    await userEvent.type(await screen.findByTestId('W-AUTH-05.email'), 'not-an-email');
    await userEvent.click(screen.getByTestId('W-AUTH-05.send-link'));

    expect(await screen.findByTestId('W-AUTH-05.email-error')).toHaveTextContent(
      'Enter an e-mail like name@example.com',
    );
    expect(server.count('POST /api/auth/password/forgot')).toBe(0);
  });

  test('a rate limit counts down instead of saying it failed (UI-131)', async () => {
    fakeApi({
      'POST /api/auth/password/forgot': failure(429, 'rate_limited', 'x', { 'Retry-After': '30' }),
    });
    renderApp('/forgot-password');

    await userEvent.type(await screen.findByTestId('W-AUTH-05.email'), 'ada@solaris.test');
    await userEvent.click(screen.getByTestId('W-AUTH-05.send-link'));

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-AUTH-05.send-link')).toHaveTextContent(/Try again in 0:[23]\d/),
    );
    expect(screen.queryByTestId('W-AUTH-05.banner')).not.toBeInTheDocument();
  });
});

describe('W-AUTH-07 · Verify e-mail', () => {
  const PASSWORD = 'correct horse battery staple';
  const account = () => json({ username: 'ada', created_at: '2026-11-14T12:04:00Z' });

  test('opening the link verifies nothing: it names the account and asks for the password', async () => {
    const server = fakeApi({ 'POST /api/auth/verify-email/check': account() });
    const router = renderApp('/verify-email#token=abc');

    expect(await screen.findByTestId('W-AUTH-07.account')).toHaveTextContent('@ada');
    expect(screen.getByTestId('W-AUTH-07.account')).toHaveTextContent('Created 14 Nov 2026');
    expect(screen.getByTestId('W-AUTH-07')).toHaveTextContent('Verify your e-mail');
    expect(screen.getByTestId('W-AUTH-07.password')).toBeInTheDocument();
    expect(server.bodies('POST /api/auth/verify-email/check')).toEqual([{ token: 'abc' }]);
    // SR-04: a mail scanner or a stranger opening the link must not verify the account.
    expect(server.count('POST /api/auth/verify-email')).toBe(0);
    expect(router.state.location.hash).toBe('');
    expect(screen.getByTestId('W-AUTH-07.forgot-password')).toHaveAttribute(
      'href',
      '/forgot-password',
    );
  });

  test('the password and the button verify once and offer Log in', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email/check': account(),
      'POST /api/auth/verify-email': () => new Response(null, { status: 204 }),
    });
    renderApp('/verify-email#token=abc');

    await userEvent.type(await screen.findByTestId('W-AUTH-07.password'), PASSWORD);
    await userEvent.click(screen.getByTestId('W-AUTH-07.verify'));

    expect(await screen.findByText("You're verified")).toBeInTheDocument();
    expect(server.bodies('POST /api/auth/verify-email')).toEqual([
      { token: 'abc', password: PASSWORD },
    ]);
    expect(screen.getByTestId('W-AUTH-07.log-in')).toHaveAttribute('href', '/login');
    expect(screen.queryByTestId('W-SYSTEM-05.header')).not.toBeInTheDocument();
  });

  test('a wrong password is explained and the same link can try again', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email/check': account(),
      'POST /api/auth/verify-email': [
        failure(401, 'unauthorized'),
        () => new Response(null, { status: 204 }),
      ],
    });
    renderApp('/verify-email#token=abc');

    await userEvent.type(await screen.findByTestId('W-AUTH-07.password'), 'not my password');
    await userEvent.click(screen.getByTestId('W-AUTH-07.verify'));

    expect(await screen.findByTestId('W-AUTH-07.password-error')).toHaveTextContent(
      "That password isn't right for this account. Try again.",
    );
    await userEvent.clear(screen.getByTestId('W-AUTH-07.password'));
    await userEvent.type(screen.getByTestId('W-AUTH-07.password'), PASSWORD);
    await userEvent.click(screen.getByTestId('W-AUTH-07.verify'));

    expect(await screen.findByText("You're verified")).toBeInTheDocument();
    expect(server.count('POST /api/auth/verify-email')).toBe(2);
  });

  test('an empty password is explained before anything is sent', async () => {
    const server = fakeApi({ 'POST /api/auth/verify-email/check': account() });
    renderApp('/verify-email#token=abc');

    await userEvent.click(await screen.findByTestId('W-AUTH-07.verify'));

    expect(await screen.findByTestId('W-AUTH-07.password-error')).toHaveTextContent(
      'Enter your password.',
    );
    expect(server.count('POST /api/auth/verify-email')).toBe(0);
  });

  test('a used or expired link offers a new link and Log in (UI-059)', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email/check': failure(422, 'validation', 'invalid or expired link'),
      'POST /api/auth/verify-email/resend': accepted,
    });
    const router = renderApp('/verify-email#token=old');

    expect(await screen.findByText('This link has expired')).toBeInTheDocument();
    expect(screen.getByText(/This link has expired or was already used\./)).toBeInTheDocument();
    expect(screen.getByTestId('W-AUTH-07.log-in')).toHaveAttribute('href', '/login');

    await userEvent.click(screen.getByTestId('W-AUTH-07.send-new-link'));
    await userEvent.type(screen.getByTestId('W-AUTH-07.email'), 'ece@solaris.test');
    await userEvent.click(screen.getByTestId('W-AUTH-07.send'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/register/check-inbox'));
    expect(server.bodies('POST /api/auth/verify-email/resend')).toEqual([
      { email: 'ece@solaris.test' },
    ]);
    expect(server.count('POST /api/auth/verify-email')).toBe(0);
  });

  test('without a token (a reload) it asks to open the mail link again (WID-002)', async () => {
    renderApp('/verify-email');

    expect(await screen.findByText('Open the link again')).toBeInTheDocument();
    expect(screen.getByTestId('W-AUTH-07')).not.toHaveTextContent('expired');
    expect(screen.getByTestId('W-AUTH-07.send-new-link')).toBeInTheDocument();
  });

  // Pasting a link into the tab that shows the page changes only the fragment: nothing reloads.
  test('a link pasted into the same tab opens it, and leaves the address', async () => {
    const server = fakeApi({ 'POST /api/auth/verify-email/check': account() });
    const router = renderApp('/verify-email');
    await screen.findByText('Open the link again');

    await act(() => router.navigate('/verify-email#token=pasted'));

    expect(await screen.findByTestId('W-AUTH-07.account')).toHaveTextContent('@ada');
    expect(server.bodies('POST /api/auth/verify-email/check')).toEqual([{ token: 'pasted' }]);
    expect(router.state.location.hash).toBe('');
  });

  test('a limited new link counts down instead of blaming the connection (WID-007)', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email/check': failure(422, 'validation', 'invalid or expired link'),
      'POST /api/auth/verify-email/resend': failure(429, 'rate_limited', 'x', {
        'Retry-After': '600',
      }),
    });
    renderApp('/verify-email#token=old');
    await userEvent.click(await screen.findByTestId('W-AUTH-07.send-new-link'));
    await userEvent.type(screen.getByTestId('W-AUTH-07.email'), 'ece@solaris.test');
    await userEvent.click(screen.getByTestId('W-AUTH-07.send'));

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-AUTH-07.send')).toHaveTextContent(/Try again in (10:00|9:5\d)/),
    );
    expect(screen.queryByTestId('W-AUTH-07.email-error')).not.toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-AUTH-07.send'));
    expect(server.count('POST /api/auth/verify-email/resend')).toBe(1);
  });

  test('no connection can check the same link again', async () => {
    const server = fakeApi({
      'POST /api/auth/verify-email/check': [failure(503, 'unknown'), account()],
    });
    renderApp('/verify-email#token=abc');

    await userEvent.click(await screen.findByTestId('W-AUTH-07.try-again'));

    expect(await screen.findByTestId('W-AUTH-07.password')).toBeInTheDocument();
    expect(server.count('POST /api/auth/verify-email/check')).toBe(2);
    expect(server.count('POST /api/auth/verify-email')).toBe(0);
  });
});

describe('W-AUTH-08 · Reset password', () => {
  // WID-002: a reload loses the token (it is kept nowhere on purpose); the link still works.
  test('without a link token the page asks to open the mail link again', async () => {
    renderApp('/reset-password');

    expect(await screen.findByText('Open the link again')).toBeInTheDocument();
    expect(screen.getByTestId('W-AUTH-08')).not.toHaveTextContent('expired');
    expect(screen.getByTestId('W-AUTH-08.send-new-reset-link')).toHaveAttribute(
      'href',
      '/forgot-password',
    );
  });

  test('the token is kept in no storage and not in the address (WID-002)', async () => {
    const setItem = vi.spyOn(Storage.prototype, 'setItem');
    fakeApi({
      'POST /api/auth/password/reset/check': () => new Response(null, { status: 204 }),
    });
    const router = renderApp('/reset-password#token=secret-token');
    await screen.findByTestId('W-AUTH-08.new-password');

    expect(JSON.stringify(router.state.location)).not.toContain('secret-token');
    expect(JSON.stringify(setItem.mock.calls)).not.toContain('secret-token');
    setItem.mockRestore();
  });

  test('a link pasted into the same tab opens it and is kept nowhere either', async () => {
    const setItem = vi.spyOn(Storage.prototype, 'setItem');
    const server = fakeApi({
      'POST /api/auth/password/reset/check': () => new Response(null, { status: 204 }),
    });
    const router = renderApp('/reset-password');
    await screen.findByText('Open the link again');

    await act(() => router.navigate('/reset-password#token=secret-token'));

    expect(await screen.findByTestId('W-AUTH-08.new-password')).toBeInTheDocument();
    expect(server.bodies('POST /api/auth/password/reset/check')).toEqual([
      { token: 'secret-token' },
    ]);
    expect(JSON.stringify(router.state.location)).not.toContain('secret-token');
    expect(JSON.stringify(setItem.mock.calls)).not.toContain('secret-token');
    setItem.mockRestore();
  });

  test('a newer link pasted over an expired one starts anew and saves with its own token', async () => {
    const server = fakeApi({
      'POST /api/auth/password/reset/check': [
        failure(422, 'validation', 'invalid or expired link'),
        () => new Response(null, { status: 204 }),
      ],
      'POST /api/auth/password/reset': () => new Response(null, { status: 204 }),
    });
    const router = renderApp('/reset-password#token=old');
    await screen.findByText('This link has expired');

    await act(() => router.navigate('/reset-password#token=new'));
    await userEvent.type(
      await screen.findByTestId('W-AUTH-08.new-password'),
      'a much longer password',
    );
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByText('Password saved')).toBeInTheDocument();
    expect(server.bodies('POST /api/auth/password/reset')).toEqual([
      { token: 'new', new_password: 'a much longer password' },
    ]);
  });

  test('a short password is explained and the link stays usable', async () => {
    const server = fakeApi({});
    renderApp('/reset-password#token=t1');

    await userEvent.type(await screen.findByTestId('W-AUTH-08.new-password'), 'short');
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByTestId('W-AUTH-08.new-password-error')).toHaveTextContent(
      'Use at least 10 characters.',
    );
    expect(screen.getByTestId('W-AUTH-08.save-password')).toBeInTheDocument();
    expect(server.count('POST /api/auth/password/reset')).toBe(0);
  });

  test('a new password is saved with the token, and Log in is offered', async () => {
    const server = fakeApi({
      'POST /api/auth/password/reset': () => new Response(null, { status: 204 }),
    });
    const router = renderApp('/reset-password#token=t1');
    expect(router.state.location.hash).toBe('');

    await userEvent.type(
      await screen.findByTestId('W-AUTH-08.new-password'),
      'a much longer password',
    );
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByText('Password saved')).toBeInTheDocument();
    expect(server.bodies('POST /api/auth/password/reset')).toEqual([
      { token: 't1', new_password: 'a much longer password' },
    ]);
    expect(screen.getByTestId('W-AUTH-08.log-in')).toHaveAttribute('href', '/login');
  });

  test('a used link says it expired on open, before the form (BG-ID-03)', async () => {
    const server = fakeApi({
      'POST /api/auth/password/reset/check': failure(422, 'validation', 'invalid or expired link'),
    });
    renderApp('/reset-password#token=used');

    expect(await screen.findByText('This link has expired')).toBeInTheDocument();
    expect(screen.queryByTestId('W-AUTH-08.new-password')).not.toBeInTheDocument();
    expect(server.bodies('POST /api/auth/password/reset/check')).toEqual([{ token: 'used' }]);
  });

  test('a usable link shows the form, with the strength meter (BG-ID-02)', async () => {
    fakeApi({
      'POST /api/auth/password/reset/check': () => new Response(null, { status: 204 }),
      'POST /api/auth/password-strength': json({ score: 3, ok: true, reason: null }),
    });
    renderApp('/reset-password#token=t1');

    await userEvent.type(
      await screen.findByTestId('W-AUTH-08.new-password'),
      'a much longer password',
    );

    expect(await screen.findByTestId('W-AUTH-08.new-password-strength')).toHaveTextContent(
      'Good · 3/4',
    );
    expect(screen.getByTestId('W-AUTH-08.password-ok')).toHaveTextContent('Good password');
  });

  test('a used link says it expired after Save and offers a new one', async () => {
    fakeApi({
      'POST /api/auth/password/reset': failure(422, 'validation', 'invalid or expired link'),
    });
    renderApp('/reset-password#token=used');

    await userEvent.type(
      await screen.findByTestId('W-AUTH-08.new-password'),
      'a much longer password',
    );
    await userEvent.click(screen.getByTestId('W-AUTH-08.save-password'));

    expect(await screen.findByTestId('W-AUTH-08.send-new-reset-link')).toBeInTheDocument();
  });
});

describe('W-AUTH-06 · Choose your username', () => {
  test('opened by anyone but a first Google sign-in, it goes on to Home (UI-125)', async () => {
    fakeApi({});
    const router = renderApp('/welcome/username', { as: user() });

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });

  test('"Now open" shows only a name the user can have (WID-037)', async () => {
    fakeGoogle('google-token');
    fakeApi({
      'POST /api/auth/google': json({
        ...tokenResponse('g', user({ username: 'cinema_4821' })),
        created: true,
      }),
      'GET /api/users/username-available?username=ada': json({ available: false, reason: 'taken' }),
      'GET /api/users/username-available?username=ada_l': json({ available: true, reason: null }),
    });
    renderApp('/login');
    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    const field = await screen.findByTestId('W-AUTH-06.username');
    expect(screen.getByText('Suggested for you · available')).toBeInTheDocument();
    expect(screen.getByText('Now open')).toBeInTheDocument();

    await userEvent.clear(field);
    await userEvent.type(field, 'ada');
    expect(screen.queryByText('Now open')).not.toBeInTheDocument();
    expect(await screen.findByTestId('W-AUTH-06.username-error')).toHaveTextContent(
      'That username is taken.',
    );
    expect(screen.queryByText('Now open')).not.toBeInTheDocument();

    await userEvent.type(field, '_l');
    expect(await screen.findByTestId('W-AUTH-06.username-available')).toBeInTheDocument();
    expect(screen.getByText('Now open')).toBeInTheDocument();
  });

  test('a guest is asked to log in first', async () => {
    const router = renderApp('/welcome/username');

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/login'));
  });
});

describe('W-AUTH-09 · Account suspended', () => {
  test('says the account is suspended and offers only Log out', async () => {
    fakeApi({ 'POST /api/auth/logout': () => new Response(null, { status: 204 }) });
    const router = createMemoryRouter(
      [
        { path: '/', element: <p>landing</p> },
        { path: '/x', element: <SuspendedScreen /> },
      ],
      { initialEntries: ['/x'] },
    );
    render(<RouterProvider router={router} />);

    const page = screen.getByTestId('W-AUTH-09');
    expect(page).toHaveTextContent('Your account is suspended');
    expect(page).toHaveTextContent("While your account is suspended, you can't use Solaris.");
    expect(screen.getAllByRole('button')).toHaveLength(1);
    await userEvent.click(screen.getByTestId('W-AUTH-09.log-out'));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });

  const suspendedPage = () => {
    const router = createMemoryRouter([{ path: '/x', element: <SuspendedScreen /> }], {
      initialEntries: ['/x'],
    });
    render(<RouterProvider router={router} />);
  };

  test('shows the reason and the end date from the suspension notice (BG-ID-04)', async () => {
    const server = fakeApi({
      'POST /api/auth/suspension': json({
        reason: 'Repeated spoilers without spoiler tags in public rooms.',
        starts_at: '2026-12-01T10:00:00Z',
        ends_at: '2026-12-24T10:00:00Z',
      }),
    });
    suspendedPage();

    expect(await screen.findByTestId('W-AUTH-09.reason')).toHaveTextContent(
      'Reason from the Solaris teamRepeated spoilers without spoiler tags in public rooms.',
    );
    expect(screen.getByTestId('W-AUTH-09.until')).toHaveTextContent('Until 24 Dec 2026.');
    // The web proves itself with the refresh cookie: no body.
    expect(server.calls('POST /api/auth/suspension')[0].init.body).toBeUndefined();
  });

  test('a suspension without an end reads "Until it\'s lifted."', async () => {
    fakeApi({
      'POST /api/auth/suspension': json({ reason: 'Spam.', starts_at: '2026-12-01T10:00:00Z' }),
    });
    suspendedPage();

    expect(await screen.findByTestId('W-AUTH-09.until')).toHaveTextContent("Until it's lifted.");
  });

  test('without a notice the page has no date and no reason card', async () => {
    const server = fakeApi({ 'POST /api/auth/suspension': failure(404, 'not_found') });
    suspendedPage();

    await vi.waitFor(() => expect(server.count('POST /api/auth/suspension')).toBe(1));
    expect(screen.getByTestId('W-AUTH-09')).toHaveTextContent('solaris.sinema@gmail.com');
    expect(screen.queryByTestId('W-AUTH-09.reason')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-AUTH-09.until')).not.toBeInTheDocument();
  });
});

describe('W-AUTH-01 · Landing', () => {
  test('a guest at the root address sees the landing page, not Home', async () => {
    fakeApi({ 'POST /api/auth/refresh': failure(401, 'unauthorized') });
    renderApp('/');

    const page = await screen.findByTestId('W-AUTH-01');
    expect(page).toHaveTextContent('Every profile is a small cinema');
    // RR-035: the hero heading's lines are balanced; on a phone its width breaks them as the frame
    // does (W-AUTH-01.phone), which balancing would undo.
    expect(screen.getByRole('heading', { level: 1 })).toHaveClass(
      'max-w-75',
      'tablet:text-balance',
    );
    expect(screen.getByTestId('W-AUTH-01.create-account')).toHaveAttribute('href', '/register');
    expect(screen.getByTestId('W-AUTH-01.log-in')).toHaveAttribute('href', '/login');
    // No store badges that do nothing (UI-126), no screenshot placeholders.
    expect(page).not.toHaveTextContent('App Store');
    expect(page).not.toHaveTextContent('APP SCREENSHOT');
    // Issue 488: each feature shows a picture of the app, described, with its size given.
    const shots = [0, 1, 2].map((index) => screen.getByTestId(`W-AUTH-01.shot-${index}`));
    expect(shots.map((shot) => shot.getAttribute('alt'))).toEqual([
      "A cinema: Ada's name, a line about her taste and her four favorite films.",
      'Film twins: people with a match percent and the favorites they share.',
      "A Movie Night result: tonight's film, who said yes, the countdown and where to watch it.",
    ]);
    for (const shot of shots) {
      expect(shot).toHaveAttribute('width', '780');
      expect(shot).toHaveAttribute('height', '1120');
      expect(shot).toHaveAttribute('loading', 'lazy');
    }
  });

  test('after an account deletion it says so once, then forgets it', async () => {
    fakeApi({});
    const router = renderApp('/register');
    await screen.findByTestId('W-AUTH-03');

    await router.navigate('/', { state: { accountDeleted: true } });

    expect(await screen.findByTestId('W-AUTH-01.toast')).toHaveTextContent(
      'Your account was deleted.',
    );
    await vi.waitFor(() => expect(router.state.location.state).toBeNull());
  });
});
