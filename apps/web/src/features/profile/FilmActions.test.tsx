import type { Schemas } from '@solaris/api-types';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { primaryAction, secondaryAction } from './filmActionStyles.ts';
import { card, me, reply, requestedPaths, sentBody, stubApi } from './testing.ts';

// Rate and Add to list on the film page, and the viewer's own film card (W-FILM-01, W-LISTS-01).

const FILM = '/api/films/666277';
const REVIEWS = `${FILM}/reviews?page=1`;
const STATE = '/api/profiles/me/films/666277';
const RATING = '/api/ratings/666277';
const LISTS = '/api/profiles/deniz/lists?page=1';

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
  },
  details: null,
};

const NO_REVIEWS: Schemas['FilmReviewsDto'] = {
  average_rating: null,
  rating_count: 0,
  reviews: [],
  page: 1,
  has_more: false,
};

const list = (id: string, title: string, film_count: number): Schemas['ListSummaryDto'] => ({
  id,
  title,
  description: null,
  film_count,
  preview: [card(1, 'Dune')],
});

const filmState = (change: Partial<Schemas['FilmStateDto']> = {}): Schemas['FilmStateDto'] => ({
  rating: null,
  on_watchlist: false,
  logged: false,
  ...change,
});

function answers(more: Record<string, unknown> = {}) {
  return {
    [FILM]: PAST_LIVES,
    [`${FILM}?country=TR`]: PAST_LIVES,
    [REVIEWS]: NO_REVIEWS,
    [STATE]: filmState(),
    [LISTS]: {
      lists: [list('l1', 'Rainy Sunday', 14), list('l2', 'Slow cinema', 1)],
      page: 1,
      has_more: false,
    } satisfies Schemas['ListsPageDto'],
    ...more,
  };
}

beforeEach(() => signOutLocally());
afterEach(() => signOutLocally());

function open() {
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/film/666277'] });
  render(<RouterProvider router={router} />);
}

/** Opens the stars behind Rate (W-FILM-01). */
async function openStars(user: ReturnType<typeof userEvent.setup>) {
  await user.click(await screen.findByTestId('W-FILM-01.rate'));
  return screen.getByRole('group', { name: 'Your rating' });
}

test('a rating is saved at once, shown as the current one, and the average loads again', async () => {
  signIn('token', me('deniz'));
  const fetchMock = stubApi(answers({ [`PUT ${RATING}`]: reply(204) }));
  const user = userEvent.setup();
  open();

  expect(await screen.findByTestId('W-FILM-01.rate')).toHaveAttribute('aria-expanded', 'false');
  expect(screen.queryByRole('group', { name: 'Your rating' })).not.toBeInTheDocument();
  const rating = await openStars(user);
  expect(screen.getByTestId('W-FILM-01.rate')).toHaveAttribute('aria-expanded', 'true');
  expect(within(rating).queryByRole('button', { name: 'Remove rating' })).not.toBeInTheDocument();
  await user.click(within(rating).getByRole('radio', { name: '4.5 stars' }));

  expect(await screen.findByText('Rated 4.5 stars')).toBeInTheDocument();
  expect(sentBody(fetchMock, `PUT ${RATING}`)).toEqual({ stars: 4.5 });
  expect(within(rating).getByRole('radio', { name: '4.5 stars' })).toBeChecked();
  const mine = screen.getByRole('region', { name: 'Your film' });
  expect(within(mine).getByLabelText('4.5 stars')).toBeInTheDocument();
  expect(
    within(mine).getByText('Each diary entry keeps the rating you gave that time.'),
  ).toBeInTheDocument();
  await waitFor(() =>
    expect(requestedPaths(fetchMock).filter((path) => path === REVIEWS)).toHaveLength(2),
  );
});

test('a rating can be removed', async () => {
  signIn('token', me('deniz'));
  const fetchMock = stubApi(
    answers({ [STATE]: filmState({ rating: 3 }), [`DELETE ${RATING}`]: reply(204) }),
  );
  const user = userEvent.setup();
  open();

  expect(await screen.findByRole('button', { name: 'Rate, now 3 stars' })).toBeInTheDocument();
  await openStars(user);
  expect(screen.getByRole('radio', { name: '3 stars' })).toBeChecked();
  await user.click(screen.getByRole('button', { name: 'Remove rating' }));

  expect(await screen.findByText('Rating removed')).toBeInTheDocument();
  expect(screen.getByRole('radio', { name: '3 stars' })).not.toBeChecked();
  expect(requestedPaths(fetchMock)).toContain(`DELETE ${RATING}`);
});

