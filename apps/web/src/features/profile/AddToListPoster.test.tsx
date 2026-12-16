import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { card, me, reply, sentBody, stubApi } from './testing.ts';

// W-LISTS-01.add-to-list-from-a-poster (frame F10, FR-07.7): a signed-in user puts a film on
// their lists from any poster of the profile area: favorites, Watched, Watchlist and a list.

const DUNE = card(438631, 'Dune', 2021);
const ARRIVAL = card(329865, 'Arrival', 2016);
const MY_LISTS = '/api/profiles/ece/lists?page=1';

const lobby = { id: 'u-deniz', username: 'deniz', favorites: [DUNE], verified: false };

function answers(more: Record<string, unknown> = {}) {
  return {
    '/api/auth/me': me('ece'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': {
      films: [{ film: ARRIVAL, last_watched: '2026-11-01', rating: 4.5 }],
      page: 1,
      has_more: false,
    },
    '/api/profiles/deniz/watchlist?page=1': { films: [DUNE], page: 1, has_more: false },
    '/api/lists/l9?page=1': {
      id: 'l9',
      username: 'deniz',
      title: 'Desert films',
      description: null,
      films: [DUNE],
      page: 1,
      has_more: false,
    },
    [MY_LISTS]: {
      lists: [{ id: 'l1', title: 'Rainy Sunday', description: null, film_count: 3, preview: [] }],
      page: 1,
      has_more: false,
    } satisfies Schemas['ListsPageDto'],
    ...more,
  };
}

function open(path: string) {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

beforeEach(() => signOutLocally());
afterEach(() => signOutLocally());

test('a poster on the Watched shelf opens Add to list for that film, and a tick saves', async () => {
  signIn('token', me('ece'));
  const fetchMock = stubApi(answers({ 'POST /api/lists/l1/films': reply(204) }));
  const user = userEvent.setup();
  open('/u/deniz');

  const shelf = await screen.findByRole('tabpanel');
  const add = await within(shelf).findByRole('button', { name: 'Add Arrival to a list' });
  expect(add).toHaveAttribute('data-testid', 'W-LISTS-01.from-poster');
  expect(add).toHaveAttribute('title', 'Add to list');
  await user.click(add);

  const dialog = screen.getByRole('dialog', { name: 'Add to list' });
  expect(within(dialog).getByTestId('W-LISTS-01.film')).toHaveTextContent('Arrival 2016');
  await user.click(await within(dialog).findByRole('checkbox', { name: 'Rainy Sunday' }));

  expect(await screen.findByText('Added to Rainy Sunday')).toBeInTheDocument();
  expect(sentBody(fetchMock, 'POST /api/lists/l1/films')).toEqual({ film_id: ARRIVAL.id });
  await user.click(within(dialog).getByRole('button', { name: 'Done' }));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  // The focus goes back to the poster's button.
  expect(add).toHaveFocus();
});

test('the favorites and the Watchlist offer it too', async () => {
  signIn('token', me('ece'));
  stubApi(answers());
  const user = userEvent.setup();
  open('/u/deniz');

  const favorites = await screen.findByRole('region', { name: 'Now showing · Favorites' });
  expect(within(favorites).getByRole('button', { name: 'Add Dune to a list' })).toBeInTheDocument();

  await user.click(screen.getByRole('tab', { name: 'Watchlist' }));
  const shelf = await screen.findByRole('tabpanel');
  expect(
    await within(shelf).findByRole('button', { name: 'Add Dune to a list' }),
  ).toBeInTheDocument();
});

test('a list page offers it on each poster', async () => {
  signIn('token', me('ece'));
  stubApi(answers());
  open('/lists/l9');

  expect(await screen.findByRole('button', { name: 'Add Dune to a list' })).toBeInTheDocument();
});

test('the action stays out of the poster link, so the poster still opens the film', async () => {
  signIn('token', me('ece'));
  stubApi(answers());
  open('/u/deniz');

  const shelf = await screen.findByRole('tabpanel');
  const add = await within(shelf).findByRole('button', { name: 'Add Arrival to a list' });
  expect(add.closest('a')).toBeNull();
  expect(within(shelf).getByRole('link', { name: /Arrival/ })).toHaveAttribute(
    'href',
    `/film/${ARRIVAL.id}`,
  );
});

test('a guest gets no Add to list on posters', async () => {
  stubApi(answers({ '/api/auth/me': reply(401) }));
  open('/u/deniz');

  const shelf = await screen.findByRole('tabpanel');
  await within(shelf).findByRole('img', { name: 'Arrival' });
  expect(screen.queryByRole('button', { name: /to a list$/ })).not.toBeInTheDocument();
});
