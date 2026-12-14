import { render, screen, within } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { beforeEach, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { FakeChannel } from './testing.ts';

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

function renderLanding() {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: ['/'] })} />);
  return screen.findByTestId('W-AUTH-01');
}

test('W-AUTH-01: the landing says what Solaris is and offers to join or log in', async () => {
  const page = await renderLanding();

  expect(
    within(page).getByRole('heading', { level: 1, name: 'Every profile is a small cinema' }),
  ).toBeInTheDocument();
  expect(
    within(page).getByText(
      'Log the films you see, find the people who love the same ones, and plan nights together, online or at a real screening.',
    ),
  ).toBeInTheDocument();
  expect(within(page).getByTestId('W-AUTH-01.create-account')).toHaveAttribute('href', '/register');
  expect(within(page).getByTestId('W-AUTH-01.log-in')).toHaveAttribute('href', '/login');
});

test('W-AUTH-01: the three features, with screenshot placeholders', async () => {
  const page = await renderLanding();

  for (const name of ['Your cinema', 'Film twins', 'Rooms and Movie Nights']) {
    expect(within(page).getByRole('heading', { level: 2, name })).toBeInTheDocument();
  }
  expect(within(page).getByText('APP SCREENSHOT · FILM TWINS')).toBeInTheDocument();
});

test('W-AUTH-01: the store badges are pictures only, never links', async () => {
  const page = await renderLanding();

  expect(within(page).getByText('App Store')).toBeInTheDocument();
  expect(within(page).getByText('Google Play')).toBeInTheDocument();
  expect(within(page).queryByRole('link', { name: /app store|google play/i })).toBeNull();
});

test('W-AUTH-01: the footer credits TMDB', async () => {
  await renderLanding();

  expect(
    screen.getByText(/This product uses the TMDB API but is not endorsed or certified by TMDB\./),
  ).toBeInTheDocument();
});
