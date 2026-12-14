import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { screeningsRoutes } from './routes.tsx';
import { failure, fakeApi, json, votingNight } from './testing.ts';

function renderCreate() {
  const router = createMemoryRouter(screeningsRoutes, {
    initialEntries: ['/rooms/r-club/movie-nights/new'],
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

async function fill(user: ReturnType<typeof userEvent.setup>, start: string, deadline: string) {
  await user.type(screen.getByLabelText('Title (optional)'), 'Friday sci-fi');
  await user.type(screen.getByLabelText('Starts'), start);
  await user.type(screen.getByLabelText('Voting closes'), deadline);
}

test('creates the night in the room and opens it', async () => {
  const calls = fakeApi({ 'POST /api/movie-nights': json(votingNight, 201) });
  const user = userEvent.setup();

  const router = renderCreate();
  expect(screen.getByTestId('W-NIGHT-03')).toBeInTheDocument();
  expect(screen.getAllByText(/^Your time zone: /)).not.toHaveLength(0);
  await fill(user, '2026-12-04T21:00', '2026-12-03T23:00');
  await user.click(screen.getByTestId('W-NIGHT-03.create'));

  const body = calls.bodyOf('POST /api/movie-nights') as Record<string, string>;
  expect(body.room).toBe('r-club');
  expect(body.title).toBe('Friday sci-fi');
  expect(new Date(body.starts_at).getTime()).toBe(new Date(2026, 11, 4, 21, 0).getTime());
  expect(new Date(body.voting_deadline).getTime()).toBe(new Date(2026, 11, 3, 23, 0).getTime());
  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/movie-nights/n-friday'));
});

test('a deadline after the start is caught before sending', async () => {
  const calls = fakeApi({});
  const user = userEvent.setup();

  renderCreate();
  await fill(user, '2026-12-04T21:00', '2026-12-05T10:00');
  await user.click(screen.getByTestId('W-NIGHT-03.create'));

  expect(screen.getByRole('alert')).toHaveTextContent(
    'Voting has to close before the night starts.',
  );
  expect(calls.keys()).toEqual([]);
});

test('a start in the past is caught before sending', async () => {
  fakeApi({});
  const user = userEvent.setup();

  renderCreate();
  await fill(user, '2026-11-30T21:00', '2026-11-30T20:00');
  await user.click(screen.getByTestId('W-NIGHT-03.create'));

  expect(screen.getByRole('alert')).toHaveTextContent('Pick a time in the future.');
});

test("the server's refusal keeps the form", async () => {
  fakeApi({
    'POST /api/movie-nights': failure(
      422,
      'validation',
      'The start can be at most 180 days ahead.',
    ),
  });
  const user = userEvent.setup();

  renderCreate();
  await fill(user, '2026-12-04T21:00', '2026-12-03T23:00');
  await user.click(screen.getByTestId('W-NIGHT-03.create'));

  expect(await screen.findByRole('alert')).toHaveTextContent(
    'The start can be at most 180 days ahead.',
  );
  expect(screen.getByLabelText('Title (optional)')).toHaveValue('Friday sci-fi');
});
