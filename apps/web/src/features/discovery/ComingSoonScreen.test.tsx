import type { Schemas } from '@solaris/api-types';
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { discoveryApi } from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const upcoming = (
  overrides: Partial<Schemas['UpcomingFilmDto']> = {},
): Schemas['UpcomingFilmDto'] => ({
  id: 9100001,
  title: 'The Lantern Keeper',
  original_title: 'The Lantern Keeper',
  genres: ['Horror'],
  poster_path: null,
  release_date: '2026-12-04',
  turkish_date: true,
  ...overrides,
});
const FILMS = [
  upcoming(),
  upcoming({
    id: 9100002,
    title: 'Paper Comets',
    genres: ['Animation'],
    release_date: '2026-12-19',
    turkish_date: false,
  }),
  upcoming({
    id: 9100003,
    title: 'Harbour of Echoes',
    genres: ['Drama'],
    release_date: '2027-01-08',
  }),
];
const page = (films = FILMS, more = false, number = 1) =>
  json({ films, page: number, has_more: more });
const GENRES = json([
  { id: 27, name: 'Horror' },
  { id: 37, name: 'Western' },
]);

function soon(routes: Parameters<typeof discoveryApi>[0] = {}) {
  return discoveryApi({
    'GET /api/genres': GENRES,
    'GET /api/releases/upcoming': page(),
    'GET /api/profiles/me/films?ids=9100001,9100002,9100003': json({
      films: [9100001, 9100002, 9100003].map((film_id) => ({
        film_id,
        on_watchlist: false,
        viewings: 0,
        watched: false,
      })),
    }),
    ...routes,
  });
}

