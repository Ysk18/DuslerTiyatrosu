import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { useFilmReviews } from './filmReviewList.ts';
import { FilmReviews, SolarisRating } from './FilmReviews.tsx';
import { me, reply, requestedPaths, stubApi } from './testing.ts';

const DUNE = 438631;
const first = `/api/films/${DUNE}/reviews?page=1`;

afterEach(() => signOutLocally());

function review(
  id: string,
  username: string,
  overrides: Partial<Schemas['FilmReviewDto']> = {},
): Schemas['FilmReviewDto'] {
  return {
    id,
    username,
    text: `${username} liked the sandworms.`,
    spoiler: false,
    watched_on: '2026-11-02',
    rating: 4.5,
    rewatch: false,
    ...overrides,
  };
}

function page(
  reviews: Schemas['FilmReviewDto'][],
  more: Partial<Schemas['FilmReviewsDto']> = {},
): Schemas['FilmReviewsDto'] {
  return { average_rating: 4.25, rating_count: 12, reviews, page: 1, has_more: false, ...more };
}

/** The two parts of the film page that share one answer. */
function Parts({ filmId }: { filmId: number }) {
  const reviews = useFilmReviews(filmId, 0);
  return (
    <>
      <SolarisRating reviews={reviews} />
      <FilmReviews filmId={filmId} reviews={reviews} />
    </>
  );
}

function open(filmId = DUNE) {
  const router = createMemoryRouter(
    [
      { path: '/film/:id', element: <Parts filmId={filmId} /> },
      { path: '/u/:username', element: <p>cinema page</p> },
    ],
    { initialEntries: [`/film/${filmId}`] },
  );
  render(<RouterProvider router={router} />);
  return router;
}

test('W-FILM-01: the film page shows the Solaris average with its count and the reviews', async () => {
  stubApi({
    [first]: page([
      review('r1', 'deniz', { rating: 4.5, rewatch: true }),
      review('r2', 'ece', { rating: null, watched_on: '2026-10-05' }),
    ]),
  });

  open();

  const section = await screen.findByRole('region', { name: 'Reviews' });
  expect(section).toHaveAttribute('data-testid', 'W-FILM-01.reviews');
  const rating = await screen.findByRole('region', { name: 'Solaris rating' });
  expect(within(rating).getByTestId('W-FILM-01.average')).toHaveTextContent('4.25');
  expect(within(rating).getByText('12 ratings')).toBeInTheDocument();

  const items = within(section).getAllByRole('listitem');
  expect(items).toHaveLength(2);
  const [deniz, ece] = items;
  expect(within(deniz).getByRole('link', { name: 'deniz' })).toHaveAttribute('href', '/u/deniz');
  expect(within(deniz).getByLabelText('4.5 stars')).toBeInTheDocument();
  expect(within(deniz).getByText('2 Nov 2026')).toBeInTheDocument();
  expect(within(deniz).getByText('Rewatch')).toBeInTheDocument();
  expect(within(deniz).getByText('deniz liked the sandworms.')).toBeInTheDocument();
  expect(within(ece).getByText('5 Oct 2026')).toBeInTheDocument();
  expect(within(ece).queryByLabelText(/stars$/)).not.toBeInTheDocument();
});

test('SEC-PROF-10: a review whose diary is hidden shows no watch date, stars or rewatch mark', async () => {
  stubApi({
    [first]: page([review('r1', 'deniz', { watched_on: null, rating: null, rewatch: null })]),
  });

  open();

  const section = await screen.findByRole('region', { name: 'Reviews' });
  const item = await within(section).findByRole('listitem');
  expect(within(item).getByRole('link', { name: 'deniz' })).toHaveAttribute('href', '/u/deniz');
  expect(within(item).getByText('deniz liked the sandworms.')).toBeInTheDocument();
  expect(within(item).queryByText(/^Watched/)).not.toBeInTheDocument();
  expect(item.querySelector('time')).toBeNull();
  expect(within(item).queryByLabelText(/stars$/)).not.toBeInTheDocument();
  expect(within(item).queryByText('Rewatch')).not.toBeInTheDocument();
});

test('a single rating reads "1 rating"', async () => {
  stubApi({ [first]: page([], { average_rating: 3, rating_count: 1 }) });

  open();

  expect(await screen.findByText('1 rating')).toBeInTheDocument();
});

