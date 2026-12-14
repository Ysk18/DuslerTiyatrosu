import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { chatRoutes } from './routes.tsx';
import { fakeApi, failure, json } from './testing.ts';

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

test('a pasted code joins the room and opens it', async () => {
  const api = fakeApi({
    'POST /api/invites/join': json({ room: 'r-club', kind: 'private', role: 'member' }),
  });
  const user = userEvent.setup();
  const router = renderAt('/rooms/join');

  await user.click(screen.getByRole('textbox', { name: 'Invite code' }));
  await user.paste(' abcd2345 ');
  await user.click(screen.getByRole('button', { name: 'Join' }));

  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/rooms/r-club'));
  expect(api.bodyOf('POST /api/invites/join')).toEqual({ code: 'ABCD2345' });
});

test('a wrong code says it is invalid and keeps it for editing', async () => {
  fakeApi({ 'POST /api/invites/join': failure(422, 'validation', 'Invalid invite code.') });
  const user = userEvent.setup();
  renderAt('/rooms/join');

  await user.type(screen.getByRole('textbox', { name: 'Invite code' }), 'ZZZZ9999');
  await user.click(screen.getByRole('button', { name: 'Join' }));

  expect(
    await screen.findByText('Invalid invite code. Check it with the person who sent it.'),
  ).toBeInTheDocument();
  expect(screen.getByRole('textbox', { name: 'Invite code' })).toHaveValue('ZZZZ9999');
});

test('the code needs 8 characters before anything is sent', async () => {
  const api = fakeApi({});
  const user = userEvent.setup();
  renderAt('/rooms/join');

  await user.type(screen.getByRole('textbox', { name: 'Invite code' }), 'ABC');

  expect(screen.getByRole('button', { name: 'Join' })).toBeDisabled();
  expect(api.keys()).toEqual([]);
});

test('too many wrong codes say how long to wait', async () => {
  fakeApi({
    'POST /api/invites/join': failure(429, 'rate_limited', 'Too many tries.', {
      'Retry-After': '600',
    }),
  });
  const user = userEvent.setup();
  renderAt('/rooms/join');

  await user.type(screen.getByRole('textbox', { name: 'Invite code' }), 'ABCD2345');
  await user.click(screen.getByRole('button', { name: 'Join' }));

  expect(await screen.findByText('Too many tries. Try again in 10:00.')).toBeInTheDocument();
});

test('a full room says so', async () => {
  fakeApi({ 'POST /api/invites/join': failure(409, 'conflict', 'room is full') });
  const user = userEvent.setup();
  renderAt('/rooms/join');

  await user.type(screen.getByRole('textbox', { name: 'Invite code' }), 'ABCD2345');
  await user.click(screen.getByRole('button', { name: 'Join' }));

  expect(await screen.findByText('This room is full (100 / 100).')).toBeInTheDocument();
});
