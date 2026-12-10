import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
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

/** One page of a room list (SEC-SCR-05: 20 a page). */
function page<T>(items: T[], hasMore = false, number = 1) {
  return { items, page: number, has_more: hasMore };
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
    'GET /api/rooms/r-club/movie-nights': json(
      page([votingNight, { ...scheduledNight, id: 'n-old', title: null }]),
    ),
    'GET /api/rooms/r-club/film-events': json(page([festivalEvent])),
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
  expect(screen.queryByRole('button', { name: /Load more/ })).not.toBeInTheDocument();
});

test('a private conversation offers only a Movie Night', async () => {
  // #209 review: screenings refuses a Film Event in a private conversation (422).
  fakeApi({
    'GET /api/rooms/r-club': json({
      id: 'r-club',
      kind: 'direct',
      name: null,
      members: 2,
      role: 'member',
    }),
    'GET /api/rooms/r-club/movie-nights': json(page([votingNight])),
    'GET /api/rooms/r-club/film-events': json(page([])),
  });

  renderPlans();

  expect(await screen.findByRole('link', { name: 'New Movie Night' })).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'New Film Event' })).not.toBeInTheDocument();
  expect(screen.queryByRole('list', { name: 'Film Events' })).not.toBeInTheDocument();
});

test('loads older nights a page at a time and keeps the events', async () => {
  const user = userEvent.setup();
  const calls = fakeApi({
    'GET /api/rooms/r-club/movie-nights': json(page([votingNight], true)),
    'GET /api/rooms/r-club/movie-nights?page=2': json(
      page([votingNight, { ...scheduledNight, id: 'n-old', title: 'Last summer' }], false, 2),
    ),
    'GET /api/rooms/r-club/film-events': json(page([festivalEvent])),
  });

  renderPlans();
  await user.click(await screen.findByTestId('W-NIGHT-02.more-nights'));

  const nights = await screen.findByRole('list', { name: 'Movie Nights' });
  expect(await within(nights).findByText('Last summer')).toBeInTheDocument();
  expect(within(nights).getAllByRole('link')).toHaveLength(2);
  expect(screen.queryByTestId('W-NIGHT-02.more-nights')).not.toBeInTheDocument();
  expect(screen.queryByTestId('W-NIGHT-02.more-events')).not.toBeInTheDocument();
  expect(calls.keys()).toContain('GET /api/rooms/r-club/movie-nights?page=2');
  expect(
    within(screen.getByRole('list', { name: 'Film Events' })).getAllByRole('link'),
  ).toHaveLength(1);
});

test('a failed page keeps the list and lets the member try again', async () => {
  const user = userEvent.setup();
  fakeApi({
    'GET /api/rooms/r-club/movie-nights': json(page([votingNight])),
    'GET /api/rooms/r-club/film-events': json(page([festivalEvent], true)),
    'GET /api/rooms/r-club/film-events?page=2': failure(500, 'internal', 'internal server error'),
  });

  renderPlans();
  await user.click(await screen.findByTestId('W-NIGHT-02.more-events'));

  expect(await screen.findByRole('alert')).toBeInTheDocument();
  expect(
    within(screen.getByRole('list', { name: 'Film Events' })).getAllByRole('link'),
  ).toHaveLength(1);
  expect(screen.getByTestId('W-NIGHT-02.more-events')).toBeEnabled();
});

test('a room the viewer is not in is not available', async () => {
  fakeApi({
    'GET /api/rooms/r-club/movie-nights': failure(404, 'not_found'),
    'GET /api/rooms/r-club/film-events': failure(404, 'not_found'),
  });

  renderPlans();

  expect(await screen.findByText('This room is not available.')).toBeInTheDocument();
});

test("a late answer for the previous room does not replace the new room's plans", async () => {
  let answerOld: (response: Response) => void = () => {};
  fakeApi({
    'GET /api/rooms/r-old/movie-nights': () =>
      new Promise<Response>((resolve) => (answerOld = resolve)),
    'GET /api/rooms/r-old/film-events': json(page([])),
    'GET /api/rooms/r-club/movie-nights': json(page([votingNight])),
    'GET /api/rooms/r-club/film-events': json(page([])),
  });
  const router = createMemoryRouter(screeningsRoutes, {
    initialEntries: ['/rooms/r-old/plans'],
  });
  render(<RouterProvider router={router} />);

  await router.navigate('/rooms/r-club/plans');
  const nights = await screen.findByRole('list', { name: 'Movie Nights' });
  expect(within(nights).getByRole('link')).toHaveTextContent('Friday sci-fi');

  answerOld(Response.json(page([{ ...scheduledNight, id: 'n-old', title: 'Old room' }])));
  await new Promise((resolve) => setTimeout(resolve, 0));

  expect(screen.queryByText('Old room')).not.toBeInTheDocument();
  expect(
    within(screen.getByRole('list', { name: 'Movie Nights' })).getAllByRole('link'),
  ).toHaveLength(1);
});
