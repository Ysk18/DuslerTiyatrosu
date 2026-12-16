import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import { card, requestedPaths, stubApi } from './testing.ts';

const DUNE = card(438631, 'Dune', 2021);
const ARRIVAL = card(329865, 'Arrival', 2016);

const lobby = { username: 'deniz', favorites: [DUNE, ARRIVAL] };

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

test('W-PROFILE-01: a visited cinema shows its name, favorites and the watched shelf', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': {
      films: [{ film: ARRIVAL, last_watched: '2026-11-01', rating: 4.5 }],
      page: 1,
      has_more: false,
    },
  });

  open('/u/deniz');

  expect(await screen.findByRole('heading', { level: 1, name: 'deniz' })).toBeInTheDocument();
  const favorites = screen.getByRole('region', { name: 'Now showing · Favorites' });
  expect(within(favorites).getByRole('img', { name: 'Dune' })).toBeInTheDocument();
  expect(within(favorites).getByRole('img', { name: 'Arrival' })).toBeInTheDocument();
  // Four frames: the two that are not chosen are empty.
  expect(within(favorites).getAllByText('Empty frame')).toHaveLength(2);

  expect(screen.getByRole('tab', { name: 'Watched' })).toHaveAttribute('aria-selected', 'true');
  const shelf = await screen.findByRole('tabpanel');
  expect(await within(shelf).findByRole('img', { name: 'Arrival' })).toBeInTheDocument();
  expect(within(shelf).getByLabelText('4.5 stars')).toBeInTheDocument();
});

test('a cinema that does not exist or is hidden says so, without telling which', async () => {
  stubApi({});

  open('/u/nobody');

  expect(await screen.findByRole('heading', { name: 'Cinema not found' })).toBeInTheDocument();
  expect(screen.getByText(/does not exist, or its owner keeps it private/)).toBeInTheDocument();
  // The same test id as the other not-found page, as the app's one not-found screen.
  expect(screen.getByTestId('W-SYSTEM-01')).toBeInTheDocument();
  expect(screen.getByRole('link', { name: 'Back to the lobby' })).toHaveAttribute(
    'data-testid',
    'W-SYSTEM-01.back-to-lobby',
  );
});

test('the shelves can be sorted by rating and filtered by the year watched', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': { films: [], page: 1, has_more: false },
    '/api/profiles/deniz/shelves?page=1&sort=rating': { films: [], page: 1, has_more: false },
    '/api/profiles/deniz/shelves?page=1&sort=rating&year=2025': {
      films: [{ film: DUNE, last_watched: '2025-03-01', rating: null }],
      page: 1,
      has_more: false,
    },
  });
  const user = userEvent.setup();
  open('/u/deniz');

  expect(await screen.findByText('Log a film and it lands on this shelf.')).toBeInTheDocument();
  await user.selectOptions(screen.getByLabelText('Sort by'), 'rating');
  await user.selectOptions(screen.getByLabelText('Year watched'), '2025');

  const panel = screen.getByRole('tabpanel');
  expect(await within(panel).findByRole('img', { name: 'Dune' })).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).toContain(
    '/api/profiles/deniz/shelves?page=1&sort=rating&year=2025',
  );
});

test('W-DIARY-03: the diary lists entries and keeps a spoiler review hidden until shown', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': {
      entries: [
        {
          id: 'e1',
          film: DUNE,
          watched_on: '2026-11-02',
          rating: 5,
          rewatch: true,
          review: { id: 'r1', text: 'Paul drinks the water.', spoiler: true },
        },
        {
          id: 'e2',
          film: ARRIVAL,
          watched_on: '2026-10-01',
          rating: null,
          rewatch: false,
          review: { id: 'r2', text: 'Quiet and big.', spoiler: false },
        },
      ],
      page: 1,
      has_more: false,
    },
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  expect(await screen.findByText('Quiet and big.')).toBeInTheDocument();
  expect(screen.getByText('Rewatch')).toHaveAttribute(
    'data-testid',
    expect.stringMatching(/^W-DIARY-03\.entry-.+\.rewatch$/),
  );
  expect(screen.getByText('Quiet and big.')).toHaveAttribute(
    'data-testid',
    expect.stringMatching(/^W-DIARY-03\.entry-.+\.text$/),
  );
  expect(screen.queryByText('Paul drinks the water.')).not.toBeInTheDocument();

  await user.click(screen.getByRole('button', { name: 'Contains spoilers · show' }));

  expect(screen.getByText('Paul drinks the water.')).toBeInTheDocument();
});

