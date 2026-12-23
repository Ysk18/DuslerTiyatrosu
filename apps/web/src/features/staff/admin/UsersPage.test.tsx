import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { admin, fakeApi, failure, json } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { adminUser, LONG, MERT_ID, staffShell, userPage } from '../testing.ts';

afterEach(() => signOutLocally());

const LIST = '/api/admin/users?page=1&per_page=25';

const ADA = adminUser({
  id: '01900000-0000-7000-8000-000000000003',
  username: 'ada',
  email: 'ada@solaris.test',
  verified: true,
});
const DENIZ = adminUser({
  id: '01900000-0000-7000-8000-000000000006',
  username: 'deniz',
  email: 'deniz@solaris.test',
  role: 'moderator',
  suspension: { ends_at: '2026-11-21T10:00:00Z' },
});

describe('W-ADMIN-02 Users', () => {
  test('lists users with e-mail, role, blue tick, status and registration date', async () => {
    fakeApi({ ...staffShell(), [`GET ${LIST}`]: json(userPage([ADA, DENIZ], { total: 2 })) });
    renderApp('/admin/users', { as: admin() });

    const row = await screen.findByTestId('W-ADMIN-02.row-ada');
    expect(row).toHaveTextContent('ada@solaris.test');
    expect(row).toHaveTextContent('User');
    expect(row).toHaveTextContent('Verified');
    expect(row).toHaveTextContent('Active');
    expect(row).toHaveTextContent('12 Mar 2026');
    expect(within(row).getByRole('link', { name: '@ada' })).toHaveAttribute(
      'href',
      '/admin/users/01900000-0000-7000-8000-000000000003',
    );
    const deniz = screen.getByTestId('W-ADMIN-02.row-deniz');
    expect(deniz).toHaveTextContent('Moderator');
    expect(deniz).toHaveTextContent('Not verified');
    expect(deniz).toHaveTextContent(/Suspended until 21 Nov/);
    expect(screen.getByTestId('W-ADMIN-02.count')).toHaveTextContent('2 users');
  });

  test('the own row says (you); a row opens the user page', async () => {
    const me = adminUser({
      id: '0190e6c0-0000-7000-8000-0000000000b0',
      username: 'bkoc',
      role: 'admin',
    });
    fakeApi({ ...staffShell(), [`GET ${LIST}`]: json(userPage([me, ADA])) });
    const router = renderApp('/admin/users', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-02.row-bkoc')).toHaveTextContent('(you)');
    await userEvent.click(screen.getByTestId('W-ADMIN-02.row-ada'));

    expect(router.state.location.pathname).toBe(
      '/admin/users/01900000-0000-7000-8000-000000000003',
    );
  });

  test('the username link is not a second tab stop in a row', async () => {
    fakeApi({ ...staffShell(), [`GET ${LIST}`]: json(userPage([ADA])) });
    renderApp('/admin/users', { as: admin() });

    const row = await screen.findByTestId('W-ADMIN-02.row-ada');
    expect(within(row).getByRole('link', { name: '@ada' })).toHaveAttribute('tabindex', '-1');
  });

  test('search goes into the address and asks the API', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: json(userPage([ADA, DENIZ])),
      'GET /api/admin/users?q=ada&page=1&per_page=25': json(userPage([ADA])),
    });
    const router = renderApp('/admin/users', { as: admin() });
    await screen.findByTestId('W-ADMIN-02.row-deniz');

    await userEvent.type(screen.getByTestId('W-ADMIN-02.search'), 'ada{Enter}');

    await waitFor(() => expect(router.state.location.search).toBe('?q=ada'));
    await waitFor(() =>
      expect(screen.queryByTestId('W-ADMIN-02.row-deniz')).not.toBeInTheDocument(),
    );
    expect(api.count('GET /api/admin/users?q=ada&page=1&per_page=25')).toBe(1);
  });

  // RR-006: the debounced search must not remount the field (focus and typing were lost).
  test('typing on after the list follows a pause keeps the focus and the text', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: json(userPage([ADA, DENIZ])),
      'GET /api/admin/users?q=dem&page=1&per_page=25': json(userPage([DENIZ])),
      'GET /api/admin/users?q=demo2&page=1&per_page=25': json(userPage([])),
    });
    const router = renderApp('/admin/users', { as: admin() });
    await screen.findByTestId('W-ADMIN-02.row-deniz');

    const field = screen.getByTestId('W-ADMIN-02.search');
    await userEvent.type(field, 'dem');
    await waitFor(() => expect(router.state.location.search).toBe('?q=dem'));
    await userEvent.type(screen.getByTestId('W-ADMIN-02.search'), 'o2');
    expect(screen.getByTestId('W-ADMIN-02.search')).toBe(field);
    expect(field).toHaveFocus();
    expect(field).toHaveValue('demo2');
  });

  // RR-018: the magnifier sits in its own space left of the text.
  test('the search text starts after the magnifier', async () => {
    fakeApi({ ...staffShell(), [`GET ${LIST}`]: json(userPage([ADA])) });
    renderApp('/admin/users', { as: admin() });
    expect(await screen.findByTestId('W-ADMIN-02.search')).toHaveClass('pl-10');
  });

  test('a search without results offers Clear search', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/admin/users?q=kemal%40&page=1&per_page=25': json(userPage([], { total: 0 })),
      [`GET ${LIST}`]: json(userPage([ADA])),
    });
    const router = renderApp('/admin/users?q=kemal%40', { as: admin() });

    const empty = await screen.findByTestId('W-ADMIN-02.empty');
    expect(empty).toHaveTextContent('No users match "kemal@"');
    expect(empty).toHaveTextContent(
      'Check the spelling, or search by the full username or e-mail.',
    );
    await userEvent.click(within(empty).getByRole('button', { name: 'Clear search' }));

    await waitFor(() => expect(router.state.location.search).toBe(''));
    expect(await screen.findByTestId('W-ADMIN-02.row-ada')).toBeInTheDocument();
  });

  test('filters without results offer Clear filters, also next to a search', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/admin/users?q=zz&status=suspended&page=1&per_page=25': json(
        userPage([], { total: 0 }),
      ),
      'GET /api/admin/users?status=suspended&page=1&per_page=25': json(userPage([], { total: 0 })),
    });
    const router = renderApp('/admin/users?q=zz&status=suspended', { as: admin() });

    const empty = await screen.findByTestId('W-ADMIN-02.empty');
    expect(within(empty).getByRole('button', { name: 'Clear search' })).toBeInTheDocument();
    await userEvent.click(within(empty).getByRole('button', { name: 'Clear filters' }));

    await waitFor(() => expect(router.state.location.search).toBe('?q=zz'));
  });

  test('the Status filter narrows the list', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: json(userPage([ADA, DENIZ])),
      'GET /api/admin/users?status=suspended&page=1&per_page=25': json(userPage([DENIZ])),
    });
    const router = renderApp('/admin/users', { as: admin() });
    await screen.findByTestId('W-ADMIN-02.row-ada');

    await userEvent.click(screen.getByTestId('W-ADMIN-02.status'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Suspended' }));

    await waitFor(() => expect(router.state.location.search).toBe('?status=suspended'));
    expect(screen.getByTestId('W-ADMIN-02.status')).toHaveTextContent('Status: Suspended');
  });

  // RR-073: the toolbar's Clear filters is a rose underlined link (W-ADMIN-02.1600-filtered).
  test('the toolbar Clear filters is drawn as a link', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/admin/users?status=suspended&page=1&per_page=25': json(userPage([DENIZ])),
    });
    renderApp('/admin/users?status=suspended', { as: admin(), width: 1600 });

    const clear = await screen.findByRole('button', { name: 'Clear filters' });
    expect(clear).toHaveClass('text-accent-text', 'underline');
  });

  test('a page past the end offers the first page', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/admin/users?page=9&per_page=25': json(userPage([], { total: 30, page: 9 })),
    });
    renderApp('/admin/users?page=9', { as: admin() });

    const empty = await screen.findByTestId('W-ADMIN-02.empty');
    expect(empty).toHaveTextContent('This page is past the end of the list');
    expect(within(empty).getByRole('button', { name: 'First page' })).toBeInTheDocument();
  });

  test('the pager shows the range and goes to the next page', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: json(userPage([ADA], { total: 60 })),
      'GET /api/admin/users?page=2&per_page=25': json(userPage([DENIZ], { total: 60, page: 2 })),
    });
    const router = renderApp('/admin/users', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-02.range')).toHaveTextContent('1–25 of 60');
    await userEvent.click(screen.getByRole('button', { name: 'Next page' }));

    await waitFor(() => expect(router.state.location.search).toBe('?page=2'));
    expect(await screen.findByTestId('W-ADMIN-02.row-deniz')).toBeInTheDocument();
  });

  test('sorting by registration date puts the oldest first', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: json(userPage([ADA])),
      'GET /api/admin/users?sort=oldest&page=1&per_page=25': json(userPage([DENIZ])),
    });
    const router = renderApp('/admin/users', { as: admin() });
    await screen.findByTestId('W-ADMIN-02.row-ada');

    await userEvent.click(screen.getByRole('button', { name: /Registered/ }));

    await waitFor(() => expect(router.state.location.search).toBe('?sort=oldest'));
  });

  test('a failed load says so; Reload tries again', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: [failure(500, 'internal'), json(userPage([ADA]))],
    });
    renderApp('/admin/users', { as: admin() });

    const error = await screen.findByTestId('W-ADMIN-02.error');
    expect(error).toHaveTextContent("Users couldn't be loaded");
    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    expect(await screen.findByTestId('W-ADMIN-02.row-ada')).toBeInTheDocument();
  });

  test('a 403 shows the not-found page', async () => {
    fakeApi({ ...staffShell(), [`GET ${LIST}`]: failure(403, 'forbidden') });
    renderApp('/admin/users', { as: admin() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a long username and e-mail keep their full text as a title', async () => {
    const long = adminUser({ id: MERT_ID, username: LONG, email: `${LONG}@example.com` });
    fakeApi({ ...staffShell(), [`GET ${LIST}`]: json(userPage([long])) });
    renderApp('/admin/users', { as: admin() });

    const row = await screen.findByTestId(`W-ADMIN-02.row-${LONG}`);
    expect(within(row).getByTitle(`${LONG}@example.com`)).toBeInTheDocument();
  });

  // WST-055, WST-061: the footer is part of the table's box, also while it loads.
  test('while users load the footer is there; arrows that lead nowhere are disabled', async () => {
    let answer!: (response: Response) => void;
    fakeApi({
      ...staffShell(),
      [`GET ${LIST}`]: () => new Promise<Response>((resolve) => (answer = resolve)),
    });
    renderApp('/admin/users', { as: admin() });
    expect(await screen.findByTestId('W-ADMIN-02.range')).toHaveTextContent('Loading…');
    expect(screen.getByTestId('W-ADMIN-02.per-page')).toBeInTheDocument();

    answer(Response.json(userPage([ADA])));
    await waitFor(() =>
      expect(screen.getByTestId('W-ADMIN-02.range')).toHaveTextContent('1–1 of 1'),
    );
    expect(screen.getByRole('button', { name: 'Previous page' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Next page' })).toBeDisabled();
    expect(screen.getByTestId('W-ADMIN-02.row-ada')).toHaveTextContent('@ada');
  });
});
