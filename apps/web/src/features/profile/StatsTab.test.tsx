import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { me, reply, requestedPaths, stubApi } from './testing.ts';

const THIS_YEAR = new Date().getFullYear();
const lobby = { username: 'deniz', favorites: [] };
const statsPath = (year: number) => `/api/profiles/deniz/stats?year=${year}`;

afterEach(() => signOutLocally());

/** A year's statistics: zeros, with `changes` on top. */
function stats(year: number, changes: Partial<Schemas['YearStatsDto']> = {}) {
  return {
    year,
    films: 0,
    viewings: 0,
    minutes_watched: 0,
    viewings_without_runtime: 0,
    per_month: Array.from({ length: 12 }, (_, n) => ({ month: n + 1, viewings: 0 })),
    ratings: Array.from({ length: 10 }, (_, n) => ({ stars: (n + 1) / 2, films: 0 })),
    unrated_films: 0,
    genres: [],
    directors: [],
    ...changes,
  } satisfies Schemas['YearStatsDto'];
}

const busyYear = (year: number) =>
  stats(year, {
    films: 3,
    viewings: 4,
    minutes_watched: 495,
    per_month: Array.from({ length: 12 }, (_, n) => ({
      month: n + 1,
      viewings: n === 0 ? 2 : n === 10 ? 2 : 0,
    })),
    ratings: Array.from({ length: 10 }, (_, n) => ({
      stars: (n + 1) / 2,
      films: n === 8 ? 1 : n === 7 ? 1 : 0,
    })),
    unrated_films: 1,
    genres: [
      { name: 'Science Fiction', films: 2 },
      { name: 'Drama', films: 1 },
    ],
    directors: [{ id: 137427, name: 'Denis Villeneuve', films: 2 }],
  });

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

test('W-STATS-01: a visitor sees the year in numbers, months, ratings, genres and directors', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: busyYear(THIS_YEAR),
  });

  open('/u/deniz?tab=stats');

  const panel = await screen.findByTestId('W-STATS-01');
  expect(
    await within(panel).findByRole('heading', { name: `deniz’s ${THIS_YEAR} in film` }),
  ).toBeInTheDocument();
  expect(screen.getByRole('tab', { name: 'Stats' })).toHaveAttribute('aria-selected', 'true');
  expect(requestedPaths(fetchMock)).toContain(statsPath(THIS_YEAR));

  // The heading shows before the numbers arrive, so wait for the figures themselves.
  expect((await within(panel).findByText('Films')).nextSibling).toHaveTextContent('3');
  expect(within(panel).getByText('Viewings').nextSibling).toHaveTextContent('4');
  expect(within(panel).getByText('Time watched').nextSibling).toHaveTextContent('8 h 15 min');

  const months = within(panel).getByRole('region', { name: 'Viewings per month' });
  expect(within(months).getByText('January: 2 viewings')).toBeInTheDocument();
  expect(within(months).getByText('November: 2 viewings')).toBeInTheDocument();
  expect(within(months).getByText('March: 0 viewings')).toBeInTheDocument();

  const ratings = within(panel).getByRole('region', { name: 'Ratings' });
  expect(within(ratings).getByText('4.5 stars: 1 film')).toBeInTheDocument();
  expect(within(ratings).getByText('Not rated: 1 film')).toBeInTheDocument();

  const genres = within(panel).getByRole('region', { name: 'Top genres' });
  expect(within(genres).getByText('Science Fiction')).toBeInTheDocument();
  expect(within(genres).getByText('2 films')).toBeInTheDocument();

  const directors = within(panel).getByRole('region', { name: 'Top directors' });
  expect(within(directors).getByRole('link', { name: 'Denis Villeneuve' })).toHaveAttribute(
    'href',
    expect.stringMatching(/^\/person\/\d+$/),
  );
});

test('the year picker reads another year and keeps it in the address', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: stats(THIS_YEAR),
    [statsPath(THIS_YEAR - 1)]: busyYear(THIS_YEAR - 1),
  });
  const user = userEvent.setup();
  const router = open('/u/deniz?tab=stats');

  await user.selectOptions(await screen.findByLabelText('Year'), String(THIS_YEAR - 1));

  const panel = screen.getByTestId('W-STATS-01');
  expect(
    await within(panel).findByRole('heading', { name: `deniz’s ${THIS_YEAR - 1} in film` }),
  ).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).toContain(statsPath(THIS_YEAR - 1));
  const params = new URLSearchParams(router.state.location.search);
  expect(params.get('tab')).toBe('stats');
  expect(params.get('year')).toBe(String(THIS_YEAR - 1));
});

