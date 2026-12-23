import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { admin, fakeApi, failure, json, moderator, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { application, itemDetail, queueItem, STATISTICS, staffShell } from './testing.ts';

afterEach(() => signOutLocally());

const FLAG_ONLY = {
  flag_only: true,
  changed_at: '2026-11-14T10:20:00Z',
  changed_by_name: 'bkoc',
};

describe('Staff area frame', () => {
  test('the admin area has the staff bar: crumbs, the logged badge and Back to Solaris', async () => {
    fakeApi({ ...staffShell(), 'GET /api/admin/statistics': json(STATISTICS) });
    renderApp('/admin', { as: admin() });

    const bar = await screen.findByTestId('C-STAFF-BAR');
    const crumbs = within(bar).getByRole('navigation', { name: 'Breadcrumb' });
    expect(crumbs).toHaveTextContent('Admin');
    await waitFor(() => expect(crumbs).toHaveTextContent('Statistics'));
    expect(bar).toHaveTextContent('Staff area · actions are logged');
    expect(within(bar).getByRole('link', { name: 'Back to Solaris' })).toHaveAttribute('href', '/');
    // The member top bar (search, bell) is not shown in the staff area.
    expect(screen.queryByTestId('W-SYSTEM-05.header')).not.toBeInTheDocument();
  });

  test('the admin sub-navigation lists Statistics, Users and the pending requests count', async () => {
    fakeApi({
      ...staffShell({ pending: [application(), application({ id: 'a-2', username: 'demo16' })] }),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin() });

    const nav = await screen.findByTestId('C-STAFF-NAV');
    expect(within(nav).getByRole('link', { name: 'Statistics' })).toHaveAttribute('href', '/admin');
    expect(within(nav).getByRole('link', { name: 'Users' })).toHaveAttribute(
      'href',
      '/admin/users',
    );
    expect(
      await within(nav).findByRole('link', { name: 'Verification requests, 2 pending' }),
    ).toHaveAttribute('href', '/admin/verification');
  });

  test('a Moderator gets the moderation sub-navigation, the decisions badge and no admin links', async () => {
    fakeApi({ ...staffShell(), 'GET /api/moderation/queue': json({ items: [], next: null }) });
    renderApp('/moderation', { as: moderator() });

    const nav = await screen.findByTestId('C-STAFF-NAV');
    expect(within(nav).getByRole('link', { name: 'Queue' })).toHaveAttribute('href', '/moderation');
    expect(within(nav).getByRole('link', { name: 'Word lists' })).toHaveAttribute(
      'href',
      '/moderation/words',
    );
    expect(within(nav).getByRole('link', { name: 'Blocked domains' })).toHaveAttribute(
      'href',
      '/moderation/domains',
    );
    expect(within(nav).getByRole('link', { name: 'Settings' })).toHaveAttribute(
      'href',
      '/moderation/settings',
    );
    expect(within(nav).queryByRole('link', { name: 'Statistics' })).not.toBeInTheDocument();
    expect(screen.getByTestId('C-STAFF-BAR')).toHaveTextContent(
      'Staff area · decisions are logged',
    );
  });

  test('flag-only mode shows its banner on every moderation page; an Admin can turn it off there', async () => {
    const api = fakeApi({
      ...staffShell({ settings: FLAG_ONLY }),
      'GET /api/moderation/words?list=tr': json({ list: 'tr', entries: [] }),
      'PUT /api/moderation/settings': json({ ...FLAG_ONLY, flag_only: false }),
    });
    renderApp('/moderation/words', { as: admin() });

    const banner = await screen.findByTestId('C-BANNER.flag-only');
    expect(banner).toHaveTextContent('Flag-only mode is on. Nothing is refused');
    expect(banner).toHaveTextContent('Turned on by bkoc');
    await userEvent.click(within(banner).getByTestId('C-BANNER.flag-only.turn-off'));

    await waitFor(() => expect(screen.queryByTestId('C-BANNER.flag-only')).not.toBeInTheDocument());
    expect(api.bodies('PUT /api/moderation/settings')).toEqual([{ flag_only: false }]);
  });

  test('a Moderator sees the flag-only banner without Turn off', async () => {
    fakeApi({
      ...staffShell({ settings: FLAG_ONLY }),
      'GET /api/moderation/queue': json({ items: [], next: null }),
    });
    renderApp('/moderation', { as: moderator() });

    expect(await screen.findByTestId('C-BANNER.flag-only')).toBeInTheDocument();
    expect(screen.queryByTestId('C-BANNER.flag-only.turn-off')).not.toBeInTheDocument();
  });

  test('a moderation page on a phone keeps the staff bar and does not need the desktop', async () => {
    fakeApi({ ...staffShell(), 'GET /api/moderation/queue': json({ items: [], next: null }) });
    renderApp('/moderation', { as: moderator(), width: 390, touch: true });

    expect(await screen.findByTestId('W-MOD-01')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Back to Solaris' })).toBeInTheDocument();
  });

  test('a guest at a staff page is sent to Log in', async () => {
    fakeApi({});
    const router = renderApp('/moderation/words');

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(new URLSearchParams(router.state.location.search).get('next')).toBe('/moderation/words');
  });

  test('a user at a staff page gets the ordinary not-found page and no staff call is made', async () => {
    const api = fakeApi(staffShell());
    renderApp('/moderation', { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(api.keys().filter((key) => key.includes('/moderation'))).toEqual([]);
  });

  test('a staff answer 403 (the role was taken away meanwhile) shows not found', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/moderation/settings': failure(403, 'forbidden'),
      'GET /api/moderation/queue': failure(403, 'forbidden'),
    });
    renderApp('/moderation', { as: moderator() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  // WST-003: the open items are counted beside Queue on every moderation page.
  test('the moderation sub-navigation counts the open items', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/moderation/words?list=tr': json({ list: 'tr', entries: [] }),
      'GET /api/moderation/queue': json({ items: [queueItem()], next: null, total: 8 }),
    });
    renderApp('/moderation/words', { as: moderator(), width: 1440 });

    const nav = await screen.findByTestId('C-STAFF-NAV');
    expect(await within(nav).findByRole('link', { name: 'Queue, 8 open' })).toHaveAttribute(
      'href',
      '/moderation',
    );
  });

  test('on the queue the count drops with a decision, without a second request', async () => {
    const item = queueItem();
    const api = fakeApi({
      ...staffShell(),
      'GET /api/moderation/queue': json({ items: [item], next: null, total: 8 }),
      [`GET /api/moderation/queue/${item.id}`]: json(itemDetail(item)),
    });
    renderApp('/moderation', { as: moderator(), width: 1440 });

    const nav = await screen.findByTestId('C-STAFF-NAV');
    await within(nav).findByRole('link', { name: 'Queue, 8 open' });
    expect(api.count('GET /api/moderation/queue')).toBe(1);
    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${item.id}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.dismiss'));

    expect(await within(nav).findByRole('link', { name: 'Queue, 7 open' })).toBeInTheDocument();
  });
});