test('FR-03.4: a verified account shows the blue tick next to the username', async () => {
  stubApi({
    '/api/profiles/deniz': { ...lobby, verified: true },
    '/api/profiles/deniz/shelves?page=1&sort=watched': { films: [], page: 1, has_more: false },
  });
  open('/u/deniz');

  // The name is the heading; the tick sits right after the @username.
  expect(await screen.findByRole('heading', { level: 1, name: 'deniz' })).toBeInTheDocument();
  const username = screen.getByTestId('W-PROFILE-01.username');
  expect(username).toHaveTextContent('@deniz');
  expect(within(username).getByRole('img', { name: 'Verified account' })).toBeInTheDocument();
  expect(screen.getByTestId('W-PROFILE-01.verified')).toBeInTheDocument();
});

test('an account that is not verified has no tick', async () => {
  stubApi({
    '/api/profiles/deniz': { ...lobby, verified: false },
    '/api/profiles/deniz/shelves?page=1&sort=watched': { films: [], page: 1, has_more: false },
  });
  open('/u/deniz');

  expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument();
  expect(screen.queryByRole('img', { name: 'Verified account' })).not.toBeInTheDocument();
});

test('W-DIARY-03: the diary is filtered by year and then by month (FR-08.5)', async () => {
  const year = String(new Date().getFullYear());
  const entry = (id: string, film: typeof DUNE, watched_on: string) => ({
    id,
    film,
    watched_on,
    rating: null,
    rewatch: false,
    review: null,
  });
  const fetchMock = stubApi({
    // No favorites: their posters would repeat the titles.
    '/api/profiles/deniz': { ...lobby, favorites: [] },
    '/api/profiles/deniz/diary?page=1': {
      entries: [entry('e1', DUNE, `${year}-11-02`), entry('e2', ARRIVAL, '2016-10-01')],
      page: 1,
      has_more: false,
    },
    [`/api/profiles/deniz/diary?page=1&year=${year}`]: {
      entries: [entry('e1', DUNE, `${year}-11-02`)],
      page: 1,
      has_more: false,
    },
    [`/api/profiles/deniz/diary?page=1&year=${year}&month=11`]: {
      entries: [entry('e1', DUNE, `${year}-11-02`)],
      page: 1,
      has_more: false,
    },
    [`/api/profiles/deniz/diary?page=1&year=${year}&month=3`]: {
      entries: [],
      page: 1,
      has_more: false,
    },
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  expect(await screen.findByText('Arrival')).toBeInTheDocument();
  const yearSelect = screen.getByRole('combobox', { name: 'Year' });
  expect(yearSelect).toHaveAttribute('data-testid', 'W-DIARY-03.year');
  // Months only make sense within a year (the API takes `month` only with `year`).
  expect(screen.queryByRole('radiogroup', { name: 'Month' })).not.toBeInTheDocument();

  await user.selectOptions(yearSelect, year);

  expect(await screen.findByText('Dune')).toBeInTheDocument();
  expect(screen.queryByText('Arrival')).not.toBeInTheDocument();
  const months = screen.getByRole('radiogroup', { name: 'Month' });
  expect(within(months).getByRole('radio', { name: 'All' })).toBeChecked();

  await user.click(within(months).getByRole('radio', { name: 'Nov' }));
  expect(await screen.findByText('Dune')).toBeInTheDocument();

  await user.click(within(months).getByRole('radio', { name: 'Mar' }));
  expect(await screen.findByText(`No entries in March ${year}`)).toBeInTheDocument();

  // Back to every year: the month is cleared with it.
  await user.selectOptions(yearSelect, '');
  expect(await screen.findByText('Arrival')).toBeInTheDocument();
  expect(screen.queryByRole('radiogroup', { name: 'Month' })).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).toEqual(
    expect.arrayContaining([
      `/api/profiles/deniz/diary?page=1&year=${year}`,
      `/api/profiles/deniz/diary?page=1&year=${year}&month=11`,
      `/api/profiles/deniz/diary?page=1&year=${year}&month=3`,
    ]),
  );
});

test('a private section says it is private and the rest of the cinema still works', async () => {
  stubApi({ '/api/profiles/deniz': lobby });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByRole('tab', { name: 'Diary' }));

  expect(await screen.findByText('deniz keeps this section private.')).toBeInTheDocument();
  expect(screen.getByTestId('W-PROFILE-01.section-private')).toHaveTextContent(
    'deniz keeps this section private.',
  );
  expect(screen.getByRole('heading', { level: 1, name: 'deniz' })).toBeInTheDocument();
});

