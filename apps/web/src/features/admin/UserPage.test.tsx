import type { Schemas } from '@solaris/api-types';
import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { openAsAdmin } from './render.tsx';
import { ADMIN_ID, adminUser, failure, fakeApi, json } from './testing.ts';

type Entry = Schemas['HistoryEntry'];

const mert = adminUser({ suspension: { ends_at: '2026-11-21T10:12:00Z' } });
const detailPath = `GET /api/admin/users/${mert.id}`;
const historyPath = (page = 1) => `GET /api/admin/users/${mert.id}/history?page=${page}`;

const deniz = { id: 'd', name: 'denizfilm', role: 'moderator', deleted: false } as const;
const burak = { id: ADMIN_ID, name: 'bkoc', role: 'admin', deleted: false } as const;

const entry = (overrides: Partial<Entry>): Entry => ({
  kind: 'suspended',
  at: '2026-11-14T10:12:00Z',
  by: null,
  old_role: null,
  new_role: null,
  reason: null,
  ends_at: null,
  origin: null,
  ...overrides,
});

const MERT_HISTORY: Entry[] = [
  entry({
    at: '2026-11-14T10:12:00Z',
    by: deniz,
    reason: 'Harassment in Horror Thursdays after two warnings',
    ends_at: '2026-11-21T10:12:00Z',
    origin: 'moderation_queue',
  }),
  entry({
    kind: 'suspension_lifted',
    at: '2026-09-02T18:40:00Z',
    by: burak,
    reason: 'Appeal accepted',
  }),
  entry({
    at: '2026-08-30T09:05:00Z',
    by: { id: null, name: 'aysedemir', role: 'admin', deleted: true },
    reason: 'Spam: repeated links to a betting site',
    origin: 'admin_panel',
  }),
  entry({
    kind: 'role_changed',
    at: '2025-06-05T10:00:00Z',
    by: null,
    old_role: 'user',
    new_role: 'admin',
  }),
  entry({
    kind: 'role_changed',
    at: '2025-06-05T09:00:00Z',
    by: burak,
    old_role: 'moderator',
    new_role: 'user',
  }),
];

const page = (entries: Entry[], n = 1): Schemas['HistoryPage'] => ({
  entries,
  page: n,
  page_size: 50,
});

function suspendedDetail(): Schemas['AdminUserDetail'] {
  return {
    user: mert,
    suspension: {
      reason: 'Harassment in Horror Thursdays after two warnings',
      starts_at: '2026-11-14T10:12:00Z',
      ends_at: '2026-11-21T10:12:00Z',
      origin: 'moderation_queue',
      by: deniz,
    },
  };
}

afterEach(() => signOutLocally());