describe('W-SOON-01 Coming soon', () => {
  test('a guest sees the films by month, with dates, a worldwide label and the attribution', async () => {
    soon();
    renderApp('/coming-soon');

    const lantern = await screen.findByTestId('W-SOON-01.film-9100001');
    expect(lantern).toHaveAttribute('href', '/film/9100001');
    expect(screen.getByRole('heading', { name: 'December 2026' })).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'January 2027' })).toBeInTheDocument();
    expect(screen.getByText('Fri 4 Dec 2026')).toBeInTheDocument();
    expect(screen.getByTestId('W-SOON-01.film-9100002.worldwide')).toHaveTextContent(
      'Worldwide date',
    );
    expect(screen.queryByTestId('W-SOON-01.film-9100001.worldwide')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-SOON-01.attribution')).toBeInTheDocument();
    expect(screen.getByText("That's everything announced so far.")).toBeInTheDocument();
  });

  test('a genre filters the list and is kept in the address', async () => {
    const calls = soon({ 'GET /api/releases/upcoming?genre=27': page([FILMS[0]]) });
    const router = renderApp('/coming-soon');

    fireEvent.click(await screen.findByTestId('W-SOON-01.genre-27'));
    await waitFor(() => expect(router.state.location.search).toBe('?genre=27'));
    expect(await screen.findByTestId('W-SOON-01.film-9100001')).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.queryByTestId('W-SOON-01.film-9100002')).not.toBeInTheDocument(),
    );
    expect(calls.count('GET /api/releases/upcoming?genre=27')).toBe(1);
    expect(screen.getByTestId('W-SOON-01.genre-27')).toHaveAttribute('aria-checked', 'true');
  });

  test('a genre with nothing coming says so and leads back to all genres', async () => {
    soon({ 'GET /api/releases/upcoming?genre=37': page([]) });
    const router = renderApp('/coming-soon?genre=37');

    const empty = await screen.findByText('No Western coming soon');
    expect(empty).toBeInTheDocument();
    expect(screen.getByText('Nothing in this genre is announced yet.')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-SOON-01.show-all'));
    await waitFor(() => expect(router.state.location.search).toBe(''));
    expect(await screen.findByTestId('W-SOON-01.film-9100002')).toBeInTheDocument();
  });

  test("a guest's bookmark leads to Log in and back", async () => {
    soon();
    const router = renderApp('/coming-soon?view=list');

    const bookmark = await screen.findByTestId('W-SOON-01.film-9100003.watchlist');
    expect(bookmark).toHaveAccessibleName('Log in to add Harbour of Echoes to your watchlist');
    fireEvent.click(bookmark);
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
    expect(router.state.location.search).toBe('?next=%2Fcoming-soon%3Fview%3Dlist');
  });

  test('a member adds a film to the watchlist and takes it off again', async () => {
    const calls = soon({
      'PUT /api/watchlist/9100003': empty(204),
      'DELETE /api/watchlist/9100003': empty(204),
    });
    renderApp('/coming-soon?view=list', { as: user() });

    const bookmark = await screen.findByTestId('W-SOON-01.film-9100003.watchlist');
    await waitFor(() => expect(bookmark).toHaveAttribute('aria-pressed', 'false'));
    expect(bookmark).toHaveAccessibleName('Add Harbour of Echoes to watchlist');
    fireEvent.click(bookmark);
    await waitFor(() => expect(bookmark).toHaveAttribute('aria-pressed', 'true'));
    expect(bookmark).not.toBeDisabled();
    expect(await screen.findByText('Added to your watchlist.')).toBeInTheDocument();
    fireEvent.click(bookmark);
    await waitFor(() => expect(bookmark).toHaveAttribute('aria-pressed', 'false'));
    expect(await screen.findByText('Removed from your watchlist.')).toBeInTheDocument();
    expect(calls.count('PUT /api/watchlist/9100003')).toBe(1);
    expect(calls.count('DELETE /api/watchlist/9100003')).toBe(1);
  });

  test('the bookmarks come from one call for the whole page (BG-PROF-09)', async () => {
    const calls = soon({
      'GET /api/profiles/me/films?ids=9100001,9100002,9100003': json({
        films: [{ film_id: 9100003, on_watchlist: true, viewings: 0, watched: false }],
      }),
    });
    renderApp('/coming-soon?view=list', { as: user() });

    const bookmark = await screen.findByTestId('W-SOON-01.film-9100003.watchlist');
    await waitFor(() => expect(bookmark).toHaveAttribute('aria-pressed', 'true'));
    expect(calls.count('GET /api/profiles/me/films?ids=9100001,9100002,9100003')).toBe(1);
  });

  test('the list view is a choice kept in the address', async () => {
    soon();
    const router = renderApp('/coming-soon');

    await screen.findByTestId('W-SOON-01.film-9100001');
    fireEvent.click(screen.getByTestId('W-SOON-01.view.list'));
    await waitFor(() => expect(router.state.location.search).toBe('?view=list'));
    expect(screen.getByRole('radio', { name: 'List' })).toHaveAttribute('aria-checked', 'true');
  });

  test('more films load at the end of the reel', async () => {
    soon({
      'GET /api/releases/upcoming': page([FILMS[0]], true),
      'GET /api/releases/upcoming?page=2': page([FILMS[2]], false, 2),
    });
    renderApp('/coming-soon');

    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    expect(await screen.findByTestId('W-SOON-01.film-9100003')).toBeInTheDocument();
    expect(screen.getByText("That's everything announced so far.")).toBeInTheDocument();
  });

  test('a failed load offers Try again', async () => {
    soon({ 'GET /api/releases/upcoming': [failure(500, 'internal'), page()] });
    renderApp('/coming-soon');

    const error = await screen.findByTestId('W-SOON-01.error');
    fireEvent.click(within(error).getByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-SOON-01.film-9100001')).toBeInTheDocument();
  });

  test('a long title without spaces wraps', async () => {
    const long = 'Supercalifragilisticexpialidociouslylongtitlewithnospaces';
    soon({ 'GET /api/releases/upcoming': page([upcoming({ title: long })]) });
    renderApp('/coming-soon', { width: 360, touch: true });

    expect(await screen.findByTestId('W-SOON-01.film-9100001')).toHaveTextContent(long);
  });
});
