import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import { card, person, stubApi } from './testing.ts';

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
});
