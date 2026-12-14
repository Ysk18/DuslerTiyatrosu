import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { openAsAdmin } from './render.tsx';
import { ADMIN_ID, adminUser, failure, fakeApi, json, userPage } from './testing.ts';

const LIST = 'GET /api/admin/users?page=1&per_page=25';

const mert = adminUser({ suspension: { ends_at: '2026-11-21T10:12:00Z' } });
const ece = adminUser({
  id: '0190e6c0-0000-7000-8000-0000000000c2',
  username: 'ecewatches',
  email: 'ece.yilmaz@itu.edu.tr',
  verified: true,
  registered_at: '2025-03-12T12:00:00Z',
});
const spam = adminUser({
  id: '0190e6c0-0000-7000-8000-0000000000c3',
  username: 'spamreels24',
  email: 'promo4423@mailbox.io',
  suspension: { ends_at: null },
});
const me = adminUser({
  id: ADMIN_ID,
  username: 'bkoc',
  email: 'burak.koc@solaris.app',
  role: 'admin',
});
const deniz = adminUser({
  id: '0190e6c0-0000-7000-8000-0000000000c4',
  username: 'denizfilm',
  role: 'moderator',
});

afterEach(() => signOutLocally());

function row(username: string) {
  return screen.getByTestId(`W-ADMIN-02.row-${username}`);
}

