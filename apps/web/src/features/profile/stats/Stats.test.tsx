import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { failure, fakeApi, json, user } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { resizeTo } from '../../../test/screen.ts';
import { cinemaRoutes, diaryPage, entry, PAST_LIVES, stats } from '../testData.ts';

afterEach(() => vi.unstubAllGlobals());

const ada = () => user();
const year = new Date().getFullYear();
const privacy = {
  'GET /api/users/me/privacy': json({
    profile: 'public',
    diary: 'public',
    reviews: 'public',
    lists: 'public',
    watchlist: 'public',
    stats: 'matches_only',
    use_ratings_for_twins: true,
  }),
};

describe('W-STATS-01 year in film', () => {
  test('my year shows the figures, the charts with tables, the genres and director links', async () => {
    fakeApi(cinemaRoutes('ada', privacy));
    renderApp('/u/ada?tab=stats', { as: ada() });
    const page = await screen.findByTestId('W-STATS-01');
    expect(within(page).getByTestId('W-STATS-01.year')).toHaveTextContent(String(year));
    expect(await within(page).findByTestId('W-STATS-01.figures')).toHaveTextContent('12');
    expect(within(page).getByTestId('W-STATS-01.figures')).toHaveTextContent('25');
    const months = within(page).getByTestId('W-STATS-01.viewings-per-month');
    expect(months).toHaveTextContent('Busiest: August, with 5 viewings.');
    await userEvent.click(within(months).getByRole('button', { name: 'View as table' }));
    expect(within(months).getByRole('table')).toHaveTextContent('August');
    expect(within(page).getByTestId('W-STATS-01.ratings')).toHaveTextContent(
      'Most often: 4 stars (6 films).',
    );
    expect(within(page).getByTestId('W-STATS-01.top-genres')).toHaveTextContent('Drama');
    expect(
      within(within(page).getByTestId('W-STATS-01.top-directors')).getByRole('link', {
        name: /Celine Song/,
      }),
    ).toHaveAttribute('href', '/person/1');
    expect(await within(page).findByText('Matches only')).toBeInTheDocument();
    expect(within(page).getByRole('link', { name: 'Change' })).toHaveAttribute(
      'href',
      '/settings/privacy',
    );
  });

  test('Share copies the link and says who can open it', async () => {
    fakeApi(cinemaRoutes('ada', privacy));
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText }, locks: undefined });
    renderApp('/u/ada?tab=stats', { as: ada() });
    await screen.findByText('Matches only');
    await userEvent.click(screen.getByTestId('W-STATS-01.share'));
    expect(await screen.findByText('Link copied. Your matches can open it.')).toBeInTheDocument();
  });

  test('the previous year is read and the next one leads back', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        ...privacy,
        [`GET /api/profiles/ada/stats?year=${year - 1}`]: json(stats({ year: year - 1, films: 3 })),
      }),
    );
    renderApp('/u/ada?tab=stats', { as: ada() });
    expect(screen.queryByTestId('W-STATS-01.next-year')).toBeNull();
    await userEvent.click(await screen.findByTestId('W-STATS-01.previous-year'));
    await waitFor(() => expect(api.count(`GET /api/profiles/ada/stats?year=${year - 1}`)).toBe(1));
    expect(await screen.findByTestId('W-STATS-01.next-year')).toBeInTheDocument();
    expect(screen.getByTestId('W-STATS-01.year')).toHaveTextContent(String(year - 1));
  });

  test('a year without films says so and points to the diary', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        ...privacy,
        [`GET /api/profiles/ada/stats?year=${year}`]: json(
          stats({
            films: 0,
            viewings: 0,
            minutes_watched: 0,
            per_month: [],
            ratings: [],
            genres: [],
            directors: [],
          }),
        ),
      }),
    );
    renderApp('/u/ada?tab=stats', { as: ada() });
    expect(await screen.findByText(`No films logged in ${year}`)).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Open your diary' })).toHaveAttribute(
      'href',
      '/u/ada?tab=diary',
    );
  });

  test('a visitor sees the year without Share or the visibility line', async () => {
    fakeApi(cinemaRoutes('deniz'));
    renderApp('/u/deniz?tab=stats', { as: ada() });
    expect(await screen.findByTestId('W-STATS-01.figures')).toBeInTheDocument();
    expect(screen.queryByTestId('W-STATS-01.share')).toBeNull();
    expect(screen.queryByText(/Visible to/)).toBeNull();
  });

  test('hidden statistics are the not-found page', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        [`GET /api/profiles/deniz/stats?year=${year}`]: failure(404, 'not_found'),
      }),
    );
    renderApp('/u/deniz?tab=stats');
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});

// BG-PROF-16 (UI-076): the year's best-rated films, missing when `top_rated` is null.
describe('W-STATS-01 highest rated this year', () => {
  test('the row shows the year’s best-rated films as posters with the rating', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        [`GET /api/profiles/deniz/stats?year=${year}`]: json(
          stats({ top_rated: [{ film: PAST_LIVES, rating: 5 }] }),
        ),
      }),
    );
    renderApp('/u/deniz?tab=stats');
    const row = await screen.findByTestId('W-STATS-01.top-rated');
    expect(
      within(row).getByRole('heading', { name: 'Highest rated this year' }),
    ).toBeInTheDocument();
    expect(within(row).getByRole('link', { name: /Past Lives/ })).toHaveAttribute(
      'href',
      `/film/${PAST_LIVES.id}`,
    );
  });

  test('without top-rated films (diary hidden, or not known) the row is missing', async () => {
    fakeApi(cinemaRoutes('deniz'));
    renderApp('/u/deniz?tab=stats');
    expect(await screen.findByTestId('W-STATS-01.figures')).toBeInTheDocument();
    expect(screen.queryByTestId('W-STATS-01.top-rated')).not.toBeInTheDocument();
  });
});

