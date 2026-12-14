import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { openAsAdmin } from './render.tsx';
import { failure, fakeApi, json } from './testing.ts';

const STATS = 'GET /api/admin/statistics';
const counts = {
  users: 12486,
  logged_films: 184203,
  reviews: 41377,
  rooms: 2318,
  movie_nights: 946,
  film_events: 212,
  reports: 57,
};

afterEach(() => signOutLocally());

describe('statistics (W-ADMIN-01)', () => {
  test('shows the seven counts with their labels, and links to Users', async () => {
    fakeApi({ [STATS]: json(counts) });

    openAsAdmin('/admin');

    const page = await screen.findByTestId('W-ADMIN-01');
    expect(within(page).getByRole('heading', { level: 1, name: 'Statistics' })).toBeVisible();
    const expected: [string, string, string][] = [
      ['users', 'Users', '12,486'],
      ['logged-films', 'Logged films', '184,203'],
      ['reviews', 'Reviews', '41,377'],
      ['rooms', 'Rooms', '2,318'],
      ['movie-nights', 'Movie Nights', '946'],
      ['film-events', 'Film Events', '212'],
      ['reports', 'Reports', '57'],
    ];
    for (const [key, label, value] of expected) {
      const card = await within(page).findByTestId(`W-ADMIN-01.count-${key}`);
      expect(card).toHaveTextContent(label);
      expect(card).toHaveTextContent(value);
    }
    expect(within(page).getByText('Updated just now')).toBeInTheDocument();
    expect(
      within(page).getByText(
        "Suspended users' content is counted; content removed by moderation is not.",
      ),
    ).toBeVisible();
    const users = within(page).getByRole('link', { name: /Users.*Search by username or e-mail/ });
    expect(users).toHaveAttribute('href', '/admin/users');
    // The page sets its crumbs in an effect, one render after its content (#198).
    const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
    await waitFor(() => expect(crumbs).toHaveTextContent('Admin›Statistics'));
  });

  test('an empty platform shows zeros, still readable', async () => {
    fakeApi({
      [STATS]: json({
        ...counts,
        users: 1,
        logged_films: 0,
        reviews: 0,
        rooms: 0,
        movie_nights: 0,
        film_events: 0,
        reports: 0,
      }),
    });

    openAsAdmin('/admin');

    const reviews = await screen.findByTestId('W-ADMIN-01.count-reviews');
    expect(reviews).toHaveTextContent('Reviews0');
    expect(screen.getByTestId('W-ADMIN-01.count-users')).toHaveTextContent('Users1');
  });

  test('Reload reads the counts again', async () => {
    const api = fakeApi({ [STATS]: [json(counts), json({ ...counts, reports: 58 })] });
    openAsAdmin('/admin');
    await screen.findByTestId('W-ADMIN-01.count-reports');

    await userEvent.click(screen.getByTestId('W-ADMIN-01.reload'));

    expect(await screen.findByText('58')).toBeInTheDocument();
    expect(api.count(STATS)).toBe(2);
  });

  test('a failure shows one message with Reload and no numbers', async () => {
    const api = fakeApi({ [STATS]: [failure(500, 'internal'), json(counts)] });
    openAsAdmin('/admin');

    const error = await screen.findByTestId('W-ADMIN-01.error');
    expect(within(error).getByText("Statistics couldn't be loaded")).toBeVisible();
    expect(within(error).getByText('Nothing has changed. Try again in a moment.')).toBeVisible();
    expect(screen.queryByTestId('W-ADMIN-01.count-users')).not.toBeInTheDocument();

    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    expect(await screen.findByTestId('W-ADMIN-01.count-users')).toHaveTextContent('12,486');
    expect(api.count(STATS)).toBe(2);
  });

  test('a 403 from the server shows the not-found page', async () => {
    fakeApi({ [STATS]: failure(403, 'forbidden') });

    openAsAdmin('/admin');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});
