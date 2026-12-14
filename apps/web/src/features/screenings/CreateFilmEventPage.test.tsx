import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { screeningsRoutes } from './routes.tsx';
import { failure, fakeApi, festivalEvent, filmSearch, json } from './testing.ts';

function renderCreate() {
  const router = createMemoryRouter(screeningsRoutes, {
    initialEntries: ['/rooms/r-club/film-events/new'],
  });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => {
  signIn('token');
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 1, 12, 0));
});
afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

async function fill(user: ReturnType<typeof userEvent.setup>, ticket: string) {
  await user.type(screen.getByLabelText('Film'), 'Perfect');
  await user.click(screen.getByRole('button', { name: 'Search' }));
  await user.click(await screen.findByRole('button', { name: 'Choose Perfect Days (2023)' }));
  await user.type(screen.getByLabelText('Date and time'), '2026-12-12T20:30');
  await user.type(screen.getByLabelText('Venue name'), 'Atlas 1948');
  await user.type(screen.getByLabelText('Venue address'), 'İstiklal Cd. 131');
  await user.type(screen.getByLabelText('Ticket link (optional)'), ticket);
}

test('creates the event with the chosen film and opens it', async () => {
  const calls = fakeApi({
    'GET /api/films?q=Perfect': json(filmSearch),
    'POST /api/film-events': json(festivalEvent, 201),
  });
  const user = userEvent.setup();

  const router = renderCreate();
  expect(screen.getByTestId('W-EVENT-01')).toBeInTheDocument();
  await fill(user, 'https://tickets.example/atlas');
  expect(screen.getByText('Chosen: Perfect Days (2023)')).toBeInTheDocument();
  await user.click(screen.getByTestId('W-EVENT-01.create'));

  const body = calls.bodyOf('POST /api/film-events') as Record<string, unknown>;
  expect(body).toMatchObject({
    room: 'r-club',
    film: 976893,
    venue_name: 'Atlas 1948',
    venue_address: 'İstiklal Cd. 131',
    ticket_url: 'https://tickets.example/atlas',
    festival_url: null,
    note: null,
  });
  expect(new Date(body.starts_at as string).getTime()).toBe(
    new Date(2026, 11, 12, 20, 30).getTime(),
  );
  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/film-events/e-atlas'));
});

test('an http link is refused before sending, and the form stays', async () => {
  const calls = fakeApi({ 'GET /api/films?q=Perfect': json(filmSearch) });
  const user = userEvent.setup();

  renderCreate();
  await fill(user, 'http://tickets.example');
  await user.click(screen.getByTestId('W-EVENT-01.create'));

  expect(screen.getByRole('alert')).toHaveTextContent('Use a secure https:// link');
  expect(calls.keys()).toEqual(['GET /api/films?q=Perfect']);
  expect(screen.getByLabelText('Venue name')).toHaveValue('Atlas 1948');
});

test('without a film nothing is sent', async () => {
  fakeApi({});
  const user = userEvent.setup();

  renderCreate();
  await user.click(screen.getByTestId('W-EVENT-01.create'));

  expect(screen.getByRole('alert')).toHaveTextContent('Choose a film.');
});

test("the server's refusal shows its reason", async () => {
  fakeApi({
    'GET /api/films?q=Perfect': json(filmSearch),
    'POST /api/film-events': failure(422, 'validation', 'Links to this site are blocked.'),
  });
  const user = userEvent.setup();

  renderCreate();
  await fill(user, 'https://blocked.example');
  await user.click(screen.getByTestId('W-EVENT-01.create'));

  expect(await screen.findByRole('alert')).toHaveTextContent('Links to this site are blocked.');
});
