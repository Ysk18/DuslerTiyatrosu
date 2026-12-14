import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { chatRoutes } from './routes.tsx';
import {
  clubDetails,
  fakeApi,
  failure,
  filmClub,
  json,
  kadikoy,
  me,
  noContent,
  withDeniz,
} from './testing.ts';

function renderAt(path: string) {
  const router = createMemoryRouter(chatRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

/** The answers every signed-in Rooms page needs. */
const base = {
  'GET /api/auth/me': json(me),
  'GET /api/rooms/mine': json([filmClub, kadikoy, withDeniz]),
};

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test('asks a signed-out visitor to log in', () => {
  signOutLocally();
  fakeApi({});

  renderAt('/rooms');

  expect(screen.getByText('Log in to use rooms.')).toBeInTheDocument();
});

test('lists the rooms with their kind and unread counter, and conversations under Messages', async () => {
  fakeApi(base);
  const user = userEvent.setup();

  renderAt('/rooms');

  const list = await screen.findByRole('list', { name: 'Your rooms' });
  const rows = within(list).getAllByRole('link');
  expect(rows.map((row) => row.textContent)).toEqual([
    expect.stringContaining('Slow Cinema Club'),
    expect.stringContaining('Kadıköy Thursday Screenings'),
  ]);
  expect(within(rows[0]).getByText('Private room')).toBeInTheDocument();
  expect(within(rows[0]).getByLabelText('3 unread')).toBeInTheDocument();
  expect(within(rows[0]).getByTestId('W-CHAT-07.room-r-club.unread')).toHaveTextContent('3');
  expect(within(rows[1]).getByText('Public room')).toBeInTheDocument();
  expect(within(rows[1]).queryByLabelText(/unread/)).not.toBeInTheDocument();
  expect(within(rows[1]).queryByTestId(/\.unread$/)).not.toBeInTheDocument();
  expect(rows[0]).toHaveAttribute('href', '/rooms/r-club');

  await user.click(screen.getByRole('tab', { name: /Messages/ }));

  const conversations = screen.getByRole('list', { name: 'Your conversations' });
  const [deniz] = within(conversations).getAllByRole('link');
  expect(deniz).toHaveTextContent('deniz');
  expect(within(deniz).getByLabelText('Verified')).toBeInTheDocument();
  expect(within(deniz).getByLabelText('1 unread')).toBeInTheDocument();
});

test('the tabs carry the unread totals', async () => {
  fakeApi(base);

  renderAt('/rooms');

  expect(await screen.findByRole('tab', { name: 'Rooms, 3 unread' })).toHaveAttribute(
    'aria-selected',
    'true',
  );
  expect(screen.getByRole('tab', { name: 'Messages, 1 unread' })).toBeInTheDocument();
});

test('a user without rooms is shown where to find one', async () => {
  fakeApi({ ...base, 'GET /api/rooms/mine': json([]) });
  const user = userEvent.setup();

  renderAt('/rooms');

  expect(await screen.findByText("You're not in any room yet.")).toBeInTheDocument();
  expect(screen.getAllByRole('link', { name: 'Discover public rooms' })[0]).toHaveAttribute(
    'href',
    '/rooms/discover',
  );
  expect(screen.getAllByRole('link', { name: 'Join with code' })[0]).toHaveAttribute(
    'href',
    '/rooms/join',
  );

  await user.click(screen.getByRole('tab', { name: 'Messages' }));

  expect(screen.getByText('Nothing here yet')).toBeInTheDocument();
  expect(screen.getByRole('link', { name: 'Find your film twins' })).toHaveAttribute(
    'href',
    '/twins',
  );
});

test('opening a room shows its details and marks it read', async () => {
  const api = fakeApi({
    ...base,
    'GET /api/rooms/r-club': json(clubDetails),
    'GET /api/rooms/r-club/messages': json([]),
    'POST /api/rooms/r-club/read': noContent(),
  });

  renderAt('/rooms/r-club');

  const info = await screen.findByRole('complementary', { name: 'Room info' });
  expect(within(info).getByRole('heading', { name: 'Slow Cinema Club' })).toBeInTheDocument();
  expect(within(info).getByText('Long takes, Fridays at nine')).toBeInTheDocument();
  expect(within(info).getByText('Private room · 4 members')).toBeInTheDocument();
  expect(within(info).getByText('You own this room')).toBeInTheDocument();
  expect(screen.getByRole('link', { name: /Slow Cinema Club/ })).toHaveAttribute(
    'aria-current',
    'page',
  );
  await vi.waitFor(() => expect(api.keys()).toContain('POST /api/rooms/r-club/read'));
  // The list is read again, so the counter goes back to 0.
  await vi.waitFor(() =>
    expect(api.keys().filter((key) => key === 'GET /api/rooms/mine')).toHaveLength(2),
  );
});

test('a private conversation is named after the other user', async () => {
  fakeApi({
    ...base,
    'GET /api/rooms/r-deniz': json({
      id: 'r-deniz',
      kind: 'direct',
      name: null,
      role: 'member',
      members: 2,
    }),
    'GET /api/rooms/r-deniz/messages': json([]),
    'POST /api/rooms/r-deniz/read': noContent(),
  });

  renderAt('/rooms/r-deniz');

  const info = await screen.findByRole('complementary', { name: 'Room info' });
  expect(within(info).getByRole('heading', { name: /deniz/ })).toBeInTheDocument();
  expect(within(info).getByText('Private conversation')).toBeInTheDocument();
  expect(screen.getByRole('tab', { name: /Messages/ })).toHaveAttribute('aria-selected', 'true');
});

test('a room that does not exist or is hidden shows Nothing here', async () => {
  fakeApi({ ...base, 'GET /api/rooms/r-gone': failure(404, 'not_found') });

  renderAt('/rooms/r-gone');

  expect(await screen.findByRole('heading', { name: 'Nothing here' })).toBeInTheDocument();
  expect(
    screen.getByText("This page doesn't exist, or it's no longer available."),
  ).toBeInTheDocument();
});

test('a failed list offers to try again', async () => {
  const api = fakeApi({ ...base, 'GET /api/rooms/mine': failure(500, 'internal') });
  const user = userEvent.setup();

  renderAt('/rooms');

  expect(await screen.findByText(/Couldn't load this\./)).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Try again' }));

  await vi.waitFor(() =>
    expect(api.keys().filter((key) => key === 'GET /api/rooms/mine')).toHaveLength(2),
  );
});

test('opening a conversation from a link shows the Messages tab again', async () => {
  fakeApi({
    ...base,
    'GET /api/rooms/r-club': json(clubDetails),
    'POST /api/rooms/r-club/read': noContent(),
    'GET /api/rooms/r-club/messages': json([]),
    'GET /api/rooms/r-deniz': json({ ...clubDetails, id: 'r-deniz', kind: 'direct', name: null }),
    'POST /api/rooms/r-deniz/read': noContent(),
    'GET /api/rooms/r-deniz/messages': json([]),
  });
  const user = userEvent.setup();
  const router = renderAt('/rooms/r-club');
  await screen.findByRole('list', { name: 'Your rooms' });
  await user.click(screen.getByRole('tab', { name: /^Rooms/ }));

  await router.navigate('/rooms/r-deniz');

  expect(await screen.findByRole('list', { name: 'Your conversations' })).toBeInTheDocument();
  expect(screen.getByRole('tab', { name: /^Messages/ })).toHaveAttribute('aria-selected', 'true');
});

test('a room links to its Movie Nights and Film Events, where new ones are planned', async () => {
  fakeApi({
    ...base,
    'GET /api/rooms/r-club': json(clubDetails),
    'GET /api/rooms/r-club/messages': json([]),
    'POST /api/rooms/r-club/read': noContent(),
  });

  renderAt('/rooms/r-club');

  const link = await screen.findByRole('link', { name: 'Nights and events' });
  expect(link).toHaveAttribute('href', '/rooms/r-club/plans');
  // #209 review: a control of the room page carries the room page's id.
  expect(link).toHaveAttribute('data-testid', 'W-CHAT-07.plans');
});

test('a user removed while inside the room no longer gets the link to its plans', async () => {
  // #209 review: the app hides New… then too; the plans page would only say "not available".
  fakeApi({
    ...base,
    'GET /api/rooms/r-club': json(clubDetails),
    'GET /api/rooms/r-club/messages': json([]),
    'POST /api/rooms/r-club/read': noContent(),
    'POST /api/rooms/r-club/messages': failure(404, 'not_found'),
  });
  const user = userEvent.setup();

  renderAt('/rooms/r-club');
  await user.type(await screen.findByRole('textbox', { name: 'Message' }), 'hello{Enter}');

  expect(await screen.findByText(/You were removed from this room/)).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'Nights and events' })).not.toBeInTheDocument();
});
