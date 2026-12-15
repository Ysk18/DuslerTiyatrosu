import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test, vi } from 'vitest';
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
  expect(within(films).getByRole('link', { name: /Parasite.*2019/ })).toBeInTheDocument();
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
  expect(within(filters).getByText('Genres · any of')).toBeInTheDocument();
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
    '/api/people?q=celine&role=director': [CELINE, person(5, 'Celine Dion', 'Acting')],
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

test('narrow screens: the filters open in a dialog and act at once (W-SEARCH-02)', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE, PARIS], true),
    '/api/films?genre=18': page([PARASITE, PARIS]),
    '/api/films?genre=18&year_from=2000': page([PARASITE]),
  });
  const user = userEvent.setup();
  const router = open('/search');

  const button = await screen.findByRole('button', { name: 'Filters' });
  await user.click(button);
  const dialog = screen.getByRole('dialog', { name: 'Filters' });
  expect(await within(dialog).findByRole('button', { name: 'Show 2+ films' })).toBeInTheDocument();
  await user.click(await within(dialog).findByRole('button', { name: 'Drama' }));
  // Years typed here count without "Apply years": leaving the field is enough.
  await user.type(within(dialog).getByLabelText('From year'), '2000');
  await user.click(within(dialog).getByRole('button', { name: /^Show/ }));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(router.state.location.search).toBe('?genre=18&year_from=2000');
  expect(screen.getByRole('button', { name: 'Filters, 2 active' })).toHaveFocus();
});

test('active filters are chips that can be removed one by one or all at once', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/people/1599133': {
      id: 1599133,
      name: 'Celine Song',
      biography: '',
      directed: [],
      acted: [],
    },
    '/api/films?q=par&genre=18%2C35&year_from=2000&year_to=2026&director=1599133': page([PARASITE]),
    '/api/films?q=par&genre=35&year_from=2000&year_to=2026&director=1599133': page([PARASITE]),
    '/api/films?q=par&genre=35&director=1599133': page([PARASITE]),
    '/api/films?q=par': page([PARASITE, PARIS]),
    '/api/people?q=par': [],
  });
  const user = userEvent.setup();
  const router = open('/search?q=par&genre=18,35&year_from=2000&year_to=2026&director=1599133');

  expect(await screen.findByRole('button', { name: 'Filters, 4 active' })).toBeInTheDocument();
  const chips = screen.getByRole('list', { name: 'Active filters' });
  expect(
    await within(chips).findByRole('button', { name: 'Remove filter Celine Song' }),
  ).toBeInTheDocument();
  await user.click(await within(chips).findByRole('button', { name: 'Remove filter Drama' }));
  expect(new URLSearchParams(router.state.location.search).get('genre')).toBe('35');
  await user.click(within(chips).getByRole('button', { name: 'Remove filter 2000–2026' }));
  expect(router.state.location.search).toBe('?q=par&genre=35&director=1599133');
  // The fields of the panel follow the address.
  expect(screen.getByLabelText('From year')).toHaveValue('');

  await user.click(screen.getByRole('button', { name: 'Clear all' }));
  expect(router.state.location.search).toBe('?q=par');
  expect(screen.queryByRole('list', { name: 'Active filters' })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Filters' })).toHaveFocus();
});

test('the filter panel clears every filter, and can be closed in the dialog', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films?genre=18': page([PARASITE]),
    '/api/films': page([PARASITE, PARIS]),
  });
  const user = userEvent.setup();
  const router = open('/search?genre=18');

  await user.click(await screen.findByRole('button', { name: 'Filters, 1 active' }));
  await user.click(screen.getByRole('button', { name: 'Close' }));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

  const panel = screen.getByRole('region', { name: 'Filters' });
  await user.click(within(panel).getByRole('button', { name: 'Clear all filters' }));
  expect(router.state.location.search).toBe('');
  expect(
    within(panel).queryByRole('button', { name: 'Clear all filters' }),
  ).not.toBeInTheDocument();
});

test('a year range that cannot be is refused at the fields, and nothing is asked for', async () => {
  const fetchMock = stubApi({ '/api/genres': GENRES, '/api/films': page([PARASITE]) });
  const user = userEvent.setup();
  const router = open('/search');
  const from = await screen.findByLabelText('From year');

  await user.type(from, '2015');
  await user.type(screen.getByLabelText('To year'), '1990');
  await user.click(screen.getByRole('button', { name: 'Apply years' }));

  expect(await screen.findByRole('alert')).toHaveTextContent('From must not be after To.');
  expect(from).toHaveAttribute('aria-invalid', 'true');
  await user.clear(from);
  await user.type(from, '18');
  await user.click(screen.getByRole('button', { name: 'Apply years' }));

  expect(screen.getByRole('alert')).toHaveTextContent('Enter years between 1870 and 2100.');
  expect(router.state.location.search).toBe('');
  expect(requested(fetchMock).filter((path) => path.startsWith('/api/films?'))).toEqual([]);
});