describe('the user list (W-ADMIN-02)', () => {
  test('lists users with role, blue tick, status and registration date', async () => {
    fakeApi({ [LIST]: json(userPage([ece, mert, spam, me, deniz], { total: 12486 })) });

    openAsAdmin('/admin/users');

    expect(await screen.findByTestId('W-ADMIN-02')).toBeInTheDocument();
    await screen.findByTestId('W-ADMIN-02.row-ecewatches');
    expect(screen.getByRole('heading', { level: 1, name: 'Users' })).toBeInTheDocument();
    expect(screen.getByText('12,486 USERS')).toBeInTheDocument();
    expect(screen.getByText('1–25 of 12,486')).toBeInTheDocument();

    expect(within(row('ecewatches')).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
    expect(within(row('ecewatches')).getByText('ece.yilmaz@itu.edu.tr')).toBeInTheDocument();
    expect(within(row('ecewatches')).getByText('12 Mar 2025')).toBeInTheDocument();
    expect(within(row('ecewatches')).getByText('Active')).toBeInTheDocument();
    expect(within(row('mertkaya')).getByText('Not verified')).toBeInTheDocument();
    expect(
      within(row('mertkaya')).getByText(/^Suspended until 21 Nov( 2026)?$/),
    ).toBeInTheDocument();
    expect(within(row('spamreels24')).getByText('Suspended indefinitely')).toBeInTheDocument();
    expect(within(row('bkoc')).getByText('Admin')).toBeInTheDocument();
    expect(within(row('bkoc')).getByText('(YOU)')).toBeInTheDocument();
    expect(within(row('denizfilm')).getByText('Moderator')).toBeInTheDocument();
    expect(within(row('mertkaya')).getByRole('link', { name: '@mertkaya' })).toHaveAttribute(
      'href',
      `/admin/users/${mert.id}`,
    );
    expect(screen.getByRole('columnheader', { name: /Registered/ })).toHaveAttribute(
      'aria-sort',
      'descending',
    );
  });

  test('shows skeleton rows while loading', async () => {
    fakeApi({ [LIST]: () => new Promise<Response>(() => {}) });

    openAsAdmin('/admin/users');

    expect(await screen.findByTestId('W-ADMIN-02.loading')).toBeInTheDocument();
    expect(screen.getByText('Loading…')).toBeInTheDocument();
  });

  test('searches by username or e-mail on Enter, and Clear search goes back', async () => {
    const api = fakeApi({
      [LIST]: json(userPage([ece, mert])),
      'GET /api/admin/users?q=kemal%40&page=1&per_page=25': json(userPage([])),
    });
    const router = openAsAdmin('/admin/users');
    await screen.findByTestId('W-ADMIN-02.row-mertkaya');

    await userEvent.type(
      screen.getByRole('searchbox', { name: 'Search username or e-mail' }),
      'kemal@{Enter}',
    );

    const empty = await screen.findByTestId('W-ADMIN-02.empty');
    expect(within(empty).getByText('No users match "kemal@"')).toBeInTheDocument();
    expect(
      within(empty).getByText('Check the spelling, or search by the full username or e-mail.'),
    ).toBeInTheDocument();
    expect(screen.getByText('0 USERS')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?q=kemal%40');

    await userEvent.click(within(empty).getByRole('button', { name: 'Clear search' }));

    await screen.findByTestId('W-ADMIN-02.row-mertkaya');
    expect(router.state.location.search).toBe('');
    expect(api.count(LIST)).toBe(2);
  });

  test('filters by role, blue tick and status, and Clear filters resets them', async () => {
    const api = fakeApi({
      [LIST]: json(userPage([ece, mert, spam])),
      'GET /api/admin/users?status=suspended&page=1&per_page=25': json(
        userPage([mert, spam], { total: 38 }),
      ),
      'GET /api/admin/users?role=user&status=suspended&page=1&per_page=25': json(
        userPage([mert, spam]),
      ),
      'GET /api/admin/users?role=user&verified=false&status=suspended&page=1&per_page=25': json(
        userPage([mert]),
      ),
    });
    const router = openAsAdmin('/admin/users');
    await screen.findByTestId('W-ADMIN-02.row-ecewatches');

    await userEvent.selectOptions(screen.getByTestId('W-ADMIN-02.status'), 'Suspended');
    await waitFor(() => expect(screen.queryByTestId('W-ADMIN-02.row-ecewatches')).toBeNull());
    expect(await screen.findByText('38 USERS')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?status=suspended');

    await userEvent.selectOptions(screen.getByTestId('W-ADMIN-02.role'), 'User');
    await userEvent.selectOptions(screen.getByTestId('W-ADMIN-02.verified'), 'Not verified');
    await waitFor(() => expect(screen.queryByTestId('W-ADMIN-02.row-spamreels24')).toBeNull());

    await userEvent.click(screen.getByRole('button', { name: 'Clear filters' }));
    await screen.findByTestId('W-ADMIN-02.row-ecewatches');
    expect(router.state.location.search).toBe('');
    expect(screen.queryByRole('button', { name: 'Clear filters' })).not.toBeInTheDocument();
    expect(api.count(LIST)).toBe(2);
  });

  test('sorts by registration date: newest first, oldest after a click', async () => {
    fakeApi({
      [LIST]: json(userPage([mert, ece])),
      'GET /api/admin/users?sort=oldest&page=1&per_page=25': json(userPage([ece, mert])),
    });
    const router = openAsAdmin('/admin/users');
    await screen.findByTestId('W-ADMIN-02.row-mertkaya');

    await userEvent.click(screen.getByTestId('W-ADMIN-02.sort-registered'));

    await waitFor(() =>
      expect(screen.getByRole('columnheader', { name: /Registered/ })).toHaveAttribute(
        'aria-sort',
        'ascending',
      ),
    );
    expect(router.state.location.search).toBe('?sort=oldest');
  });

  test('pages through the list and changes the page size', async () => {
    const api = fakeApi({
      [LIST]: json(userPage([mert], { total: 60 })),
      'GET /api/admin/users?page=2&per_page=25': json(userPage([ece], { page: 2, total: 60 })),
      'GET /api/admin/users?page=1&per_page=50': json(
        userPage([mert], { per_page: 50, total: 60 }),
      ),
    });
    const router = openAsAdmin('/admin/users');
    await screen.findByTestId('W-ADMIN-02.row-mertkaya');
    expect(screen.getByRole('button', { name: 'Previous page' })).toBeDisabled();

    await userEvent.click(screen.getByRole('button', { name: 'Next page' }));

    await screen.findByTestId('W-ADMIN-02.row-ecewatches');
    expect(screen.getByText('26–50 of 60')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?page=2');

    await userEvent.selectOptions(screen.getByTestId('W-ADMIN-02.per-page'), '50');

    await screen.findByText('1–50 of 60');
    expect(router.state.location.search).toBe('?per_page=50');
    expect(screen.getByRole('button', { name: 'Next page' })).toBeEnabled();
    expect(api.count('GET /api/admin/users?page=1&per_page=50')).toBe(1);
  });

  test('a page past the end of the list offers the first page and keeps the pager', async () => {
    fakeApi({
      'GET /api/admin/users?page=50&per_page=25': json(userPage([], { page: 50, total: 60 })),
      [LIST]: json(userPage([mert], { total: 60 })),
    });
    const router = openAsAdmin('/admin/users?page=50');

    const empty = await screen.findByTestId('W-ADMIN-02.empty');
    expect(within(empty).getByText('This page is past the end of the list')).toBeVisible();
    expect(screen.getByRole('button', { name: 'Previous page' })).toBeEnabled();
    await userEvent.click(within(empty).getByRole('button', { name: 'First page' }));

    await screen.findByTestId('W-ADMIN-02.row-mertkaya');
    expect(router.state.location.search).toBe('');
  });

  test('drops address values the API would refuse instead of failing', async () => {
    const api = fakeApi({ [LIST]: json(userPage([mert])) });

    openAsAdmin('/admin/users?page=0&role=boss&per_page=7&verified=maybe&sort=up&status=x');

    await screen.findByTestId('W-ADMIN-02.row-mertkaya');
    expect(api.count(LIST)).toBe(1);
  });

  test('a failed load says so with Reload, and Reload tries again', async () => {
    const api = fakeApi({
      [LIST]: [failure(500, 'internal'), json(userPage([mert]))],
    });
    openAsAdmin('/admin/users');

    const error = await screen.findByTestId('W-ADMIN-02.error');
    expect(within(error).getByText("Users couldn't be loaded")).toBeInTheDocument();
    expect(
      within(error).getByText('Nothing has changed. Try again in a moment.'),
    ).toBeInTheDocument();

    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    await screen.findByTestId('W-ADMIN-02.row-mertkaya');
    expect(api.count(LIST)).toBe(2);
  });

  test('a 403 from the server shows the not-found page', async () => {
    fakeApi({ [LIST]: failure(403, 'forbidden') });

    openAsAdmin('/admin/users');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('arrow keys move between rows and Enter opens the user', async () => {
    fakeApi({
      [LIST]: json(userPage([ece, mert])),
      [`GET /api/admin/users/${mert.id}`]: json({ user: mert, suspension: null }),
      [`GET /api/admin/users/${mert.id}/history?page=1`]: json({
        entries: [],
        page: 1,
        page_size: 50,
      }),
    });
    const router = openAsAdmin('/admin/users');
    await screen.findByTestId('W-ADMIN-02.row-ecewatches');

    row('ecewatches').focus();
    await userEvent.keyboard('{ArrowDown}');
    expect(row('mertkaya')).toHaveFocus();
    await userEvent.keyboard('{ArrowUp}');
    expect(row('ecewatches')).toHaveFocus();
    await userEvent.keyboard('{ArrowDown}{Enter}');

    await waitFor(() => expect(router.state.location.pathname).toBe(`/admin/users/${mert.id}`));
  });

  test('/ moves the focus to the search', async () => {
    fakeApi({ [LIST]: json(userPage([ece])) });
    openAsAdmin('/admin/users');
    await screen.findByTestId('W-ADMIN-02.row-ecewatches');

    await userEvent.keyboard('/');

    expect(screen.getByRole('searchbox', { name: 'Search username or e-mail' })).toHaveFocus();
  });
});
