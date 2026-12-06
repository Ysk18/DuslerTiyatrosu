import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { getSession, signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { FakeChannel, failure, fakeApi, json, tokenResponse, user } from './testing.ts';

const ece = user({ username: 'ece', has_password: false, google_linked: true });

function renderWelcome(path = '/welcome/username?next=%2Fsettings%2Faccount') {
  startSessionWith(tokenResponse('t', ece));
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('W-AUTH-06 · Choose your username', () => {
  test('a guest is sent to Log in', async () => {
    const router = createMemoryRouter(appRoutes, { initialEntries: ['/welcome/username'] });
    render(<RouterProvider router={router} />);

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/login');
  });

  test('suggests the generated name with the rules', async () => {
    renderWelcome();

    const page = await screen.findByTestId('W-AUTH-06');
    expect(within(page).getByRole('heading', { name: 'Pick your username' })).toBeInTheDocument();
    expect(page).toHaveTextContent(
      "It's how people find your cinema. Keep our suggestion or make it yours. You can change it later.",
    );
    expect(within(page).getByLabelText('Username')).toHaveValue('ece');
    expect(within(page).getByText('3–30 characters: a–z, 0–9 and _')).toBeInTheDocument();
  });

  test('keeping the suggestion goes on without saving anything', async () => {
    const server = fakeApi({ 'GET /api/auth/me': json(ece) });
    const router = renderWelcome();

    await userEvent.click(await screen.findByTestId('W-AUTH-06.continue'));

    expect(await screen.findByTestId('W-ACCOUNT-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/account');
    expect(server.count('PATCH /api/users/me/username')).toBe(0);
  });

  test('a new name is saved, then the user goes on', async () => {
    const renamed = { ...ece, username: 'ece_films' };
    const server = fakeApi({
      'PATCH /api/users/me/username': json(renamed),
      'GET /api/auth/me': json(renamed),
    });
    const router = renderWelcome();

    const field = await screen.findByLabelText('Username');
    await userEvent.clear(field);
    await userEvent.type(field, 'Ece_Films');
    await userEvent.click(screen.getByTestId('W-AUTH-06.continue'));

    expect(await screen.findByTestId('W-ACCOUNT-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/account');
    expect(server.bodies('PATCH /api/users/me/username')).toEqual([{ username: 'ece_films' }]);
    expect(getSession()).toMatchObject({ user: { username: 'ece_films' } });
  });

  test('a taken or invalid name stays on the page with the reason', async () => {
    fakeApi({ 'PATCH /api/users/me/username': failure(409, 'conflict', 'username taken') });
    renderWelcome('/welcome/username');

    const field = await screen.findByLabelText('Username');
    await userEvent.clear(field);
    await userEvent.type(field, 'x');
    await userEvent.click(screen.getByTestId('W-AUTH-06.continue'));
    expect(await screen.findByTestId('W-AUTH-06.username-error')).toHaveTextContent(
      'Use 3–30 lowercase letters, numbers or _.',
    );

    await userEvent.clear(field);
    await userEvent.type(field, 'ada');
    await userEvent.click(screen.getByTestId('W-AUTH-06.continue'));
    expect(await screen.findByTestId('W-AUTH-06.username-error')).toHaveTextContent(
      'That username is taken.',
    );
    expect(screen.getByTestId('W-AUTH-06')).toBeInTheDocument();
  });
});
