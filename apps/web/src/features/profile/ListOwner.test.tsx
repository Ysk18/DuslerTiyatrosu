import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { card, me, reply, requestedPaths, sentBody, stubApi } from './testing.ts';

const DUNE = card(438631, 'Dune', 2021);
const ARRIVAL = card(329865, 'Arrival', 2016);
const STALKER = card(1398, 'Stalker', 1979);
const search = (films: ReturnType<typeof card>[]) => ({
  films: films.map((film) => ({ ...film, original_title: film.title, genres: [] })),
  page: 1,
  has_more: false,
});
const list = {
  id: 'l1',
  username: 'deniz',
  title: 'Rainy Sunday films',
  description: 'Calm ones.',
  films: [DUNE, ARRIVAL],
  page: 1,
  has_more: false,
};

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

test('W-LISTS-02: the owner creates a list and lands on it', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': { username: 'deniz', favorites: [] },
    '/api/profiles/deniz/lists?page=1': { lists: [], page: 1, has_more: false },
    'POST /api/lists': reply(201, { id: 'l1' }),
    '/api/lists/l1?page=1': { ...list, films: [] },
  });
  const user = userEvent.setup();
  const router = open('/u/deniz?tab=lists');

  await user.click(await screen.findByTestId('W-LISTS-02.new-list'));
  const dialog = screen.getByRole('dialog', { name: 'New list' });
  expect(dialog).toHaveAttribute('data-testid', 'W-LISTS-04');
  await user.type(within(dialog).getByTestId('W-LISTS-04.title'), 'Rainy Sunday films');
  await user.type(within(dialog).getByTestId('W-LISTS-04.description'), 'Calm ones.');
  await user.click(within(dialog).getByTestId('W-LISTS-04.save'));

  expect(await screen.findByRole('heading', { name: 'Rainy Sunday films' })).toBeInTheDocument();
  expect(router.state.location.pathname).toBe('/lists/l1');
  expect(sentBody(fetchMock, 'POST /api/lists')).toEqual({
    title: 'Rainy Sunday films',
    description: 'Calm ones.',
  });
});

test('W-LISTS-04: the owner adds a film, and a film already there is refused', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/lists/l1?page=1': list,
    '/api/films?q=Stalker': search([STALKER]),
    'POST /api/lists/l1/films': reply(204),
  });
  const user = userEvent.setup();
  open('/lists/l1');

  await user.click(await screen.findByTestId('W-LISTS-03.add-films'));
  let dialog = screen.getByRole('dialog', { name: 'Add films' });
  expect(dialog).toHaveAttribute('data-testid', 'W-LISTS-03.add-dialog');
  await user.type(within(dialog).getByTestId('W-LISTS-03.add-dialog.search'), 'Stalker');
  await user.click(await within(dialog).findByTestId('W-LISTS-03.add-dialog.result-1398'));

  expect(await screen.findByRole('status')).toHaveTextContent('Added to Rainy Sunday films');
  expect(sentBody(fetchMock, 'POST /api/lists/l1/films')).toEqual({ film_id: 1398 });

  // The server refuses a film that is already on the list.
  const refusing = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/lists/l1?page=1': list,
    '/api/films?q=Dune': search([DUNE]),
    'POST /api/lists/l1/films': reply(409, {
      error: { code: 'conflict', message: 'This film is already on the list.' },
    }),
  });
  await user.click(screen.getByRole('button', { name: 'Add films' }));
  dialog = screen.getByRole('dialog', { name: 'Add films' });
  await user.type(within(dialog).getByLabelText('Film'), 'Dune');
  await user.click(await within(dialog).findByRole('button', { name: 'Dune · 2021' }));
  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    'This film is already on the list.',
  );
  expect(sentBody(refusing, 'POST /api/lists/l1/films')).toEqual({ film_id: 438631 });
});

