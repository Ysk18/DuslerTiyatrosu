import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, describe, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { useFilmReviews } from './filmReviewList.ts';
import { FilmReviews } from './FilmReviews.tsx';
import { card, me, reply, sentBody, stubApi } from './testing.ts';

// FR-02.11: report entry points on the pages that exist (identity authz-web).

const DUNE = 438631;
const reviews = `/api/films/${DUNE}/reviews?page=1`;
const reviewId = '0190e6c0-0000-7000-8000-0000000000e1';

function filmReviews(): Schemas['FilmReviewsDto'] {
  const review = (id: string, username: string): Schemas['FilmReviewDto'] => ({
    id,
    author_id: `u-${username}`,
    username,
    verified: false,
    text: `${username} liked the sandworms.`,
    spoiler: false,
    watched_on: null,
    rating: null,
    rewatch: false,
  });
  return {
    average_rating: null,
    rating_count: 0,
    rating_distribution: [],
    reviews: [review(reviewId, 'ece'), review('0190e6c0-0000-7000-8000-0000000000e2', 'deniz')],
    page: 1,
    has_more: false,
  };
}

function Reviews() {
  return <FilmReviews filmId={DUNE} reviews={useFilmReviews(DUNE, 0)} />;
}

function openReviews() {
  const router = createMemoryRouter([{ path: '/film/:id', element: <Reviews /> }], {
    initialEntries: [`/film/${DUNE}`],
  });
  render(<RouterProvider router={router} />);
  return screen.findByRole('region', { name: 'Reviews' });
}

const list = (username: string) => ({
  '/api/lists/l1?page=1': {
    id: 'l1',
    username,
    title: 'Rainy Sunday films',
    description: null,
    films: [card(1, 'Dune')],
    page: 1,
    has_more: false,
  },
});

function openList() {
  render(
    <RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: ['/lists/l1'] })} />,
  );
  return screen.findByRole('heading', { name: 'Rainy Sunday films' });
}

afterEach(() => signOutLocally());

describe('W-FILM-01 reviews: Report review', () => {
  test("a signed-in reader reports another author's review, not their own", async () => {
    signIn('token');
    const fetchMock = stubApi({
      '/api/auth/me': me('deniz'),
      [reviews]: filmReviews(),
      'POST /api/reports': reply(204),
    });
    const section = await openReviews();
    await within(section).findByText('Your review');
    const [ece, deniz] = within(section).getAllByRole('listitem');
    expect(within(deniz).queryByTestId('W-FILM-01.report-review')).not.toBeInTheDocument();

    await userEvent.click(within(ece).getByTestId('W-FILM-01.report-review'));
    const dialog = screen.getByRole('dialog', { name: 'Report review' });
    expect(within(dialog).getByText('Review by @ece')).toBeInTheDocument();
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spoiler' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
    expect(sentBody(fetchMock, 'POST /api/reports')).toEqual({
      target: { kind: 'review', id: reviewId },
      reason: 'spoiler',
      comment: null,
    });
  });

  test('a guest gets no Report button', async () => {
    stubApi({ [reviews]: filmReviews() });
    const section = await openReviews();
    await within(section).findByText('ece liked the sandworms.');

    expect(within(section).queryByTestId('W-FILM-01.report-review')).not.toBeInTheDocument();
  });
});

describe('W-LISTS-03: Report list', () => {
  test("a signed-in visitor reports someone else's list", async () => {
    signIn('token');
    const fetchMock = stubApi({
      '/api/auth/me': me('ece'),
      ...list('deniz'),
      'POST /api/reports': reply(204),
    });
    await openList();

    await userEvent.click(await screen.findByTestId('W-LISTS-03.report'));
    const dialog = screen.getByRole('dialog', { name: 'Report list' });
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spam' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
    expect(sentBody(fetchMock, 'POST /api/reports')).toEqual({
      target: { kind: 'list', id: 'l1' },
      reason: 'spam',
      comment: null,
    });
  });

  test('the owner gets no Report button, whatever the case of the name', async () => {
    signIn('token');
    stubApi({ '/api/auth/me': me('deniz'), ...list('Deniz') });
    await openList();
    await screen.findByRole('button', { name: 'Edit list' });
    expect(screen.queryByTestId('W-LISTS-03.report')).not.toBeInTheDocument();
  });

  test('a guest gets no Report button', async () => {
    stubApi(list('deniz'));
    await openList();
    expect(screen.queryByTestId('W-LISTS-03.report')).not.toBeInTheDocument();
  });
});