test('previous and next year buttons step the year; next stops at this year', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: stats(THIS_YEAR),
    [statsPath(THIS_YEAR - 1)]: stats(THIS_YEAR - 1),
  });
  const user = userEvent.setup();
  const router = open('/u/deniz?tab=stats');

  expect(await screen.findByRole('button', { name: 'Next year' })).toBeDisabled();
  await user.click(screen.getByRole('button', { name: 'Previous year' }));

  expect(await screen.findByLabelText('Year')).toHaveValue(String(THIS_YEAR - 1));
  expect(new URLSearchParams(router.state.location.search).get('year')).toBe(String(THIS_YEAR - 1));
  expect(screen.getByRole('button', { name: 'Next year' })).toBeEnabled();
});

test('a shared link opens the year it names, an old one included', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(1999)]: busyYear(1999),
  });

  open('/u/deniz?tab=stats&year=1999');

  expect(await screen.findByRole('heading', { name: 'deniz’s 1999 in film' })).toBeInTheDocument();
  expect(screen.getByLabelText('Year')).toHaveValue('1999');
  expect(requestedPaths(fetchMock)).not.toContain(statsPath(THIS_YEAR));
});

test('a year in the address that is not a year falls back to this year', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: stats(THIS_YEAR),
  });

  open('/u/deniz?tab=stats&year=abc');

  expect(await screen.findByLabelText('Year')).toHaveValue(String(THIS_YEAR));
  await screen.findByText(`No films logged in ${THIS_YEAR}`);
  expect(requestedPaths(fetchMock).filter((path) => path.includes('/stats'))).toEqual([
    statsPath(THIS_YEAR),
  ]);
});

test('an empty year says so; the owner is told how to fill it', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: stats(THIS_YEAR),
  });

  open('/u/deniz?tab=stats');

  expect(await screen.findByText(`No films logged in ${THIS_YEAR}`)).toBeInTheDocument();
  expect(
    await screen.findByText('Log a film with a watch date in this year and it counts here.'),
  ).toBeInTheDocument();
  expect(
    await screen.findByRole('heading', { name: `Your ${THIS_YEAR} in film` }),
  ).toBeInTheDocument();
});

test('a visitor gets no owner hint for an empty year', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: stats(THIS_YEAR),
  });

  open('/u/deniz?tab=stats');

  expect(await screen.findByText(`No films logged in ${THIS_YEAR}`)).toBeInTheDocument();
  expect(screen.queryByText(/Log a film with a watch date/)).not.toBeInTheDocument();
});

test('hidden statistics say they are private, and the year picker stays', async () => {
  stubApi({ '/api/profiles/deniz': lobby });

  open('/u/deniz?tab=stats');

  expect(await screen.findByText('deniz keeps their statistics private.')).toBeInTheDocument();
  expect(screen.getByLabelText('Year')).toBeInTheDocument();
});

test('a failed read offers Try again, which reads the year again', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: reply(500, { error: { code: 'internal', message: 'Oops.' } }),
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=stats');

  const retry = await screen.findByRole('button', { name: 'Try again' });
  stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: busyYear(THIS_YEAR),
  });
  await user.click(retry);

  expect(await screen.findByText('January: 2 viewings')).toBeInTheDocument();
});

test('minutes are a lower bound when some viewings have no known runtime', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    [statsPath(THIS_YEAR)]: { ...busyYear(THIS_YEAR), viewings_without_runtime: 1 },
  });

  open('/u/deniz?tab=stats');

  expect(await screen.findByText('Time watched')).toBeInTheDocument();
  expect(screen.getByText('Time watched').nextSibling).toHaveTextContent('at least 8 h 15 min');
  expect(screen.getByText('1 viewing has no known runtime.')).toBeInTheDocument();
});

test('the Stats tab opens from the cinema tabs', async () => {
  stubApi({
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': { films: [], page: 1, has_more: false },
    [statsPath(THIS_YEAR)]: busyYear(THIS_YEAR),
  });
  const user = userEvent.setup();
  const router = open('/u/deniz');

  await user.click(await screen.findByRole('tab', { name: 'Stats' }));

  expect(await screen.findByText('January: 2 viewings')).toBeInTheDocument();
  expect(new URLSearchParams(router.state.location.search).get('tab')).toBe('stats');
});
