import type { Schemas } from '@solaris/api-types';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { me, reply, requestedPaths, sentBody, stubApi } from './testing.ts';

// The profile parts of the film page (W-FILM-01): the Solaris average and reviews (FR-08.7) and
// "Log this film" (FR-08.1), which opens the diary's Log dialog with the film already chosen, and
// the watchlist toggle next to it (FR-08.6).

const FILM = '/api/films/666277';
const REVIEWS = `${FILM}/reviews?page=1`;
const STATE = '/api/profiles/me/films/666277';
const WATCHLIST = 'api/watchlist/666277';

const state = (on_watchlist: boolean, logged = false): Schemas['FilmStateDto'] => ({
  rating: null,
  on_watchlist,
  logged,
  viewings: logged ? 1 : 0,
  lists: [],
});

const PAST_LIVES: Schemas['FilmPageDto'] = {
  film: {
    id: 666277,
    title: 'Past Lives',
    original_title: 'Past Lives',
    release_year: 2023,
    runtime_minutes: 106,
    poster_path: null,
    genres: ['Drama'],
    directors: [],
    release_date: '2023-06-02',
    turkish_date: false,
    upcoming: false,
  },
  details: null,
};

const REVIEWS_PAGE: Schemas['FilmReviewsDto'] = {
  average_rating: 4.5,
  rating_count: 2,
  rating_distribution: [],
  reviews: [
    {
      id: 'r1',
      author_id: 'u-ece',
      username: 'ece',
      verified: false,
      text: 'Quietly devastating.',
      spoiler: false,
      watched_on: '2026-11-02',
      rating: 4.5,
      rewatch: false,
    },
  ],
  page: 1,
  has_more: false,
};

afterEach(() => signOutLocally());

function open() {
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/film/666277'] });
  render(<RouterProvider router={router} />);
  return router;
}

test('the film page shows the Solaris average and the reviews, also without TMDB details', async () => {
  stubApi({ [FILM]: PAST_LIVES, [REVIEWS]: REVIEWS_PAGE });

  open();

  const reviews = await screen.findByRole('region', { name: 'Reviews' });
  expect(await within(reviews).findByText('Quietly devastating.')).toBeInTheDocument();
  expect(within(reviews).getByText('Solaris average')).toBeInTheDocument();
  expect(within(reviews).getByText('2 ratings')).toBeInTheDocument();
});

test('a guest sees no "Log this film" and no watchlist button', async () => {
  const fetchMock = stubApi({ [FILM]: PAST_LIVES, [REVIEWS]: REVIEWS_PAGE });

  open();

  await screen.findByRole('heading', { level: 1, name: 'Past Lives' });
  expect(screen.queryByRole('button', { name: 'Log this film' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /watchlist/ })).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain(STATE);
});

test('the watchlist button shows the state and adds and removes the film (FR-08.6)', async () => {
  signIn('token');
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    [FILM]: PAST_LIVES,
    [REVIEWS]: REVIEWS_PAGE,
    [STATE]: state(false),
    [`PUT /${WATCHLIST}`]: reply(204),
    [`DELETE /${WATCHLIST}`]: reply(204),
  });
  const user = userEvent.setup();

  open();

  const button = await screen.findByRole('button', { name: 'Add to watchlist' });
  expect(button).toHaveAttribute('data-testid', 'W-FILM-01.watchlist');
  expect(button).toHaveAttribute('aria-pressed', 'false');

  await user.click(button);

  expect(await screen.findByText('Added to your watchlist')).toBeInTheDocument();
  expect(button).toHaveAttribute('aria-pressed', 'true');
  expect(button).toHaveTextContent('On your watchlist');
  expect(requestedPaths(fetchMock)).toContain(`PUT /${WATCHLIST}`);

  await user.click(button);

  expect(await screen.findByText('Removed from your watchlist')).toBeInTheDocument();
  expect(button).toHaveAttribute('aria-pressed', 'false');
  expect(requestedPaths(fetchMock)).toContain(`DELETE /${WATCHLIST}`);
});

test('a film already on the watchlist shows it, and a failed change keeps the state', async () => {
  signIn('token');
  stubApi({
    '/api/auth/me': me('deniz'),
    [FILM]: PAST_LIVES,
    [REVIEWS]: REVIEWS_PAGE,
    [STATE]: state(true),
    [`DELETE /${WATCHLIST}`]: reply(500, { error: { code: 'internal', message: 'Boom.' } }),
  });
  const user = userEvent.setup();

  open();

  const button = await screen.findByRole('button', { name: 'On your watchlist' });
  expect(button).toHaveAttribute('aria-pressed', 'true');

  await user.click(button);

  expect(await screen.findByRole('alert')).toHaveTextContent(
    "Couldn't change your watchlist. Try again.",
  );
  expect(button).toHaveAttribute('aria-pressed', 'true');
});

test('"Log this film" opens the Log dialog with the film chosen, saves it and reloads the reviews', async () => {
  signIn('token');
  const answers: Record<string, unknown> = {
    '/api/auth/me': me('deniz'),
    [FILM]: PAST_LIVES,
    [REVIEWS]: REVIEWS_PAGE,
    [STATE]: state(true),
    'POST /api/diary': reply(201, {}),
  };
  const fetchMock = stubApi(answers);
  const user = userEvent.setup();

  open();

  const button = await screen.findByRole('button', { name: 'Log this film' });
  expect(button).toHaveAttribute('data-testid', 'W-FILM-01.log-film');
  await user.click(button);
  const dialog = screen.getByRole('dialog', { name: 'Log a film' });
  expect(within(dialog).getByText('Past Lives · 2023')).toBeInTheDocument();
  // The film is chosen: no search field until the viewer asks to change it.
  expect(within(dialog).queryByRole('searchbox')).not.toBeInTheDocument();
  expect(within(dialog).queryByLabelText('Film')).not.toBeInTheDocument();

  expect(await screen.findByRole('button', { name: 'On your watchlist' })).toBeInTheDocument();
  // The server takes a logged film off the watchlist (FR-08.6).
  answers[STATE] = state(false, true);
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await screen.findByText('Logged.')).toBeInTheDocument();
  expect(screen.queryByRole('dialog', { name: 'Log a film' })).not.toBeInTheDocument();
  expect(sentBody(fetchMock, 'POST /api/diary')).toEqual({
    film_id: 666277,
    watched_on: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/),
    rating: null,
    rewatch: false,
  });
  // The average may have changed: the reviews are asked for again. The watchlist button reads
  // its state again too.
  await waitFor(() =>
    expect(requestedPaths(fetchMock).filter((path) => path === REVIEWS)).toHaveLength(2),
  );
  expect(await screen.findByRole('button', { name: 'Add to watchlist' })).toBeInTheDocument();
});

test('the Log dialog pre-selects "Rewatch" when the viewer logged the film before (UC-08.1 A2)', async () => {
  signIn('token');
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    [FILM]: PAST_LIVES,
    [REVIEWS]: REVIEWS_PAGE,
    [STATE]: state(false, true),
    'POST /api/diary': reply(201, {}),
  });
  const user = userEvent.setup();

  open();

  await user.click(await screen.findByRole('button', { name: 'Log this film' }));
  const dialog = screen.getByRole('dialog', { name: 'Log a film' });
  await waitFor(() => expect(within(dialog).getByLabelText('Rewatch')).toBeChecked());
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await screen.findByText('Logged.')).toBeInTheDocument();
  expect(sentBody(fetchMock, 'POST /api/diary')).toMatchObject({ rewatch: true });
});
