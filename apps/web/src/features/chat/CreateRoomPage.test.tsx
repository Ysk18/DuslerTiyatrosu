import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { chatRoutes } from './routes.tsx';
import { clubDetails, fakeApi, failure, json } from './testing.ts';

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

test('creates a private room and opens it', async () => {
  const api = fakeApi({ 'POST /api/rooms': json(clubDetails, 201) });
  const user = userEvent.setup();
  const router = renderAt('/rooms/new');

  await user.type(screen.getByRole('textbox', { name: 'Name' }), 'Slow Cinema Club');
  await user.type(
    screen.getByRole('textbox', { name: 'Description (optional)' }),
    'Long takes, Fridays at nine',
  );
  expect(screen.getByRole('radio', { name: /Private/ })).toBeChecked();
  await user.click(screen.getByRole('button', { name: 'Create room' }));

  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/rooms/r-club'));
  expect(api.bodyOf('POST /api/rooms')).toEqual({
    kind: 'private',
    name: 'Slow Cinema Club',
    description: 'Long takes, Fridays at nine',
  });
});

test('a public room without the blue tick is refused with the reason', async () => {
  const api = fakeApi({ 'POST /api/rooms': failure(403, 'forbidden') });
  const user = userEvent.setup();
  renderAt('/rooms/new');

  await user.type(screen.getByRole('textbox', { name: 'Name' }), 'Kadıköy Thursdays');
  await user.click(screen.getByRole('radio', { name: /Public/ }));
  await user.click(screen.getByRole('button', { name: 'Create room' }));

  expect(
    await screen.findByText('Only verified accounts can create public rooms.'),
  ).toBeInTheDocument();
  expect(api.bodyOf('POST /api/rooms')).toEqual({
    kind: 'public',
    name: 'Kadıköy Thursdays',
    description: null,
  });
});

test('the name needs 3 to 50 characters before anything is sent', async () => {
  const api = fakeApi({});
  const user = userEvent.setup();
  renderAt('/rooms/new');

  await user.type(screen.getByRole('textbox', { name: 'Name' }), 'ab');
  await user.click(screen.getByRole('button', { name: 'Create room' }));

  expect(screen.getByText('A room name has 3 to 50 characters.')).toBeInTheDocument();
  expect(api.keys()).toEqual([]);
  expect(screen.getByRole('textbox', { name: 'Name' })).toHaveAttribute('maxLength', '50');
  expect(screen.getByRole('textbox', { name: 'Description (optional)' })).toHaveAttribute(
    'maxLength',
    '300',
  );
});

test('a refused name keeps the form and says why', async () => {
  fakeApi({
    'POST /api/rooms': failure(422, 'validation', 'This text contains a blocked word.'),
  });
  const user = userEvent.setup();
  renderAt('/rooms/new');

  await user.type(screen.getByRole('textbox', { name: 'Name' }), 'Some bad name');
  await user.click(screen.getByRole('button', { name: 'Create room' }));

  expect(
    await screen.findByText("This name can't be used: This text contains a blocked word."),
  ).toBeInTheDocument();
  expect(screen.getByRole('textbox', { name: 'Name' })).toHaveValue('Some bad name');
});

test('the daily limit says how long to wait', async () => {
  fakeApi({
    'POST /api/rooms': failure(429, 'rate_limited', 'Too many rooms.', { 'Retry-After': '125' }),
  });
  const user = userEvent.setup();
  renderAt('/rooms/new');

  await user.type(screen.getByRole('textbox', { name: 'Name' }), 'Another room');
  await user.click(screen.getByRole('button', { name: 'Create room' }));

  expect(await screen.findByText('Too many tries. Try again in 2:05.')).toBeInTheDocument();
});
