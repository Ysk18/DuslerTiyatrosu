import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { failure, fakeApi, json, user } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { cinemaRoutes, PAST_LIVES, stats } from '../testData.ts';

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
    expect(months).toHaveTextContent('Busiest: August, with 5 films.');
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