test('long lists load more pages on request', async () => {
  const first = Array.from({ length: 30 }, (_, n) => card(n + 1, `Film ${n + 1}`));
  stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/watchlist?page=1': { films: first, page: 1, has_more: true },
    '/api/profiles/deniz/watchlist?page=2': { films: [DUNE], page: 2, has_more: false },
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=watchlist');

  const panel = await screen.findByRole('tabpanel');
  expect(await within(panel).findByRole('img', { name: 'Film 30' })).toBeInTheDocument();
  await user.click(within(panel).getByRole('button', { name: 'Load more' }));

  expect(await within(panel).findByRole('img', { name: 'Dune' })).toBeInTheDocument();
  expect(within(panel).getByRole('img', { name: 'Film 1' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
});

test('W-LISTS-02: the lists tab shows each list with its count and links to it', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/lists?page=1': {
      lists: [
        {
          id: 'l1',
          title: 'Rainy Sunday films',
          description: 'Calm ones.',
          film_count: 6,
          preview: [DUNE],
        },
      ],
      page: 1,
      has_more: false,
    },
  });
  open('/u/deniz?tab=lists');

  const link = await screen.findByRole('link', { name: /Rainy Sunday films/ });
  expect(link).toHaveAttribute('href', '/lists/l1');
  expect(within(link).getByText('6 films')).toBeInTheDocument();
});

test('an empty watchlist and no lists show their empty states', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/watchlist?page=1': { films: [], page: 1, has_more: false },
    '/api/profiles/deniz/lists?page=1': { lists: [], page: 1, has_more: false },
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=watchlist');

  expect(await screen.findByText('Add films you want to watch')).toBeInTheDocument();
  await user.click(screen.getByRole('tab', { name: 'Lists' }));
  expect(await screen.findByText('No lists yet')).toBeInTheDocument();
});

test('every film of a cinema opens its film page (UI-004)', async () => {
  stubApi({
    '/api/profiles/deniz': { username: 'deniz', favorites: [DUNE] },
    '/api/profiles/deniz/shelves?page=1&sort=watched': {
      films: [{ film: ARRIVAL, last_watched: '2026-11-01', rating: null }],
      page: 1,
      has_more: false,
    },
    '/api/profiles/deniz/diary?page=1': {
      entries: [
        {
          id: 'e1',
          film: ARRIVAL,
          watched_on: '2026-11-02',
          rating: null,
          rewatch: false,
          review: null,
        },
      ],
      page: 1,
      has_more: false,
    },
    '/api/profiles/deniz/watchlist?page=1': { films: [ARRIVAL], page: 1, has_more: false },
  });
  const user = userEvent.setup();
  open('/u/deniz');

  const favorites = await screen.findByRole('region', { name: 'Now showing · Favorites' });
  expect(within(favorites).getByRole('link', { name: /^Dune/ })).toHaveAttribute(
    'href',
    '/film/438631',
  );
  for (const tab of ['Watched', 'Diary', 'Watchlist']) {
    await user.click(screen.getByRole('tab', { name: tab }));
    const panel = screen.getByRole('tabpanel');
    const link = await within(panel).findByRole('link', { name: /^Arrival/ });
    expect(link, tab).toHaveAttribute('href', '/film/329865');
  }
});
