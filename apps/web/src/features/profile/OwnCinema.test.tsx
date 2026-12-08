import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { card, me, reply, requestedPaths, sentBody, stubApi } from './testing.ts';

const DUNE = card(438631, 'Dune', 2021);
const lobby = { username: 'deniz', favorites: [] };
const emptyShelf = { films: [], page: 1, has_more: false };
const entry = {
  id: 'e1',
  film: DUNE,
  watched_on: '2026-11-02',
  rating: 4,
  rewatch: false,
  review: null,
};
const diary = { entries: [entry], page: 1, has_more: false };

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

function open(path: string) {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

test('only the owner gets the actions of their cinema', async () => {
  stubApi({
    '/api/auth/me': me('ece'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': diary,
  });
  open('/u/deniz?tab=diary');

  expect(await screen.findByText('Dune')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Log a film' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Delete/ })).not.toBeInTheDocument();
});

test('UC-08.1 A2: a film logged before is pre-selected as a rewatch, and the owner can undo it', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    '/api/films?q=Dune': {
      films: [{ ...DUNE, original_title: 'Dune', genres: ['Science Fiction'] }],
      page: 1,
      has_more: false,
    },
    '/api/profiles/me/films/438631': { rating: 4, on_watchlist: false, logged: true },
    'POST /api/diary': reply(201, { id: 'new' }),
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByRole('button', { name: 'Log a film' }));
  const dialog = screen.getByRole('dialog', { name: 'Log a film' });
  expect(within(dialog).getByLabelText('Rewatch')).not.toBeChecked();
  await user.type(within(dialog).getByLabelText('Film'), 'Dune');
  await user.click(await within(dialog).findByRole('button', { name: 'Dune · 2021' }));

  await waitFor(() => expect(within(dialog).getByLabelText('Rewatch')).toBeChecked());
  await user.click(within(dialog).getByLabelText('Rewatch'));
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Logged.');
  expect(sentBody(fetchMock, 'POST /api/diary')).toMatchObject({ film_id: 438631, rewatch: false });
});

test('W-DIARY-01: the owner finds a film and logs it with a rating', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    '/api/films?q=Dune': {
      films: [{ ...DUNE, original_title: 'Dune', genres: ['Science Fiction'] }],
      page: 1,
      has_more: false,
    },
    'POST /api/diary': reply(201, { id: 'new' }),
  });
  const user = userEvent.setup();
  open('/u/deniz');

  expect(await screen.findByText('My cinema')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Log a film' })).toHaveAttribute(
    'data-testid',
    'W-PROFILE-05.log-film',
  );
  await user.click(screen.getByRole('button', { name: 'Log a film' }));
  const dialog = screen.getByRole('dialog', { name: 'Log a film' });
  expect(dialog).toHaveAttribute('data-testid', 'W-DIARY-01');
  await user.type(within(dialog).getByTestId('W-DIARY-01.search'), 'Dune');
  expect(await within(dialog).findByRole('button', { name: 'Dune · 2021' })).toHaveAttribute(
    'data-testid',
    'W-DIARY-01.result-438631',
  );
  await user.click(within(dialog).getByRole('button', { name: 'Dune · 2021' }));
  await user.clear(within(dialog).getByLabelText('Date watched'));
  await user.type(within(dialog).getByLabelText('Date watched'), '2026-11-20');
  await user.selectOptions(within(dialog).getByLabelText('Rating'), '4.5');
  expect(within(dialog).getByTestId('W-DIARY-01.rating.stars-4-5')).toHaveProperty(
    'selected',
    true,
  );
  await user.click(within(dialog).getByTestId('W-DIARY-01.rewatch'));
  await user.click(within(dialog).getByTestId('W-DIARY-01.save'));

  expect(await screen.findByRole('status')).toHaveTextContent('Logged.');
  expect(sentBody(fetchMock, 'POST /api/diary')).toEqual({
    film_id: 438631,
    watched_on: '2026-11-20',
    rating: 4.5,
    rewatch: true,
  });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  // The shelf is read again, so the new film shows up.
  expect(
    requestedPaths(fetchMock).filter(
      (p) => p === '/api/profiles/deniz/shelves?page=1&sort=watched',
    ),
  ).toHaveLength(2);
});

test('a refused log keeps the dialog open with the reason', async () => {
  stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    '/api/films?q=Dune': {
      films: [{ ...DUNE, original_title: 'Dune', genres: [] }],
      page: 1,
      has_more: false,
    },
    'POST /api/diary': reply(422, {
      error: { code: 'validation', message: 'The watch date cannot be in the future.' },
    }),
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByRole('button', { name: 'Log a film' }));
  const dialog = screen.getByRole('dialog', { name: 'Log a film' });
  await user.type(within(dialog).getByLabelText('Film'), 'Dune');
  await user.click(await within(dialog).findByRole('button', { name: 'Dune · 2021' }));
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    'The watch date cannot be in the future.',
  );
});

