import type { Schemas } from '@solaris/api-types';
import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { discoveryApi, inception, reviews, scrolledTo } from './testing.ts';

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
  poster_path: '/lantern.jpg',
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
  { id: 18, name: 'Drama' },
]);

function soon(routes: Parameters<typeof discoveryApi>[0] = {}) {
  return discoveryApi({
    'GET /api/releases/upcoming/genres': GENRES,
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

  // #486: the line under the title says the order the list has (UI-053).
  test('the line under the title describes the order', async () => {
    soon();
    renderApp('/coming-soon');

    expect(
      await screen.findByText('By month: Turkish dates first, then worldwide dates, nearest first'),
    ).toBeInTheDocument();
  });

  // User report 2026-12-24: the films without a poster yet (sent last by the API) are a group of
  // their own after every month, not a striped box among the posters.
  test('the films without a poster come last, in a group of their own', async () => {
    soon({
      'GET /api/releases/upcoming': page([
        ...FILMS,
        upcoming({ id: 9100004, title: 'No Poster Yet', poster_path: null }),
      ]),
    });
    renderApp('/coming-soon');

    await screen.findByTestId('W-SOON-01.film-9100004');
    const sections = screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent);
    expect(sections.slice(-1)).toEqual(['Posters to come']);
    const last = screen.getByRole('heading', { name: 'Posters to come' }).closest('section')!;
    expect(last).toContainElement(screen.getByTestId('W-SOON-01.film-9100004'));
    const december = screen.getByRole('heading', { name: 'December 2026' }).closest('section')!;
    expect(december).not.toContainElement(screen.getByTestId('W-SOON-01.film-9100004'));
  });

  // Review of #501: in the list view the rows show only weekday and day, and "Posters to come"
  // names no month, so its rows carry the whole date.
  test('in the list view the films without a poster show their whole date', async () => {
    soon({
      'GET /api/releases/upcoming': page([
        FILMS[0],
        upcoming({
          id: 9100004,
          title: 'Bare January',
          poster_path: null,
          release_date: '2027-01-08',
        }),
        upcoming({
          id: 9100005,
          title: 'Bare March',
          poster_path: null,
          release_date: '2027-03-08',
        }),
      ]),
    });
    renderApp('/coming-soon?view=list');

    expect(await screen.findByTestId('W-SOON-01.film-9100004.date')).toHaveTextContent(
      'Fri 8 Jan 2027',
    );
    expect(screen.getByTestId('W-SOON-01.film-9100005.date')).toHaveTextContent('Mon 8 Mar 2027');
    // A month's rows keep weekday and day only: the heading names the month.
    expect(screen.queryByTestId('W-SOON-01.film-9100001.date')).toBeNull();
  });

  // #489: a month split over two pages has no count until its last film is loaded.
  test('the last month shows its count only once it is whole', async () => {
    const january = (id: number) =>
      upcoming({ id, title: `Film ${id}`, release_date: '2027-01-20' });
    soon({
      'GET /api/releases/upcoming': page([FILMS[0], FILMS[1], FILMS[2], january(9100004)], true),
      'GET /api/releases/upcoming?page=2': page([january(9100005), january(9100006)], false, 2),
    });
    renderApp('/coming-soon');

    await screen.findByTestId('W-SOON-01.film-9100004');
    const month = (name: string) =>
      screen.getByRole('heading', { name }).closest('section') as HTMLElement;
    expect(month('December 2026')).toHaveTextContent('2 films');
    expect(month('January 2027')).not.toHaveTextContent(/\d+ films?/);

    fireEvent.click(screen.getByRole('button', { name: 'Load more' }));
    await screen.findByTestId('W-SOON-01.film-9100006');
    expect(month('December 2026')).toHaveTextContent('2 films');
    expect(month('January 2027')).toHaveTextContent('4 films');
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

  // #409: only the genres that have films, not every genre of the catalogue.
  test('only the genres with upcoming films are offered', async () => {
    const calls = soon({
      'GET /api/genres': json([
        { id: 27, name: 'Horror' },
        { id: 37, name: 'Western' },
      ]),
    });
    renderApp('/coming-soon');

    expect(await screen.findByTestId('W-SOON-01.genre-27')).toHaveTextContent('Horror');
    expect(screen.getByTestId('W-SOON-01.genre-18')).toHaveTextContent('Drama');
    expect(screen.queryByTestId('W-SOON-01.genre-37')).not.toBeInTheDocument();
    expect(calls.count('GET /api/genres')).toBe(0);
  });

  test('a genre with nothing coming says so and leads back to all genres', async () => {
    soon({ 'GET /api/releases/upcoming?genre=37': page([]) });
    const router = renderApp('/coming-soon?genre=37');

    // An old link: the genre is not offered any more, so its name is not known.
    expect(await screen.findByText('No films coming soon')).toBeInTheDocument();
    expect(screen.getByText('Nothing in this genre is announced yet.')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-SOON-01.show-all'));
    await waitFor(() => expect(router.state.location.search).toBe(''));
    expect(await screen.findByTestId('W-SOON-01.film-9100002')).toBeInTheDocument();
  });

  test("a guest's bookmark asks to log in and stays on the page (WDI-033)", async () => {
    soon();
    const router = renderApp('/coming-soon?view=list');

    const bookmark = await screen.findByTestId('W-SOON-01.film-9100003.watchlist');
    expect(bookmark).toHaveAccessibleName('Log in to add Harbour of Echoes to your watchlist');
    fireEvent.click(bookmark);
    expect(await screen.findByRole('dialog', { name: 'Log in to save films' })).toBeInTheDocument();
    expect(screen.getByTestId('W-SYSTEM-05.guest-prompt.log-in')).toHaveAttribute(
      'href',
      '/login?next=%2Fcoming-soon%3Fview%3Dlist',
    );
    expect(router.state.location.pathname).toBe('/coming-soon');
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
    bookmark.focus();
    fireEvent.click(bookmark);
    // Never disabled by its own press: a browser takes the focus from a disabled button (WDI-020).
    expect(bookmark).not.toBeDisabled();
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

    const more = await screen.findByRole('button', { name: 'Load more' });
    more.focus();
    fireEvent.click(more);
    const film = await screen.findByTestId('W-SOON-01.film-9100003');
    await waitFor(() => expect(film).toHaveFocus());
    expect(screen.getByText("That's everything announced so far.")).toBeInTheDocument();
  });

  // #408
  test('Back from a film shows the same films at the same place, without asking again', async () => {
    const calls = soon({
      'GET /api/releases/upcoming': page([FILMS[0]], true),
      'GET /api/releases/upcoming?page=2': page([FILMS[2]], false, 2),
      'GET /api/films/9100003': json(inception({ id: 9100003, title: 'Harbour of Echoes' })),
      'GET /api/films/9100003/reviews': json(reviews()),
    });
    const scroll = scrolledTo();
    const router = renderApp('/coming-soon');
    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    const last = await screen.findByTestId('W-SOON-01.film-9100003');
    scroll.at(1200);

    fireEvent.click(last);
    await waitFor(() => expect(screen.queryByTestId('W-SOON-01')).not.toBeInTheDocument());
    expect(scroll.y()).toBe(0);
    await act(() => router.navigate(-1));

    // At once: no skeleton, and the genre row that sits above the films is there too.
    expect(screen.getByTestId('W-SOON-01.film-9100001')).toBeInTheDocument();
    expect(screen.getByTestId('W-SOON-01.film-9100003')).toBeInTheDocument();
    expect(screen.getByTestId('W-SOON-01.genre-27')).toBeInTheDocument();
    expect(scroll.y()).toBe(1200);
    expect(calls.count('GET /api/releases/upcoming')).toBe(1);
    expect(calls.count('GET /api/releases/upcoming?page=2')).toBe(1);
  });

  test('opened again from a link, it starts at its top with fresh films', async () => {
    const calls = soon();
    const scroll = scrolledTo();
    const router = renderApp('/coming-soon');
    await screen.findByTestId('W-SOON-01.film-9100001');
    scroll.at(900);

    await act(() => router.navigate('/search'));
    await act(() => router.navigate('/coming-soon'));

    expect(await screen.findByTestId('W-SOON-01.film-9100001')).toBeInTheDocument();
    expect(scroll.y()).toBe(0);
    expect(calls.count('GET /api/releases/upcoming')).toBe(2);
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
