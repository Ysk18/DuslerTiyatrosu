import { render, screen, within } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { screeningsRoutes } from './routes.tsx';
import { failure, fakeApi, festivalEvent, json, scheduledNight, votingNight } from './testing.ts';

function renderPlans() {
  const router = createMemoryRouter(screeningsRoutes, {
    initialEntries: ['/rooms/r-club/plans'],
  });
  render(<RouterProvider router={router} />);
}

beforeEach(() => {
  signIn('token');
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date('2026-12-01T12:00:00Z'));
});
afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("lists the room's nights and events with links to plan new ones", async () => {
  fakeApi({
    'GET /api/rooms/r-club/movie-nights': json([
      votingNight,
      { ...scheduledNight, id: 'n-old', title: null },
    ]),
    'GET /api/rooms/r-club/film-events': json([festivalEvent]),
  });

  renderPlans();

  const nights = await screen.findByRole('list', { name: 'Movie Nights' });
  const nightLinks = within(nights).getAllByRole('link');
  expect(nightLinks[0]).toHaveAttribute('href', '/movie-nights/n-friday');
  expect(nightLinks[0]).toHaveTextContent('Friday sci-fi');
  expect(nightLinks[0]).toHaveTextContent('Voting');
  expect(nightLinks[1]).toHaveTextContent('Movie Night');
  expect(nightLinks[1]).toHaveTextContent('Fallen Leaves');
  const events = screen.getByRole('list', { name: 'Film Events' });
  expect(within(events).getByRole('link')).toHaveAttribute('href', '/film-events/e-atlas');
  expect(screen.getByRole('link', { name: 'New Movie Night' })).toHaveAttribute(
    'href',
    '/rooms/r-club/movie-nights/new',
  );
  expect(screen.getByRole('link', { name: 'New Film Event' })).toHaveAttribute(
    'href',
    '/rooms/r-club/film-events/new',
  );
});

test('a room the viewer is not in is not available', async () => {
  fakeApi({
    'GET /api/rooms/r-club/movie-nights': failure(404, 'not_found'),
    'GET /api/rooms/r-club/film-events': failure(404, 'not_found'),
  });

  renderPlans();

  expect(await screen.findByText('This room is not available.')).toBeInTheDocument();
});