test('the author link leads to their cinema', async () => {
  stubApi({ [first]: page([review('r1', 'deniz')]) });
  const user = userEvent.setup();
  const router = open();

  await user.click(await screen.findByRole('link', { name: 'deniz' }));

  expect(router.state.location.pathname).toBe('/u/deniz');
});

test('a spoiler review stays hidden until the reader shows it', async () => {
  stubApi({
    [first]: page([review('r1', 'deniz', { spoiler: true, text: 'Paul drinks the water.' })]),
  });
  const user = userEvent.setup();
  open();

  expect(await screen.findByText('Contains spoilers')).toBeInTheDocument();
  expect(screen.queryByText('Paul drinks the water.')).not.toBeInTheDocument();

  await user.click(screen.getByRole('button', { name: 'Contains spoilers · show' }));

  expect(screen.getByText('Paul drinks the water.')).toBeInTheDocument();
});

test('without ratings or reviews it says so', async () => {
  stubApi({ [first]: page([], { average_rating: null, rating_count: 0 }) });

  open();

  expect(await screen.findByText('No ratings yet')).toBeInTheDocument();
  expect(screen.getByText('No reviews yet')).toBeInTheDocument();
});

test('ratings without reviews still show the average', async () => {
  stubApi({ [first]: page([], { average_rating: 3.5, rating_count: 2 }) });

  open();

  expect(await screen.findByText('3.5')).toBeInTheDocument();
  expect(screen.getByText('2 ratings')).toBeInTheDocument();
  expect(screen.getByText('No reviews yet')).toBeInTheDocument();
});

test('Load more reads the next page and keeps the first one', async () => {
  const fetchMock = stubApi({
    [first]: page([review('r1', 'deniz')], { has_more: true }),
    [`/api/films/${DUNE}/reviews?page=2`]: page([review('r2', 'ece')], { page: 2 }),
  });
  const user = userEvent.setup();
  open();

  await screen.findByRole('link', { name: 'deniz' });
  await user.click(screen.getByRole('button', { name: 'Load more' }));

  expect(await screen.findByRole('link', { name: 'ece' })).toBeInTheDocument();
  expect(screen.getByRole('link', { name: 'deniz' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).toEqual([first, `/api/films/${DUNE}/reviews?page=2`]);
});

test('a film that is not in the catalogue shows that its reviews are not available', async () => {
  stubApi({});

  open(1);

  expect(await screen.findByText('Reviews are not available for this film.')).toBeInTheDocument();
});

test('a failed read offers Try again', async () => {
  const fetchMock = stubApi({ [first]: reply(500) });
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Try again' }));

  expect(requestedPaths(fetchMock)).toEqual([first, first]);
});

test('the signed-in viewer sees their own review marked, with a way to their diary', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    [first]: page([review('r1', 'ece'), review('r2', 'deniz')]),
  });

  open();

  const section = await screen.findByRole('region', { name: 'Reviews' });
  const own = await within(section).findByText('Your review');
  const item = own.closest('li');
  expect(item).not.toBeNull();
  expect(
    within(item as HTMLElement).getByRole('link', { name: 'Edit in your diary' }),
  ).toHaveAttribute('href', '/u/deniz?tab=diary');
  // Another author's review gets no owner link.
  const [ece] = within(section).getAllByRole('listitem');
  expect(within(ece).queryByText('Your review')).not.toBeInTheDocument();
  expect(within(ece).queryByRole('link', { name: 'Edit in your diary' })).not.toBeInTheDocument();
});

test('a visitor who is signed out gets no owner links', async () => {
  stubApi({ [first]: page([review('r1', 'deniz')]) });

  open();

  await screen.findByRole('link', { name: 'deniz' });
  expect(screen.queryByText('Your review')).not.toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'Edit in your diary' })).not.toBeInTheDocument();
});

test('the author reads their own spoiler review on the film page without the veil', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    [first]: page([review('r2', 'deniz', { spoiler: true, text: 'Paul drinks the water.' })]),
  });

  open();

  expect(await screen.findByText('Paul drinks the water.')).toBeInTheDocument();
  expect(screen.queryByText('Contains spoilers')).not.toBeInTheDocument();
});