test('filters the server refuses can be cleared, without blaming the connection', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films?year_from=2015&year_to=1990': Response.json(
      { error: { code: 'validation', message: 'year_from must not be after year_to' } },
      { status: 422 },
    ),
    '/api/films': page([PARASITE]),
  });
  const user = userEvent.setup();
  const router = open('/search?year_from=2015&year_to=1990');

  expect(await screen.findByText('These filters cannot be used.')).toBeInTheDocument();
  expect(screen.queryByText(/Check your connection/)).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Clear filters' }));

  expect(await screen.findByText('1 film shown')).toBeInTheDocument();
  expect(router.state.location.search).toBe('');
});

test('a director is picked with the keyboard, and the list closes', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE]),
    '/api/people?q=celine&role=director': [CELINE, person(5, 'Celine Dion', 'Acting')],
    '/api/films?director=5': page([PARIS]),
  });
  const user = userEvent.setup();
  const router = open('/search');
  const field = await screen.findByRole('combobox', { name: 'Director' });

  await user.type(field, 'celine');
  await screen.findByRole('option', { name: /Celine Song/ });
  await user.keyboard('{Escape}');
  expect(screen.queryByRole('listbox')).not.toBeInTheDocument();

  await user.keyboard('{ArrowDown}{ArrowDown}');
  const second = screen.getByRole('option', { name: /Celine Dion/ });
  expect(second).toHaveAttribute('aria-selected', 'true');
  expect(field).toHaveAttribute('aria-activedescendant', second.id);
  await user.tab();
  expect(screen.queryByRole('listbox')).not.toBeInTheDocument();

  await user.click(field);
  await user.keyboard('{ArrowDown}{ArrowDown}{Enter}');
  expect(router.state.location.search).toBe('?director=5');
  expect(screen.getByRole('button', { name: 'Remove director Celine Dion' })).toHaveFocus();
});

test('a person nobody is called says so', async () => {
  stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE]),
    '/api/people?q=zzz&role=actor': [],
  });
  const user = userEvent.setup();
  open('/search');

  await user.type(await screen.findByRole('combobox', { name: 'Actor' }), 'zzz');

  expect(await screen.findByText('Nobody found for “zzz”')).toBeInTheDocument();
});

test('a failed next page keeps the films shown and offers to try again', async () => {
  const answers: Record<string, unknown> = {
    '/api/genres': GENRES,
    '/api/films': page([PARASITE], true),
  };
  stubApi(answers);
  const user = userEvent.setup();
  open('/search');

  await user.click(await screen.findByRole('button', { name: 'Load more' }));

  expect(await screen.findByText('Couldn’t load more films.')).toBeInTheDocument();
  expect(screen.getByRole('link', { name: /Parasite/ })).toBeInTheDocument();

  answers['/api/films?page=2'] = page([PARIS], false, 2);
  await user.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByRole('link', { name: /Paris, Texas/ })).toBeInTheDocument();
  expect(screen.queryByText('Couldn’t load more films.')).not.toBeInTheDocument();
});

test('Back shows the loaded pages at the same place; a new visit starts over', async () => {
  const fetchMock = stubApi({
    '/api/genres': GENRES,
    '/api/films': page([PARASITE], true),
    '/api/films?page=2': page([PARIS], false, 2),
  });
  const scrollTo = vi.spyOn(window, 'scrollTo').mockImplementation(() => {});
  const user = userEvent.setup();
  const router = open('/search');
  await user.click(await screen.findByRole('button', { name: 'Load more' }));
  const last = await screen.findByRole('link', { name: /Paris, Texas/ });
  vi.stubGlobal('scrollY', 700);
  window.dispatchEvent(new Event('scroll'));

  await user.click(last);
  await waitFor(() => expect(router.state.location.pathname).toMatch(/^\/film\//));
  await router.navigate(-1);

  expect(await screen.findByRole('link', { name: /Paris, Texas/ })).toBeInTheDocument();
  expect(scrollTo).toHaveBeenCalledWith(0, 700);
  const first = () => requested(fetchMock).filter((path) => path === '/api/films');
  expect(first()).toHaveLength(1);

  await router.navigate('/coming-soon');
  await router.navigate('/search');
  await screen.findByRole('button', { name: 'Load more' });
  expect(first()).toHaveLength(2);
  expect(screen.queryByRole('link', { name: /Paris, Texas/ })).not.toBeInTheDocument();
});