describe('the user page (W-ADMIN-03)', () => {
  test('a suspended user: header, facts, badges and the breadcrumb', async () => {
    fakeApi({ [detailPath]: json(suspendedDetail()), [historyPath()]: json(page(MERT_HISTORY)) });

    openAsAdmin(`/admin/users/${mert.id}`);

    const head = await screen.findByTestId('W-ADMIN-03');
    expect(await within(head).findByRole('heading', { level: 1, name: '@mertkaya' })).toBeVisible();
    expect(within(head).getByText('User')).toBeInTheDocument();
    expect(within(head).getByText(/^Suspended until 21 Nov( 2026)?$/)).toBeInTheDocument();
    const facts = within(head).getByRole('definition', { name: 'Status' });
    expect(facts).toHaveTextContent('Suspended until Sat 21 Nov 2026');
    expect(within(head).getByRole('definition', { name: 'E-mail' })).toHaveTextContent(
      'mert.kaya@outlook.com',
    );
    expect(within(head).getByRole('definition', { name: 'Registered' })).toHaveTextContent(
      '4 Jun 2025',
    );
    expect(within(head).getByRole('link', { name: /View cinema/ })).toHaveAttribute(
      'href',
      '/u/mertkaya',
    );
    // The page sets its crumbs in an effect, one render after its content (#198).
    const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
    await waitFor(() => expect(crumbs).toHaveTextContent('Admin›Users›@mertkaya'));
  });

  test('a verified user shows the blue tick', async () => {
    const ece = adminUser({ verified: true });
    fakeApi({
      [detailPath]: json({ user: ece, suspension: null }),
      [historyPath()]: json(page([])),
    });

    openAsAdmin(`/admin/users/${mert.id}`);

    const head = await screen.findByTestId('W-ADMIN-03');
    expect(await within(head).findByRole('img', { name: 'Verified' })).toBeInTheDocument();
    // The status badge and the Status fact.
    expect(within(head).getAllByText('Active')).toHaveLength(2);
    expect(within(head).getByRole('definition', { name: 'Status' })).toHaveTextContent('Active');
  });

  test('my own page says (you) in the breadcrumb', async () => {
    const me = adminUser({ id: ADMIN_ID, username: 'bkoc', role: 'admin' });
    fakeApi({
      [`GET /api/admin/users/${ADMIN_ID}`]: json({ user: me, suspension: null }),
      [`GET /api/admin/users/${ADMIN_ID}/history?page=1`]: json(page([])),
    });

    openAsAdmin(`/admin/users/${ADMIN_ID}`);

    await screen.findByTestId('W-ADMIN-03');
    // The page sets its crumbs in an effect, one render after its content (#198).
    const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
    await waitFor(() => expect(crumbs).toHaveTextContent('@bkoc (you)'));
  });

  test('the history lists every staff action with who, when and why, then the account', async () => {
    fakeApi({ [detailPath]: json(suspendedDetail()), [historyPath()]: json(page(MERT_HISTORY)) });

    openAsAdmin(`/admin/users/${mert.id}`);

    const history = await screen.findByRole('region', { name: 'History' });
    const items = await within(history).findAllByRole('listitem');
    expect(items).toHaveLength(6);
    expect(items[0]).toHaveTextContent('Suspended until Sat 21 Nov 2026');
    expect(items[0]).toHaveTextContent('by denizfilm · Moderator · from the moderation queue');
    expect(items[0]).toHaveTextContent('Reason: Harassment in Horror Thursdays after two warnings');
    expect(items[0]).toHaveTextContent(/14 Nov 2026 \d{2}:\d{2}/);
    expect(items[1]).toHaveTextContent('Suspension lifted');
    expect(items[1]).toHaveTextContent('by bkoc · Admin');
    expect(items[1]).toHaveTextContent('Reason: Appeal accepted');
    expect(items[2]).toHaveTextContent('Suspended until lifted');
    expect(items[2]).toHaveTextContent('by aysedemir (deleted) · Admin');
    expect(items[2]).not.toHaveTextContent('moderation queue');
    expect(items[3]).toHaveTextContent('Role changed: User → Admin');
    expect(items[3]).toHaveTextContent('by the server operator');
    expect(items[4]).toHaveTextContent('Role changed: Moderator → User');
    expect(items[5]).toHaveTextContent('Account created');
    expect(items[5]).toHaveTextContent('4 Jun 2025');
    expect(within(history).queryByRole('button', { name: 'Show older' })).not.toBeInTheDocument();
  });

  test('the history and each kind of entry carry the test ids the acceptance tests use', async () => {
    fakeApi({ [detailPath]: json(suspendedDetail()), [historyPath()]: json(page(MERT_HISTORY)) });

    openAsAdmin(`/admin/users/${mert.id}`);

    const history = await screen.findByTestId('W-ADMIN-03.history');
    expect(history).toBe(await screen.findByRole('region', { name: 'History' }));
    const items = within(history).getAllByRole('listitem');
    expect(items[0]).toHaveAttribute('data-testid', 'W-ADMIN-03.history.suspended');
    expect(items[1]).toHaveAttribute('data-testid', 'W-ADMIN-03.history.suspension-lifted');
    expect(items[3]).toHaveAttribute('data-testid', 'W-ADMIN-03.history.role-changed');
    expect(items[5]).toHaveAttribute('data-testid', 'W-ADMIN-03.history.account-created');
  });

  test('a full page of history offers Show older, which adds the next page', async () => {
    const full = Array.from({ length: 50 }, (_, i) =>
      entry({
        kind: 'role_changed',
        at: new Date(Date.UTC(2026, 10, 1, 12) - i * 3600_000).toISOString(),
        by: burak,
        old_role: 'user',
        new_role: 'moderator',
      }),
    );
    const api = fakeApi({
      [detailPath]: json({ user: mert, suspension: null }),
      [historyPath()]: json(page(full)),
      [historyPath(2)]: json(page([MERT_HISTORY[4]], 2)),
    });
    openAsAdmin(`/admin/users/${mert.id}`);
    const history = await screen.findByRole('region', { name: 'History' });
    await within(history).findAllByRole('listitem');
    expect(within(history).queryByText('Account created')).not.toBeInTheDocument();

    await userEvent.click(within(history).getByRole('button', { name: 'Show older' }));

    expect(await within(history).findByText('Account created')).toBeInTheDocument();
    expect(within(history).getAllByRole('listitem')).toHaveLength(52);
    expect(api.count(historyPath(2))).toBe(1);
  });

  test('the history page size comes from the server', async () => {
    fakeApi({
      [detailPath]: json({ user: mert, suspension: null }),
      [historyPath()]: json({ entries: MERT_HISTORY.slice(0, 2), page: 1, page_size: 2 }),
    });
    openAsAdmin(`/admin/users/${mert.id}`);

    const history = await screen.findByRole('region', { name: 'History' });
    expect(await within(history).findByRole('button', { name: 'Show older' })).toBeVisible();
    expect(within(history).queryByText('Account created')).not.toBeInTheDocument();
  });

  test.each([404, 403])('a %s shows the not-found page', async (status) => {
    fakeApi({
      [detailPath]: failure(status, status === 404 ? 'not_found' : 'forbidden'),
      [historyPath()]: failure(status, status === 404 ? 'not_found' : 'forbidden'),
    });

    openAsAdmin(`/admin/users/${mert.id}`);

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a failed load says so with Reload', async () => {
    const api = fakeApi({
      [detailPath]: [failure(500, 'internal'), json(suspendedDetail())],
      [historyPath()]: json(page(MERT_HISTORY)),
    });
    openAsAdmin(`/admin/users/${mert.id}`);

    const error = await screen.findByTestId('W-ADMIN-03.error');
    expect(within(error).getByText("This user couldn't be loaded")).toBeInTheDocument();
    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    expect(await screen.findByTestId('W-ADMIN-03')).toBeInTheDocument();
    expect(api.count(detailPath)).toBe(2);
  });
});