test('a rating that cannot be saved goes back and says so', async () => {
  signIn('token', me('deniz'));
  stubApi(
    answers({
      [STATE]: filmState({ rating: 3 }),
      [`PUT ${RATING}`]: reply(500, { error: { code: 'internal', message: 'Boom.' } }),
    }),
  );
  const user = userEvent.setup();
  open();

  await openStars(user);
  await user.click(screen.getByRole('radio', { name: '5 stars' }));

  expect(await screen.findByRole('alert')).toHaveTextContent(
    "Couldn't save your rating. Try again.",
  );
  expect(screen.getByRole('radio', { name: '3 stars' })).toBeChecked();
});

test('W-LISTS-01: the dialog names the film and lists mine as checkboxes with their counts', async () => {
  signIn('token', me('deniz'));
  stubApi(answers());
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));
  const dialog = screen.getByRole('dialog', { name: 'Add to list' });
  expect(dialog).toHaveAttribute('data-testid', 'W-LISTS-01');
  // F10: the film header row, then the lists as a group of checkboxes.
  expect(within(dialog).getByTestId('W-LISTS-01.film')).toHaveTextContent('Past Lives 2023');
  const lists = within(dialog).getByRole('group', { name: 'Your lists' });
  const rainy = await within(lists).findByRole('checkbox', { name: 'Rainy Sunday' });
  expect(rainy).not.toBeChecked();
  expect(rainy).toHaveAccessibleDescription('14 films');
  expect(within(lists).getByRole('checkbox', { name: 'Slow cinema' })).toHaveAccessibleDescription(
    '1 film',
  );
  expect(within(dialog).getByRole('button', { name: 'New list' })).toBeInTheDocument();
  expect(within(dialog).getByRole('button', { name: 'Done' })).toHaveAttribute(
    'data-testid',
    'W-LISTS-01.done',
  ); // F10 also has the round close button.
  await user.click(within(dialog).getByRole('button', { name: 'Close' }));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('W-LISTS-01: a tick adds the film at once and an untick takes it off, with a toast (FR-07.7)', async () => {
  signIn('token', me('deniz'));
  const fetchMock = stubApi(
    answers({
      'POST /api/lists/l1/films': reply(204),
      'DELETE /api/lists/l1/films/666277': reply(204),
    }),
  );
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));
  const rainy = await screen.findByRole('checkbox', { name: 'Rainy Sunday' });
  await user.click(rainy);

  expect(await screen.findByText('Added to Rainy Sunday')).toBeInTheDocument();
  expect(sentBody(fetchMock, 'POST /api/lists/l1/films')).toEqual({ film_id: 666277 });
  expect(rainy).toBeChecked();
  expect(rainy).toHaveAccessibleDescription('15 films');
  await user.click(rainy);

  expect(await screen.findByText('Removed from Rainy Sunday')).toBeInTheDocument();
  expect(rainy).not.toBeChecked();
  expect(rainy).toHaveAccessibleDescription('14 films');
});

test('a list whose first films show this one starts ticked', async () => {
  signIn('token', me('deniz'));
  stubApi(
    answers({
      [LISTS]: {
        lists: [
          {
            ...list('l1', 'Rainy Sunday', 2),
            preview: [card(1, 'Dune'), card(666277, 'Past Lives')],
          },
          list('l2', 'Slow cinema', 1),
        ],
        page: 1,
        has_more: false,
      } satisfies Schemas['ListsPageDto'],
    }),
  );
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));

  expect(await screen.findByRole('checkbox', { name: 'Rainy Sunday' })).toBeChecked();
  expect(screen.getByRole('checkbox', { name: 'Slow cinema' })).not.toBeChecked();
});

test('a film already on the list ends up ticked, not as an error', async () => {
  signIn('token', me('deniz'));
  stubApi(
    answers({
      'POST /api/lists/l1/films': reply(409, {
        error: { code: 'conflict', message: 'this film is already on the list' },
      }),
    }),
  );
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));
  const rainy = await screen.findByRole('checkbox', { name: 'Rainy Sunday' });
  await user.click(rainy);

  expect(await screen.findByText('Added to Rainy Sunday')).toBeInTheDocument();
  expect(rainy).toBeChecked();
  // It was there already: the count stays.
  expect(rainy).toHaveAccessibleDescription('14 films');
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