test('W-DIARY-03: the owner deletes an entry after confirming', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': diary,
    'DELETE /api/diary/e1': reply(204),
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Delete entry: Dune' }));
  const confirm = screen.getByRole('dialog', { name: 'Delete this entry?' });
  expect(confirm).toHaveTextContent(
    'Dune, watched 2 Nov 2026, and its review will be removed from your diary. Your rating for the film stays.',
  );
  await user.click(within(confirm).getByRole('button', { name: 'Delete' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Entry deleted');
  expect(requestedPaths(fetchMock)).toContain('DELETE /api/diary/e1');
});

test('the owner edits an entry', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': diary,
    'PUT /api/diary/e1': reply(204),
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Edit entry: Dune' }));
  const dialog = screen.getByRole('dialog', { name: 'Edit entry' });
  expect(dialog).toHaveAttribute('data-testid', 'W-DIARY-03.edit-dialog');
  expect(within(dialog).getByTestId('W-DIARY-03.edit-dialog.date')).toHaveValue('2026-11-02');
  await user.selectOptions(within(dialog).getByLabelText('Rating'), '');
  expect(within(dialog).getByTestId('W-DIARY-03.edit-dialog.rating.clear')).toHaveProperty(
    'selected',
    true,
  );
  await user.click(within(dialog).getByTestId('W-DIARY-03.edit-dialog.save'));

  expect(await screen.findByRole('status')).toHaveTextContent('Saved');
  expect(sentBody(fetchMock, 'PUT /api/diary/e1')).toEqual({
    watched_on: '2026-11-02',
    rating: null,
    rewatch: false,
  });
});

test('W-DIARY-02: a review is saved with its spoiler mark; a refusal keeps the text', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': diary,
    'PUT /api/diary/e1/review': reply(422, {
      error: { code: 'validation', message: 'It contains a link to a blocked site.' },
    }),
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Write review: Dune' }));
  const dialog = screen.getByRole('dialog', { name: 'Review of Dune' });
  expect(dialog).toHaveAttribute('data-testid', 'W-DIARY-02');
  await user.type(within(dialog).getByTestId('W-DIARY-02.text'), 'Watch at http://x.example');
  expect(within(dialog).getByText('25 / 5000')).toBeInTheDocument();
  await user.click(within(dialog).getByTestId('W-DIARY-02.spoiler'));
  await user.click(within(dialog).getByTestId('W-DIARY-02.save'));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    "This review can't be saved yet: It contains a link to a blocked site. Your text is still here.",
  );
  expect(within(dialog).getByLabelText('Review')).toHaveValue('Watch at http://x.example');
  expect(sentBody(fetchMock, 'PUT /api/diary/e1/review')).toEqual({
    text: 'Watch at http://x.example',
    spoiler: true,
  });
});

test('the owner removes a film from the watchlist', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/watchlist?page=1': { films: [DUNE], page: 1, has_more: false },
    'DELETE /api/watchlist/438631': reply(204),
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=watchlist');

  await user.click(await screen.findByRole('button', { name: 'Remove from watchlist: Dune' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Removed from your watchlist');
  expect(requestedPaths(fetchMock)).toContain('DELETE /api/watchlist/438631');
});

test('the owner actions go away on logout and do not come back for the next account', async () => {
  const shelf = {
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  };
  stubApi({ ...shelf, '/api/auth/me': me('deniz') });
  open('/u/deniz');
  expect(await screen.findByRole('button', { name: 'Log a film' })).toBeInTheDocument();

  act(() => signOutLocally());
  expect(screen.queryByRole('button', { name: 'Log a film' })).not.toBeInTheDocument();
  expect(screen.queryByText('My cinema')).not.toBeInTheDocument();

  // Someone else logs in on the same page; their account cannot be read.
  const fetchMock = stubApi(shelf);
  act(() => signIn('other-token'));
  expect(screen.queryByRole('button', { name: 'Log a film' })).not.toBeInTheDocument();
  await waitFor(() => expect(requestedPaths(fetchMock)).toContain('/api/auth/me'));
  expect(screen.queryByRole('button', { name: 'Log a film' })).not.toBeInTheDocument();
});

test('the account from the login answer decides ownership without asking again', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  });
  signIn('token', me('deniz'));
  open('/u/deniz');
  expect(await screen.findByRole('button', { name: 'Log a film' })).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain('/api/auth/me');

  act(() => signIn('ece-token', me('ece')));
  expect(screen.queryByRole('button', { name: 'Log a film' })).not.toBeInTheDocument();
  expect(screen.queryByText('My cinema')).not.toBeInTheDocument();
});
