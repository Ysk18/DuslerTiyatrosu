import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { chatRoutes } from './routes.tsx';
import { deniz, fakeApi, failure, held, json } from './testing.ts';

const kadikoy: Schemas['PublicRoomView'] = {
  id: 'r-kadikoy',
  name: 'Kadıköy Thursday Screenings',
  description: 'Doors at 19:30',
  members: 80,
  owner: deniz,
};
const festival: Schemas['PublicRoomView'] = {
  id: 'r-festival',
  name: 'Festival Diaries',
  members: 100,
  owner: null,
};

function renderAt(path: string) {
  const router = createMemoryRouter(chatRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test('lists public rooms with members and the owner with the tick', async () => {
  fakeApi({ 'GET /api/rooms/public?page=0': json([kadikoy, festival]) });

  renderAt('/rooms/discover');

  const list = await screen.findByRole('list', { name: 'Public rooms' });
  const [first, second] = within(list).getAllByRole('listitem');
  expect(first).toHaveTextContent('Kadıköy Thursday Screenings');
  expect(first).toHaveTextContent('Doors at 19:30');
  expect(first).toHaveTextContent('80 members');
  expect(within(first).getByLabelText('Verified')).toBeInTheDocument();
  expect(second).toHaveTextContent('100 members');
});

test('searches by name and says when nothing matches', async () => {
  const api = fakeApi({
    'GET /api/rooms/public?page=0': json([kadikoy]),
    'GET /api/rooms/public?search=horror&page=0': json([]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  await user.type(screen.getByRole('searchbox', { name: 'Search public rooms' }), 'horror{Enter}');

  expect(await screen.findByText('No public rooms match "horror".')).toBeInTheDocument();
  expect(api.keys()).toContain('GET /api/rooms/public?search=horror&page=0');
  expect(screen.getByRole('searchbox', { name: 'Search public rooms' })).toHaveAttribute(
    'maxLength',
    '100',
  );
});

test('loads the next page while pages are full', async () => {
  const page = Array.from({ length: 20 }, (_, i) => ({
    ...kadikoy,
    id: `r${i}`,
    name: `Room ${i}`,
  }));
  fakeApi({
    'GET /api/rooms/public?page=0': json(page),
    'GET /api/rooms/public?page=1': json([festival]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  await user.click(screen.getByRole('button', { name: 'Load more' }));

  const list = await screen.findByRole('list', { name: 'Public rooms' });
  await vi.waitFor(() => expect(within(list).getAllByRole('listitem')).toHaveLength(21));
  expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
});

test('Load more asks once while a page is loading', async () => {
  const page = Array.from({ length: 20 }, (_, i) => ({
    ...kadikoy,
    id: `r${i}`,
    name: `Room ${i}`,
  }));
  const next = held(json([festival]));
  const api = fakeApi({
    'GET /api/rooms/public?page=0': json(page),
    'GET /api/rooms/public?page=1': next.handler,
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  const more = screen.getByRole('button', { name: 'Load more' });
  await user.click(more);
  expect(more).toBeDisabled();
  await user.click(more);
  next.release();

  const list = await screen.findByRole('list', { name: 'Public rooms' });
  await vi.waitFor(() => expect(within(list).getAllByRole('listitem')).toHaveLength(21));
  expect(api.keys().filter((key) => key.endsWith('page=1'))).toHaveLength(1);
});

test('a page of the old search does not replace a new search', async () => {
  const page = Array.from({ length: 20 }, (_, i) => ({
    ...kadikoy,
    id: `r${i}`,
    name: `Room ${i}`,
  }));
  const next = held(json([festival]));
  fakeApi({
    'GET /api/rooms/public?page=0': json(page),
    'GET /api/rooms/public?page=1': next.handler,
    'GET /api/rooms/public?search=kad&page=0': json([kadikoy]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  await user.click(screen.getByRole('button', { name: 'Load more' }));
  await user.type(screen.getByRole('searchbox', { name: 'Search public rooms' }), 'kad{Enter}');
  await vi.waitFor(() =>
    expect(
      within(screen.getByRole('list', { name: 'Public rooms' })).getAllByRole('listitem'),
    ).toHaveLength(1),
  );
  next.release();

  await new Promise((resolve) => setTimeout(resolve, 0));
  const items = within(screen.getByRole('list', { name: 'Public rooms' })).getAllByRole('listitem');
  expect(items).toHaveLength(1);
  expect(items[0]).toHaveTextContent('Kadıköy Thursday Screenings');
});

test('the preview joins the room and opens it', async () => {
  const api = fakeApi({
    'GET /api/rooms/public?page=0': json([kadikoy]),
    'POST /api/rooms/r-kadikoy/join': json({ room: 'r-kadikoy', kind: 'public', role: 'member' }),
  });
  const user = userEvent.setup();
  const router = renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  await user.click(screen.getByRole('button', { name: 'View Kadıköy Thursday Screenings' }));
  const dialog = screen.getByRole('dialog', { name: 'Kadıköy Thursday Screenings' });
  expect(dialog).toHaveTextContent('80 / 100 members');
  await user.click(within(dialog).getByRole('button', { name: 'Join' }));

  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/rooms/r-kadikoy'));
  expect(api.keys()).toContain('POST /api/rooms/r-kadikoy/join');
});

test('a full room says so in the preview', async () => {
  fakeApi({
    'GET /api/rooms/public?page=0': json([festival]),
    'POST /api/rooms/r-festival/join': failure(409, 'conflict', 'room is full'),
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  await user.click(screen.getByRole('button', { name: 'View Festival Diaries' }));
  await user.click(screen.getByRole('button', { name: 'Join' }));

  expect(await screen.findByText('This room is full (100 / 100).')).toBeInTheDocument();
});

test('the 100-room limit shows the server message', async () => {
  fakeApi({
    'GET /api/rooms/public?page=0': json([kadikoy]),
    'POST /api/rooms/r-kadikoy/join': failure(
      409,
      'conflict',
      'You are in 100 rooms. Leave one first.',
    ),
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });

  await user.click(screen.getByRole('button', { name: 'View Kadıköy Thursday Screenings' }));
  await user.click(screen.getByRole('button', { name: 'Join' }));

  expect(await screen.findByText('You are in 100 rooms. Leave one first.')).toBeInTheDocument();
});

test('searching the same text again loads the list again', async () => {
  const api = fakeApi({
    'GET /api/rooms/public?page=0': json([kadikoy, festival]),
    'GET /api/rooms/public?search=kad&page=0': json([kadikoy]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/discover');
  await screen.findByRole('list', { name: 'Public rooms' });
  const box = screen.getByRole('searchbox', { name: 'Search public rooms' });

  await user.type(box, 'kad{Enter}');
  await vi.waitFor(() =>
    expect(
      within(screen.getByRole('list', { name: 'Public rooms' })).getAllByRole('listitem'),
    ).toHaveLength(1),
  );
  await user.type(box, '{Enter}');

  const list = await screen.findByRole('list', { name: 'Public rooms' });
  expect(within(list).getAllByRole('listitem')).toHaveLength(1);
  expect(api.keys().filter((key) => key.includes('search=kad'))).toHaveLength(2);
});
