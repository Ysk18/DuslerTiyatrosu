import type { Schemas } from '@solaris/api-types';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, expect, test, vi } from 'vitest';
import { markSuspended, signIn, signOutLocally, startSession } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { me, reply, requestedPaths, stubApi } from '../profile/testing.ts';
import { GENRES } from './testing.ts';

// The bookmark on each Coming Soon film (W-SOON-01, FR-06.6): add an upcoming film to the
// watchlist without opening its page.

function upcoming(id: number, title: string, date: string) {
  return {
    id,
    title,
    original_title: title,
    poster_path: null,
    genres: ['Drama'],
    release_date: date,
    turkish_date: true,
  } satisfies Schemas['UpcomingFilmDto'];
}

const LONG_LIGHT = upcoming(1, 'The Long Light', '2026-11-20');
const NORTHBOUND = upcoming(2, 'Northbound', '2026-12-04');
const WALL = { films: [LONG_LIGHT, NORTHBOUND], page: 1, has_more: false };

const state = (on_watchlist: boolean): Schemas['FilmStateDto'] => ({
  rating: null,
  on_watchlist,
  logged: false,
  viewings: 0,
  lists: [],
});

afterEach(() => signOutLocally());

function open() {
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/coming-soon'] });
  render(<RouterProvider router={router} />);
  return router;
}

test('W-SOON-01: a guest’s bookmark asks them to log in and comes back here (FR-06.6)', async () => {
  const fetchMock = stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': WALL,
  });
  signOutLocally(); // the startup refresh answered: nobody is signed in
  const user = userEvent.setup();

  const router = open();

  const bookmark = await screen.findByRole('button', {
    name: 'Log in to add The Long Light to your watchlist',
  });
  expect(bookmark).toHaveAttribute('data-testid', 'W-SOON-01.film-1.watchlist');
  expect(requestedPaths(fetchMock).some((path) => path.includes('/profiles/me/films/'))).toBe(
    false,
  );

  await user.click(bookmark);

  expect(router.state.location.pathname).toBe('/login');
  expect(new URLSearchParams(router.state.location.search).get('next')).toBe('/coming-soon');
});

test('W-SOON-01: a signed-in user sees which films are on their watchlist and adds one (FR-06.6)', async () => {
  signIn('token');
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': WALL,
    '/api/profiles/me/films/1': state(false),
    '/api/profiles/me/films/2': state(true),
    'PUT /api/watchlist/1': reply(204),
    'DELETE /api/watchlist/1': reply(204),
  });
  const user = userEvent.setup();

  open();

  const add = await screen.findByRole('button', { name: 'Add The Long Light to watchlist' });
  expect(add).toHaveAttribute('aria-pressed', 'false');
  const added = await screen.findByRole('button', { name: 'Remove Northbound from watchlist' });
  expect(added).toHaveAttribute('aria-pressed', 'true');
  expect(added).toHaveAttribute('data-testid', 'W-SOON-01.film-2.watchlist');

  await user.click(add);

  expect(await screen.findByText('Added to your watchlist')).toBeInTheDocument();
  const remove = screen.getByRole('button', { name: 'Remove The Long Light from watchlist' });
  expect(remove).toHaveAttribute('aria-pressed', 'true');
  expect(requestedPaths(fetchMock)).toContain('PUT /api/watchlist/1');

  await user.click(remove);

  expect(await screen.findByText('Removed from your watchlist')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Add The Long Light to watchlist' })).toHaveAttribute(
    'aria-pressed',
    'false',
  );
  expect(requestedPaths(fetchMock)).toContain('DELETE /api/watchlist/1');
});

test('W-SOON-01: the bookmark sits next to the film link, so pressing it does not open the film', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': WALL,
    '/api/profiles/me/films/1': state(false),
    '/api/profiles/me/films/2': state(false),
    'PUT /api/watchlist/1': reply(204),
  });
  const user = userEvent.setup();

  const router = open();

  const link = await screen.findByRole('link', { name: /The Long Light/ });
  const add = await screen.findByRole('button', { name: 'Add The Long Light to watchlist' });
  expect(link).not.toContainElement(add);

  await user.click(add);

  await screen.findByText('Added to your watchlist');
  expect(router.state.location.pathname).toBe('/coming-soon');

  // The list view has the bookmark too.
  await user.click(screen.getByRole('radio', { name: 'List' }));
  const rows = screen.getByRole('region', { name: 'November 2026' });
  expect(
    within(rows).getByRole('button', { name: 'Remove The Long Light from watchlist' }),
  ).toHaveAttribute('aria-pressed', 'true');
});

test('W-SOON-01: a failed change keeps the bookmark as it was and says why', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': WALL,
    '/api/profiles/me/films/1': state(false),
    '/api/profiles/me/films/2': state(false),
    'PUT /api/watchlist/1': reply(500, { error: { code: 'internal', message: 'Boom.' } }),
  });
  const user = userEvent.setup();

  open();

  await user.click(await screen.findByRole('button', { name: 'Add The Long Light to watchlist' }));

  expect(await screen.findByText("Couldn't change your watchlist. Try again.")).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Add The Long Light to watchlist' })).toHaveAttribute(
    'aria-pressed',
    'false',
  );
});

test('W-SOON-01: a film whose watchlist state does not load shows no bookmark', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': WALL,
    '/api/profiles/me/films/2': state(false),
  });

  open();

  await screen.findByRole('button', { name: 'Add Northbound to watchlist' });
  await waitFor(() =>
    expect(screen.queryByRole('button', { name: /The Long Light/ })).not.toBeInTheDocument(),
  );
  expect(screen.getByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
});

test('W-SOON-01: while the session is still starting, no bookmark shows, not even the guest one', async () => {
  // The startup refresh has not answered yet: the visitor may well be signed in.
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL) => {
      const path = String(input);
      if (path === '/api/auth/refresh') return new Promise<Response>(() => {});
      if (path === '/api/releases/upcoming/genres') return Response.json(GENRES);
      if (path === '/api/releases/upcoming') return Response.json(WALL);
      return Response.json(
        { error: { code: 'not_found', message: 'Not found.' } },
        { status: 404 },
      );
    }),
  );
  void startSession();

  open();

  expect(await screen.findByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /watchlist/ })).not.toBeInTheDocument();
});

test('W-SOON-01: a suspended account gets no bookmark', async () => {
  stubApi({ '/api/releases/upcoming/genres': GENRES, '/api/releases/upcoming': WALL });
  markSuspended();

  open();

  await waitFor(() => expect(screen.queryByRole('button', { name: /watchlist/ })).toBeNull());
});