test('a failed tick says so and leaves the box as it was', async () => {
  signIn('token', me('deniz'));
  stubApi(
    answers({
      'POST /api/lists/l1/films': reply(500, { error: { code: 'internal', message: 'Boom.' } }),
    }),
  );
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));
  const rainy = await screen.findByRole('checkbox', { name: 'Rainy Sunday' });
  await user.click(rainy);

  expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't add the film. Try again.");
  expect(rainy).not.toBeChecked();
});

test('New list opens a field inline, and Create makes the list with the film on it', async () => {
  signIn('token', me('deniz'));
  const fetchMock = stubApi(
    answers({
      'POST /api/lists': reply(201, { id: 'l3' } satisfies Schemas['CreatedList']),
      'POST /api/lists/l3/films': reply(204),
    }),
  );
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));
  const dialog = screen.getByRole('dialog', { name: 'Add to list' });
  await user.click(within(dialog).getByRole('button', { name: 'New list' }));
  const field = within(dialog).getByRole('textbox', { name: 'New list' });
  expect(field).toHaveFocus();
  expect(within(dialog).getByRole('button', { name: 'Create' })).toBeDisabled();
  await user.type(field, 'Best of 2026');
  await user.click(within(dialog).getByRole('button', { name: 'Create' }));

  expect(await screen.findByText('Added to Best of 2026')).toBeInTheDocument();
  expect(sentBody(fetchMock, 'POST /api/lists')).toEqual({
    title: 'Best of 2026',
    description: null,
  });
  expect(sentBody(fetchMock, 'POST /api/lists/l3/films')).toEqual({ film_id: 666277 });
  // The field closes back into the New list row.
  expect(within(dialog).getByRole('button', { name: 'New list' })).toBeInTheDocument();
});

test('a list that was made without the film is not made twice', async () => {
  signIn('token', me('deniz'));
  const replies: Record<string, unknown> = answers({
    'POST /api/lists': reply(201, { id: 'l3' }),
    'POST /api/lists/l3/films': reply(500, { error: { code: 'internal', message: 'Boom.' } }),
  });
  const fetchMock = stubApi(replies);
  const user = userEvent.setup();
  open();

  await user.click(await screen.findByRole('button', { name: 'Add to list' }));
  await user.click(screen.getByRole('button', { name: 'New list' }));
  await user.type(screen.getByRole('textbox', { name: 'New list' }), 'Best of 2026');
  replies[LISTS] = { lists: [list('l3', 'Best of 2026', 0)], page: 1, has_more: false };
  await user.click(screen.getByRole('button', { name: 'Create' }));
  expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't add the film. Try again.");
  replies['POST /api/lists/l3/films'] = reply(204);
  const made = await screen.findByRole('checkbox', { name: 'Best of 2026' });
  expect(made).not.toBeChecked();
  await user.click(made);

  expect(await screen.findByText('Added to Best of 2026')).toBeInTheDocument();
  expect(requestedPaths(fetchMock).filter((path) => path === 'POST /api/lists')).toHaveLength(1);
});

test('who logged the film is not told to log it, and finds the diary', async () => {
  signIn('token', me('deniz'));
  stubApi(answers({ [STATE]: filmState({ logged: true, rating: 4 }) }));
  open();

  const mine = await screen.findByRole('region', { name: 'Your film' });
  expect(within(mine).getByText('You logged this film.')).toBeInTheDocument();
  expect(within(mine).getByRole('link', { name: 'Open your diary' })).toHaveAttribute(
    'href',
    '/u/deniz?tab=diary',
  );
  expect(
    await screen.findByText('Write the first one from your entry in the diary.'),
  ).toBeInTheDocument();
  expect(screen.queryByText('Log the film and write the first one.')).not.toBeInTheDocument();
});

test('a guest is asked to log in to write a review, and nothing personal is asked for', async () => {
  const fetchMock = stubApi(answers());
  open();

  expect(
    await screen.findByRole('link', { name: 'Log in to write the first one' }),
  ).toHaveAttribute('href', '/login?next=%2Ffilm%2F666277');
  expect(screen.queryByRole('group', { name: 'Your rating' })).not.toBeInTheDocument();
  expect(screen.queryByRole('region', { name: 'Your film' })).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain(STATE);
});