describe('W-STATS-01 (UI audit)', () => {
  const show = async (shown: Parameters<typeof stats>[0], routes = {}, width?: number) => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        ...privacy,
        [`GET /api/profiles/ada/stats?year=${year}`]: json(stats(shown)),
        ...routes,
      }),
    );
    renderApp('/u/ada?tab=stats', { as: ada(), width });
    await screen.findByTestId('W-STATS-01.figures');
    return api;
  };

  test('one film in the year: the film instead of the charts, in the singular (WPR-032)', async () => {
    await show({ films: 1, viewings: 1, minutes_watched: 124 });
    const figures = screen.getByTestId('W-STATS-01.figures');
    expect(figures).toHaveTextContent('1Film watched');
    expect(figures).toHaveTextContent('2 h 4 min');
    const film = await screen.findByTestId('W-STATS-01.one-film');
    expect(film).toHaveTextContent(`Your one film of ${year}`);
    expect(within(film).getByRole('link', { name: 'Arrival' })).toBeInTheDocument();
    expect(film).toHaveTextContent('Watched Fri 13 Nov');
    expect(screen.queryByTestId('W-STATS-01.viewings-per-month')).toBeNull();
    expect(screen.queryByTestId('W-STATS-01.top-genres')).toBeNull();
  });

  test('one film whose diary is hidden is not named (WPR-032)', async () => {
    await show(
      { films: 1, viewings: 1 },
      { [`GET /api/profiles/ada/diary?page=1&year=${year}`]: failure(404, 'not_found') },
    );
    expect(await screen.findByTestId('W-STATS-01.one-film')).toHaveTextContent(
      /^Charts need a few more films\.$/,
    );
  });

  test('the year list starts at the first entry and counts the films (WPR-033)', async () => {
    const old = `${year - 2}-05-01`;
    await show(
      {},
      {
        'GET /api/profiles/ada/diary?page=1': json({ ...diaryPage(), has_more: true, total: 3 }),
        'GET /api/profiles/ada/diary?page=3': json(diaryPage([entry({ watched_on: old })])),
        [`GET /api/profiles/ada/stats?year=${year - 1}`]: json(stats({ films: 0 })),
        [`GET /api/profiles/ada/stats?year=${year - 2}`]: json(
          stats({ year: year - 2, films: 1, viewings: 1 }),
        ),
      },
    );
    const picker = screen.getByRole('combobox', { name: 'Year' });
    await userEvent.click(picker);
    await waitFor(() =>
      expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
        `${year}12 films`,
        `${year - 1}–`,
        `${year - 2}1 film`,
      ]),
    );
    await userEvent.keyboard('{ArrowDown}{ArrowDown}{Enter}');
    expect(screen.queryByRole('listbox')).toBeNull();
    expect(screen.getByTestId('W-STATS-01.year')).toHaveTextContent(String(year - 2));
    expect(picker).toHaveFocus();
  });

  test('one film is written in the singular (WPR-042)', async () => {
    await show({ genres: [{ name: 'Drama', films: 1 }] });
    expect(screen.getByTestId('W-STATS-01.top-genres')).toHaveTextContent(/1 film$/);
    expect(screen.getByTestId('W-STATS-01.viewings-per-month')).toHaveTextContent(
      'September · 1 viewing1',
    );
  });

  test('months count films only without rewatches (WPR-047)', async () => {
    await show({ films: 14, viewings: 14 });
    expect(screen.getByRole('heading', { name: 'Films per month' })).toBeInTheDocument();
    expect(screen.getByText('Busiest: August, with 5 films.')).toBeInTheDocument();
  });

  const busy = {
    per_month: Array.from({ length: 12 }, (_, index) => ({ month: index + 1, viewings: 1086 })),
  };
  test('large counts are grouped, and short on a phone (WPR-048, WPR-049)', async () => {
    await show(busy);
    const months = () => screen.getByTestId('W-STATS-01.viewings-per-month');
    expect(months()).toHaveTextContent('with 1,086 viewings.');
    resizeTo(390);
    await waitFor(() => expect(within(months()).getAllByText('1.1k').length).toBeGreaterThan(0));
    await userEvent.click(within(months()).getByRole('button', { name: 'View as table' }));
    expect(within(months()).getByRole('table')).toHaveTextContent('1,086');
  });

  test('a visitor’s failure names the owner; Try again reads it again (WPR-043)', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        [`GET /api/profiles/deniz/stats?year=${year}`]: [failure(500, 'internal'), json(stats())],
      }),
    );
    renderApp('/u/deniz?tab=stats', { as: ada() });
    expect(await screen.findByText('Couldn’t load Deniz Aydın’s year')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-STATS-01.figures')).toBeInTheDocument();
  });

  test('loading says what it does (WPR-052)', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        ...privacy,
        [`GET /api/profiles/ada/stats?year=${year}`]: () => new Promise<Response>(() => {}),
      }),
    );
    renderApp('/u/ada?tab=stats', { as: ada() });
    expect(await screen.findByText('Counting your year…')).toBeInTheDocument();
  });
});