test('the owner moves a film up and the new order is saved', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/lists/l1?page=1': list,
    'PUT /api/lists/l1/order': reply(204),
  });
  const user = userEvent.setup();
  open('/lists/l1');

  await user.click(await screen.findByRole('button', { name: 'Move up: Arrival' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Order saved');
  expect(sentBody(fetchMock, 'PUT /api/lists/l1/order')).toEqual({ films: [329865, 438631] });
});

test('the owner removes a film from the list', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/lists/l1?page=1': list,
    'DELETE /api/lists/l1/films/438631': reply(204),
  });
  const user = userEvent.setup();
  open('/lists/l1');

  await user.click(await screen.findByRole('button', { name: 'Remove from list: Dune' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Removed from Rainy Sunday films');
  expect(requestedPaths(fetchMock)).toContain('DELETE /api/lists/l1/films/438631');
});

test('the owner renames the list, and deletes it after confirming', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/lists/l1?page=1': list,
    'PUT /api/lists/l1': reply(204),
    'DELETE /api/lists/l1': reply(204),
    '/api/profiles/deniz': { username: 'deniz', favorites: [] },
    '/api/profiles/deniz/lists?page=1': { lists: [], page: 1, has_more: false },
  });
  const user = userEvent.setup();
  const router = open('/lists/l1');

  expect(await screen.findByTestId('W-LISTS-03')).toBeInTheDocument();
  // The owner's buttons wait for /api/auth/me, which can answer after the list.
  await user.click(await screen.findByTestId('W-LISTS-03.edit'));
  const edit = screen.getByRole('dialog', { name: 'Edit list' });
  await user.clear(within(edit).getByLabelText('Title'));
  await user.type(within(edit).getByLabelText('Title'), 'Sunday films');
  await user.click(within(edit).getByRole('button', { name: 'Save list' }));
  expect(sentBody(fetchMock, 'PUT /api/lists/l1')).toEqual({
    title: 'Sunday films',
    description: 'Calm ones.',
  });

  await user.click(await screen.findByTestId('W-LISTS-03.delete'));
  const confirm = screen.getByRole('dialog', { name: 'Delete this list?' });
  expect(confirm).toHaveAttribute('data-testid', 'W-LISTS-03.delete-dialog');
  expect(confirm).toHaveTextContent(
    '“Rainy Sunday films” and its order will be gone. The films stay in your diary and watchlist.',
  );
  await user.click(within(confirm).getByTestId('W-LISTS-03.delete-dialog.confirm'));

  expect(await screen.findByText('No lists yet')).toBeInTheDocument();
  expect(router.state.location.pathname).toBe('/u/deniz');
});

test('a visitor sees the list without the owner actions', async () => {
  stubApi({ '/api/auth/me': me('ece'), '/api/lists/l1?page=1': list });
  open('/lists/l1');

  expect(await screen.findByRole('heading', { name: 'Rainy Sunday films' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Add films' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Move up/ })).not.toBeInTheDocument();
});

test('W-PROFILE-03: the owner picks, orders and saves the four favorites', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': { username: 'deniz', favorites: [DUNE] },
    '/api/profiles/deniz/shelves?page=1&sort=watched': { films: [], page: 1, has_more: false },
    '/api/films?q=Arrival': search([ARRIVAL]),
    'PUT /api/profiles/me/favorites': reply(204),
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByTestId('W-PROFILE-05.edit-favorites'));
  const dialog = screen.getByRole('dialog', { name: 'Favorite films' });
  expect(dialog).toHaveAttribute('data-testid', 'W-PROFILE-03');
  await user.type(within(dialog).getByTestId('W-PROFILE-03.search'), 'Arrival');
  await user.click(await within(dialog).findByTestId('W-PROFILE-03.result-329865'));
  await user.click(within(dialog).getByRole('button', { name: 'Move up: Arrival' }));
  await user.click(within(dialog).getByTestId('W-PROFILE-03.save'));

  expect(await screen.findByRole('status')).toHaveTextContent('Your lobby is saved');
  expect(sentBody(fetchMock, 'PUT /api/profiles/me/favorites')).toEqual({
    films: [329865, 438631],
  });
});