test.each([
  ['Log this film', 'Log in to log'],
  ['Rate', 'Log in to rate'],
  ['Add to watchlist', 'Log in to save films'],
  ['Add to list', 'Log in to save films'],
])('a guest who presses "%s" is asked to log in (W-FILM-01)', async (action, title) => {
  stubApi(answers());
  const user = userEvent.setup();
  open();

  const button = await screen.findByRole('button', { name: action });
  await user.click(button);
  const prompt = screen.getByRole('dialog', { name: title });
  expect(
    within(prompt).getByText('Create a free account to log films, rate them and keep a watchlist.'),
  ).toBeInTheDocument();
  expect(within(prompt).getByRole('link', { name: 'Log in' })).toHaveAttribute(
    'href',
    '/login?next=%2Ffilm%2F666277',
  );
  expect(within(prompt).getByRole('link', { name: 'Create account' })).toHaveAttribute(
    'href',
    '/register',
  );
  await user.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(button).toHaveFocus();
});

const upcoming = (change: Partial<Schemas['UpcomingReleaseDto']> = {}): Schemas['FilmPageDto'] => ({
  ...PAST_LIVES,
  upcoming: { release_date: '2027-01-30', turkish_date: true, released: false, ...change },
});

test('a film that is not out has its date and the watchlist, but no log or rating', async () => {
  signIn('token', me('deniz'));
  stubApi(answers({ [`${FILM}?country=TR`]: upcoming() }));
  open();

  expect(await screen.findByTestId('W-FILM-01.release')).toHaveTextContent(
    'Releases in Turkey on Sat 30 Jan 2027',
  );
  const watchlist = await screen.findByTestId('W-FILM-01.watchlist');
  expect(watchlist).toHaveClass(...primaryAction.split(' '));
  expect(screen.getByTestId('W-FILM-01.add-to-list')).toBeInTheDocument();
  expect(screen.queryByTestId('W-FILM-01.log-film')).not.toBeInTheDocument();
  expect(screen.queryByTestId('W-FILM-01.rate')).not.toBeInTheDocument();
  expect(await screen.findByText('Reviews can be written once it is out.')).toBeInTheDocument();
});

test('a guest is not offered to log or rate a film that is not out', async () => {
  stubApi({
    ...answers({ [FILM]: upcoming({ turkish_date: false }) }),
    'POST /api/auth/refresh': reply(401),
  });
  open();

  expect(await screen.findByTestId('W-FILM-01.release')).toHaveTextContent(
    'Releases on Sat 30 Jan 2027 · worldwide date',
  );
  expect(await screen.findByTestId('W-FILM-01.watchlist')).toBeInTheDocument();
  expect(screen.getByTestId('W-FILM-01.add-to-list')).toBeInTheDocument();
  expect(screen.queryByTestId('W-FILM-01.log-film')).not.toBeInTheDocument();
  expect(screen.queryByTestId('W-FILM-01.rate')).not.toBeInTheDocument();
  expect(await screen.findByText('Reviews can be written once it is out.')).toBeInTheDocument();
  expect(screen.queryByText('Log in to write the first one')).not.toBeInTheDocument();
});

test('a film that is out abroad can be logged before it comes to Turkey', async () => {
  signIn('token', me('deniz'));
  stubApi(answers({ [`${FILM}?country=TR`]: upcoming({ released: true }) }));
  open();

  expect(await screen.findByTestId('W-FILM-01.release')).toBeInTheDocument();
  expect(await screen.findByTestId('W-FILM-01.rate')).toBeInTheDocument();
  expect(screen.getByTestId('W-FILM-01.log-film')).toBeInTheDocument();
});

test('the actions are one row of short labels, as in the frame (W-FILM-01.desktop)', async () => {
  signIn('token', me('deniz'));
  stubApi(answers());
  open();

  const actions = (await screen.findByTestId('W-FILM-01.rate')).parentElement;
  expect(
    within(actions as HTMLElement)
      .getAllByRole('button')
      .map((button) => button.textContent),
  ).toEqual(['Log', 'Rate', 'Watchlist', 'Add to list']);
});

test('Log stays the only filled button when the film is on the watchlist', async () => {
  signIn('token', me('deniz'));
  stubApi(answers({ [STATE]: filmState({ on_watchlist: true }) }));
  open();

  const watchlist = await screen.findByRole('button', { name: 'On your watchlist' });
  expect(watchlist).toHaveAttribute('aria-pressed', 'true');
  expect(watchlist).toHaveClass(...secondaryAction.split(' '));
  expect(screen.getByTestId('W-FILM-01.log-film')).toHaveClass(...primaryAction.split(' '));
});
