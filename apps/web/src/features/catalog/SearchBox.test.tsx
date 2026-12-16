import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { recentSearches, rememberSearch } from './recentSearches.ts';
import { card, person, stubApi } from './testing.ts';

beforeEach(() => localStorage.clear());
afterEach(() => act(() => signOutLocally()));

const page = (films: unknown[]) => ({ films, page: 1, has_more: false });

function open(path = '/') {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

const ANSWERS = {
  '/api/health': { status: 'ok', database: 'ok' },
  '/api/people?q=par': [
    person(1, 'Park Chan-wook', 'Directing'),
    person(2, 'Park Hae-il', 'Acting'),
    person(3, 'Park So-dam', 'Acting'),
    person(4, 'Sergei Parajanov', 'Directing'),
  ],
  '/api/films?q=par': page([
    card(10, 'Parasite', 2019),
    card(11, 'Parallel Mothers', 2021),
    card(12, 'Paris, Texas', 1984),
    card(13, 'Paradise Now', 2005),
    card(14, 'Paranoid Park', 2007),
    card(15, 'Parthenope', 2024),
  ]),
};

test('W-SEARCH-01: typing shows the top 3 people and top 5 films (FR-05.5)', async () => {
  stubApi(ANSWERS);
  const user = userEvent.setup();
  open();

  await user.type(screen.getByRole('combobox', { name: 'Search films and people' }), 'par');

  const list = await screen.findByRole('listbox', { name: 'Search suggestions' });
  const options = await within(list).findAllByRole('option');
  expect(options.map((o) => o.textContent)).toEqual([
    'Park Chan-wookDirector',
    'Park Hae-ilActor',
    'Park So-damActor',
    'Parasite2019',
    'Parallel Mothers2021',
    'Paris, Texas1984',
    'Paradise Now2005',
    'Paranoid Park2007',
  ]);
  expect(within(list).getByRole('link', { name: 'See all results for “par”' })).toHaveAttribute(
    'href',
    '/search?q=par',
  );
});

test('the arrow keys move through the suggestions and Enter opens one', async () => {
  stubApi(ANSWERS);
  const user = userEvent.setup();
  const router = open();
  const box = screen.getByRole('combobox', { name: 'Search films and people' });

  await user.type(box, 'par');
  // The suggestions arrive after typing pauses.
  await screen.findByRole('option', { name: /Parasite/ });
  await user.keyboard('{ArrowDown}{ArrowDown}{ArrowDown}{ArrowDown}');

  expect(screen.getByRole('option', { name: /Parasite/ })).toHaveAttribute('aria-selected', 'true');
  await user.keyboard('{Enter}');
  expect(router.state.location.pathname).toBe('/film/10');
});

test('Enter without a highlighted suggestion opens all results', async () => {
  stubApi(ANSWERS);
  const user = userEvent.setup();
  const router = open();

  await user.type(screen.getByRole('combobox', { name: 'Search films and people' }), 'par{Enter}');

  expect(router.state.location.pathname).toBe('/search');
  expect(router.state.location.search).toBe('?q=par');
});

test('Escape closes the suggestions', async () => {
  stubApi(ANSWERS);
  const user = userEvent.setup();
  open();

  await user.type(screen.getByRole('combobox', { name: 'Search films and people' }), 'par');
  await screen.findByRole('listbox', { name: 'Search suggestions' });
  await user.keyboard('{Escape}');

  expect(screen.queryByRole('listbox')).not.toBeInTheDocument();
});

test('no match says so in the suggestions', async () => {
  stubApi({ ...ANSWERS, '/api/people?q=zzz': [], '/api/films?q=zzz': page([]) });
  const user = userEvent.setup();
  open();

  await user.type(screen.getByRole('combobox', { name: 'Search films and people' }), 'zzz');

  expect(await screen.findByText('Nothing for “zzz”')).toBeInTheDocument();
  expect(
    screen.getByText('Check the spelling, or search for a director or actor.'),
  ).toBeInTheDocument();
});

test('the typed search can be cleared with one press', async () => {
  stubApi(ANSWERS);
  const user = userEvent.setup();
  open();

  const box = screen.getByRole('combobox', { name: 'Search films and people' });
  expect(box).toHaveAttribute('placeholder', 'Search films and people');
  expect(screen.queryByRole('button', { name: 'Clear search' })).not.toBeInTheDocument();
  await user.type(box, 'par');
  await user.click(screen.getByRole('button', { name: 'Clear search' }));

  expect(box).toHaveValue('');
  expect(box).toHaveFocus();
});

test('on the results page the field shows the search, and follows it', async () => {
  stubApi({ ...ANSWERS, '/api/genres': [] });
  const router = open('/search?q=par');
  const box = screen.getByRole('combobox', { name: 'Search films and people' });

  expect(box).toHaveValue('par');
  expect(screen.queryByRole('listbox')).not.toBeInTheDocument();

  await act(() => router.navigate('/search?q=blade'));
  expect(box).toHaveValue('blade');
});

test('"/" focuses the search field, but not while typing elsewhere', async () => {
  stubApi({ ...ANSWERS, '/api/genres': [] });
  const user = userEvent.setup();
  open('/search');
  const box = screen.getByRole('combobox', { name: 'Search films and people' });

  const year = await screen.findByLabelText('From year');
  await user.type(year, '/');
  expect(year).toHaveFocus();
  act(() => year.blur());
  await user.keyboard('/');

  expect(box).toHaveFocus();
  expect(box).toHaveValue('');
});

test('W-SEARCH-01 empty: recent searches and suggestions', async () => {
  stubApi({
    ...ANSWERS,
    '/api/genres': [
      { id: 18, name: 'Drama' },
      { id: 10770, name: 'TV Movie' },
    ],
  });
  const user = userEvent.setup();
  const router = open();
  const box = screen.getByRole('combobox', { name: 'Search films and people' });

  await user.click(box);
  expect(await screen.findByRole('option', { name: 'Coming soon' })).toBeInTheDocument();
  expect(await screen.findByRole('option', { name: 'Drama' })).toBeInTheDocument();
  expect(screen.queryByRole('option', { name: 'TV Movie' })).not.toBeInTheDocument();
  expect(screen.queryByText('RECENT')).not.toBeInTheDocument();

  await user.type(box, 'par{Enter}');
  expect(router.state.location.search).toBe('?q=par');
  await act(() => router.navigate('/'));
  await user.clear(box);

  expect(await screen.findByText('RECENT')).toBeInTheDocument();
  await user.keyboard('{ArrowDown}{Enter}');
  expect(router.state.location.search).toBe('?q=par');

  await act(() => router.navigate('/'));
  await user.clear(box);
  await user.click(screen.getByRole('button', { name: 'Remove “par” from recent searches' }));
  expect(screen.queryByText('RECENT')).not.toBeInTheDocument();
  expect(localStorage.length).toBe(0);
});

test('suggestions show the picture and the matching part', async () => {
  stubApi({
    ...ANSWERS,
    '/api/films?q=par': page([{ ...card(10, 'Parasite', 2019), poster_path: '/p.jpg' }]),
  });
  const user = userEvent.setup();
  open();

  await user.type(screen.getByRole('combobox', { name: 'Search films and people' }), 'par');

  const film = await screen.findByRole('option', { name: /Parasite/ });
  expect(within(film).getByText('Par').tagName).toBe('STRONG');
  expect(film.querySelector('img')).toHaveAttribute('src', expect.stringContaining('/p.jpg'));
});

test("logging out removes the account's recent searches from the browser", () => {
  signIn('token');
  rememberSearch('ada-id', 'par');
  rememberSearch(undefined, 'guest search');
  localStorage.setItem('other', 'kept');

  signIn('refreshed token');
  expect(recentSearches('ada-id')).toEqual(['par']);

  signOutLocally();

  expect(recentSearches('ada-id')).toEqual([]);
  expect(recentSearches(undefined)).toEqual(['guest search']);
  expect(localStorage.getItem('other')).toBe('kept');
});
