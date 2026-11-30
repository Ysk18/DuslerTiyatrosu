import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import { GENRES, card, person, requested, stubApi } from './testing.ts';

const PARASITE = card(496243, 'Parasite', 2019, ['Comedy', 'Drama']);
const PARIS = card(2, 'Paris, Texas', 1984, ['Drama']);
const PARK = person(21684, 'Park Chan-wook', 'Directing');
const CELINE = person(1599133, 'Celine Song', 'Directing');

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

const page = (films: unknown[], hasMore = false, n = 1) => ({ films, page: n, has_more: hasMore });

test('W-SEARCH-02: results for a search show the people and the films (FR-05.5)', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/people?q=par': [PARK],
    '/api/films?q=par': page([PARASITE, PARIS]),
  });

  open('/search?q=par');

  expect(await screen.findByRole('heading', { name: 'Results for “par”' })).toBeInTheDocument();
  const people = await screen.findByRole('region', { name: 'People' });
  expect(within(people).getByRole('link', { name: /Park Chan-wook/ })).toHaveAttribute(
    'href',
    '/person/21684',
  );
  expect(within(people).getByText('Director')).toBeInTheDocument();
  const films = screen.getByRole('region', { name: 'Films' });
  expect(within(films).getByRole('link', { name: /Parasite/ })).toHaveAttribute(
    'href',
    '/film/496243',
  );
  expect(within(films).getByText('2019')).toBeInTheDocument();
  expect(within(films).getByRole('link', { name: /Paris, Texas/ })).toBeInTheDocument();
});

test('genres combine: a film must have every selected genre (FR-05.6)', async () => {
  const fetchMock = stubApi({
    '/api/genres': GENRES,
    '/api/people?q=par': [],
    '/api/films?q=par': page([PARASITE, PARIS]),
    '/api/films?q=par&genre=18': page([PARASITE, PARIS]),
    '/api/films?q=par&genre=18%2C35': page([PARASITE]),
  });
  const user = userEvent.setup();
  const router = open('/search?q=par');

  const filters = await screen.findByRole('region', { name: 'Filters' });
  expect(within(filters).getByText('Genres · all of')).toBeInTheDocument();
  await user.click(await within(filters).findByRole('button', { name: 'Drama' }));
  await user.click(within(filters).getByRole('button', { name: 'Comedy' }));

  expect(within(filters).getByRole('button', { name: 'Drama' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  expect(await screen.findByText('1 film shown')).toBeInTheDocument();
  expect(requested(fetchMock)).toContain('/api/films?q=par&genre=18%2C35');
  expect(router.state.location.search).toBe('?q=par&genre=18%2C35');
});

test('a release year range narrows the films (FR-05.6)', async () => {
  const fetchMock = stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE, PARIS]),
    '/api/films?year_from=2000': page([PARASITE]),
    '/api/films?year_from=2000&year_to=2020': page([PARASITE]),
  });
  const user = userEvent.setup();
  open('/search');

  await user.type(await screen.findByLabelText('From year'), '2000');
  await user.type(screen.getByLabelText('To year'), '2020');
  await user.click(screen.getByRole('button', { name: 'Apply years' }));

  expect(await screen.findByText('1 film shown')).toBeInTheDocument();
  expect(requested(fetchMock)).toContain('/api/films?year_from=2000&year_to=2020');
});

test('a director is picked by name and shown as a removable chip (FR-05.6)', async () => {
  const fetchMock = stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE, PARIS]),
    '/api/people?q=celine': [CELINE, person(5, 'Celine Dion', 'Acting')],
    '/api/films?director=1599133': page([card(666277, 'Past Lives', 2023)]),
  });
  const user = userEvent.setup();
  const router = open('/search');

  await user.type(await screen.findByLabelText('Director'), 'celine');
  await user.click(await screen.findByRole('option', { name: /Celine Song/ }));

  expect(await screen.findByRole('link', { name: /Past Lives/ })).toBeInTheDocument();
  expect(router.state.location.search).toBe('?director=1599133');
  expect(requested(fetchMock)).toContain('/api/films?director=1599133');

  await user.click(screen.getByRole('button', { name: 'Remove director Celine Song' }));
  expect(router.state.location.search).toBe('');
});

test('a director from the address gets its name from the person page', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films?director=1599133': page([card(666277, 'Past Lives', 2023)]),
    '/api/people/1599133': {
      id: 1599133,
      name: 'Celine Song',
      biography: '',
      directed: [],
      acted: [],
    },
  });

  open('/search?director=1599133');

  expect(
    await screen.findByRole('button', { name: 'Remove director Celine Song' }),
  ).toBeInTheDocument();
});

test('"Load more" adds the next page while there is one', async () => {
  const fetchMock = stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE], true),
    '/api/films?page=2': page([PARIS], false, 2),
  });
  const user = userEvent.setup();
  open('/search');

  await user.click(await screen.findByRole('button', { name: 'Load more' }));

  expect(await screen.findByRole('link', { name: /Paris, Texas/ })).toBeInTheDocument();
  expect(screen.getByRole('link', { name: /Parasite/ })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
  expect(requested(fetchMock)).toContain('/api/films?page=2');
});

test('no match for a search says so', async () => {
  stubApi({ '/api/genres': GENRES, '/api/people?q=zzz': [], '/api/films?q=zzz': page([]) });

  open('/search?q=zzz');

  expect(await screen.findByRole('heading', { name: 'Nothing for “zzz”' })).toBeInTheDocument();
  expect(
    screen.getByText('Check the spelling, or search for a director or actor.'),
  ).toBeInTheDocument();
});

test('no match with filters offers to clear them', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films?genre=35': page([]),
    '/api/films': page([PARIS]),
  });
  const user = userEvent.setup();
  const router = open('/search?genre=35');

  expect(await screen.findByRole('heading', { name: 'No films match' })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Clear filters' }));

  expect(await screen.findByRole('link', { name: /Paris, Texas/ })).toBeInTheDocument();
  expect(router.state.location.search).toBe('');
});

test('a failed search says so and "Try again" searches again', async () => {
  const fetchMock = stubApi({ '/api/genres': GENRES });
  const user = userEvent.setup();
  open('/search?q=par');

  expect(await screen.findByRole('heading', { name: 'Couldn’t load results' })).toBeInTheDocument();
  fetchMock.mockImplementation(async (input: RequestInfo | URL) => {
    const path = String(input);
    if (path === '/api/people?q=par') return Response.json([]);
    if (path === '/api/films?q=par') return Response.json(page([PARASITE]));
    return Response.json(GENRES);
  });
  await user.click(screen.getByRole('button', { name: 'Try again' }));

  expect(await screen.findByRole('link', { name: /Parasite/ })).toBeInTheDocument();
});
