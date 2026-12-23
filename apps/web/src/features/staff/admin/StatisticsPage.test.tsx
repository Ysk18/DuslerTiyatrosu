import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { admin, fakeApi, failure, json } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { application, STATISTICS, staffShell } from '../testing.ts';

afterEach(() => signOutLocally());

describe('W-ADMIN-01 Statistics', () => {
  test('shows the seven counts and the quick links', async () => {
    fakeApi({
      ...staffShell({ pending: [application()] }),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin() });

    const page = await screen.findByTestId('W-ADMIN-01');
    expect(within(page).getByRole('heading', { level: 1, name: 'Statistics' })).toBeInTheDocument();
    expect(await screen.findByTestId('W-ADMIN-01.count-users')).toHaveTextContent('Users12,486');
    expect(screen.getByTestId('W-ADMIN-01.count-logged-films')).toHaveTextContent('184,203');
    expect(screen.getByTestId('W-ADMIN-01.count-reviews')).toHaveTextContent('41,377');
    expect(screen.getByTestId('W-ADMIN-01.count-rooms')).toHaveTextContent('2,318');
    expect(screen.getByTestId('W-ADMIN-01.count-movie-nights')).toHaveTextContent('946');
    expect(screen.getByTestId('W-ADMIN-01.count-film-events')).toHaveTextContent('212');
    expect(screen.getByTestId('W-ADMIN-01.count-reports')).toHaveTextContent('Reports57');
    expect(page).toHaveTextContent('Updated just now');

    const verification = screen.getByTestId('W-ADMIN-01.verification-link');
    expect(verification).toHaveAttribute('href', '/admin/verification');
    expect(verification).toHaveTextContent('Pending applications, oldest first');
    expect(await within(verification).findByText('1')).toBeInTheDocument();
    expect(screen.getByTestId('W-ADMIN-01.users-link')).toHaveAttribute('href', '/admin/users');
  });

  test('the pending total from the server shows on the quick link and the nav badge (BG-STAFF-01)', async () => {
    fakeApi({
      ...staffShell({ pending: [application()], pendingTotal: 4 }),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin() });

    const verification = await screen.findByTestId('W-ADMIN-01.verification-link');
    expect(await within(verification).findByText('4')).toBeInTheDocument();
    expect(
      await screen.findByRole('link', { name: 'Verification requests, 4 pending' }),
    ).toBeInTheDocument();
  });

  test('a total of 0 next to pending applications is unknown: the page is counted', async () => {
    fakeApi({
      ...staffShell({ pending: [application(), application({ id: 'a-2' })], pendingTotal: 0 }),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin() });

    const verification = await screen.findByTestId('W-ADMIN-01.verification-link');
    expect(await within(verification).findByText('2')).toBeInTheDocument();
  });

  test('without pending applications the quick link says so', async () => {
    fakeApi({ ...staffShell(), 'GET /api/admin/statistics': json(STATISTICS) });
    renderApp('/admin', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-01.verification-link')).toHaveTextContent(
      'No pending applications',
    );
  });

  test('a platform with nothing yet shows zeros', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/admin/statistics': json({
        users: 0,
        logged_films: 0,
        reviews: 0,
        rooms: 0,
        movie_nights: 0,
        film_events: 0,
        reports: 0,
      }),
    });
    renderApp('/admin', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-01.count-users')).toHaveTextContent('0');
  });

  test('Reload reads the counts again', async () => {
    const api = fakeApi({
      ...staffShell(),
      'GET /api/admin/statistics': [json(STATISTICS), json({ ...STATISTICS, users: 12487 })],
    });
    renderApp('/admin', { as: admin() });
    await screen.findByTestId('W-ADMIN-01.count-users');

    await userEvent.click(screen.getByTestId('W-ADMIN-01.reload'));

    expect(await screen.findByText('12,487')).toBeInTheDocument();
    expect(api.count('GET /api/admin/statistics')).toBe(2);
  });

  test('a failed load says so and Reload tries again', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/admin/statistics': [failure(500, 'internal'), json(STATISTICS)],
    });
    renderApp('/admin', { as: admin() });

    const error = await screen.findByTestId('W-ADMIN-01.error');
    expect(error).toHaveTextContent("Statistics couldn't be loaded");
    expect(error).toHaveTextContent('Nothing has changed. Try again in a moment.');
    // One Reload and nothing else on the page (WST-054).
    expect(screen.getAllByRole('button', { name: 'Reload' })).toHaveLength(1);
    expect(screen.queryByTestId('W-ADMIN-01.users-link')).not.toBeInTheDocument();
    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    expect(await screen.findByTestId('W-ADMIN-01.count-users')).toBeInTheDocument();
  });

  test('a 403 (no longer an Admin) shows the not-found page', async () => {
    fakeApi({ ...staffShell(), 'GET /api/admin/statistics': failure(403, 'forbidden') });
    renderApp('/admin', { as: admin() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});
