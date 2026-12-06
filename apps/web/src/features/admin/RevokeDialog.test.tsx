import type { Schemas } from '@solaris/api-types';
import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { openAsAdmin } from './render.tsx';
import { adminUser, empty, failure, fakeApi, json } from './testing.ts';

const club = adminUser({ username: 'modafilm', verified: true });
const detail = (verified: boolean): Schemas['AdminUserDetail'] => ({
  user: { ...club, verified },
  suspension: null,
  verification: verified ? { account_type: 'film_club', since: '2026-11-13T10:00:00Z' } : null,
});
const DETAIL = `GET /api/admin/users/${club.id}`;
const HISTORY = `GET /api/admin/users/${club.id}/history?page=1`;
const REVOKE = `POST /api/admin/users/${club.id}/revoke-verification`;
const history = (entries: Schemas['HistoryEntry'][]) => json({ entries, page: 1, page_size: 50 });
const by = { id: 'a', name: 'bkoc', role: 'admin', deleted: false } as const;

afterEach(() => signOutLocally());

describe('the blue tick on the user page (W-ADMIN-03, W-ADMIN-07)', () => {
  test('a verified user shows the type and since when', async () => {
    fakeApi({ [DETAIL]: json(detail(true)), [HISTORY]: history([]) });

    openAsAdmin(`/admin/users/${club.id}`);

    const head = await screen.findByTestId('W-ADMIN-03');
    expect(await within(head).findByRole('definition', { name: 'Verified' })).toHaveTextContent(
      'Film club · since 13 Nov 2026',
    );
  });

  test('an unverified user has no Revoke blue tick', async () => {
    fakeApi({ [DETAIL]: json(detail(false)), [HISTORY]: history([]) });

    openAsAdmin(`/admin/users/${club.id}`);

    await screen.findByTestId('W-ADMIN-03.change-role');
    expect(screen.queryByTestId('W-ADMIN-03.revoke-blue-tick')).not.toBeInTheDocument();
  });

  test('revoking asks first, then removes the tick and reads the user again', async () => {
    const api = fakeApi({
      [DETAIL]: [json(detail(true)), json(detail(false))],
      [HISTORY]: history([]),
      [REVOKE]: empty(204),
    });

    openAsAdmin(`/admin/users/${club.id}`);
    await userEvent.click(await screen.findByTestId('W-ADMIN-03.revoke-blue-tick'));
    const dialog = await screen.findByTestId('W-ADMIN-07');
    expect(dialog).toHaveTextContent('Revoke the blue tick for @modafilm?');
    expect(dialog).toHaveTextContent('Their existing rooms stay.');
    // The reason is required: nothing is sent without one.
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-07.confirm'));
    expect(
      within(dialog).getByText('Add a reason. They see it on their status card.'),
    ).toBeVisible();
    expect(within(dialog).getByTestId('W-ADMIN-07.reason')).toHaveFocus();
    expect(api.count(REVOKE)).toBe(0);
    await userEvent.type(
      within(dialog).getByTestId('W-ADMIN-07.reason'),
      '  The club website no longer links to this account. ',
    );
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-07.confirm'));

    expect(await screen.findByTestId('W-ADMIN-07.toast')).toHaveTextContent(
      'The blue tick for @modafilm is removed.',
    );
    expect(api.bodies(REVOKE)).toEqual([
      { reason: 'The club website no longer links to this account.' },
    ]);
    expect(api.count(DETAIL)).toBe(2);
    expect(screen.queryByTestId('W-ADMIN-03.revoke-blue-tick')).not.toBeInTheDocument();
  });

  test('a tick another admin already removed (404) says so and reads the user again', async () => {
    const api = fakeApi({
      [DETAIL]: [json(detail(true)), json(detail(false))],
      [HISTORY]: history([]),
      [REVOKE]: failure(404, 'not_found'),
    });

    openAsAdmin(`/admin/users/${club.id}`);
    await userEvent.click(await screen.findByTestId('W-ADMIN-03.revoke-blue-tick'));
    await userEvent.type(await screen.findByTestId('W-ADMIN-07.reason'), 'No longer a club.');
    await userEvent.click(screen.getByTestId('W-ADMIN-07.confirm'));

    expect(await screen.findByTestId('W-ADMIN-07.error')).toHaveTextContent(
      '@modafilm no longer has a blue tick. Nothing has changed.',
    );
    expect(api.count(DETAIL)).toBe(2);
  });

  test('verification decisions are in the history', async () => {
    const entry = (kind: Schemas['HistoryKind'], reason: string | null = null) => ({
      kind,
      at: '2026-11-13T10:00:00Z',
      by,
      old_role: null,
      new_role: null,
      reason,
      ends_at: null,
      origin: null,
      account_type: 'film_club' as const,
    });
    fakeApi({
      [DETAIL]: json(detail(false)),
      [HISTORY]: history([
        entry('verification_revoked', 'The club website no longer links to this account.'),
        entry('verification_approved'),
        entry('verification_rejected', 'No link to the club.'),
      ]),
    });

    openAsAdmin(`/admin/users/${club.id}`);

    const revoked = await screen.findByTestId('W-ADMIN-03.history.verification-revoked');
    expect(revoked).toHaveTextContent('Blue tick revoked');
    expect(revoked).toHaveTextContent('Reason: The club website no longer links to this account.');
    expect(screen.getByTestId('W-ADMIN-03.history.verification-approved')).toHaveTextContent(
      'Verified as film club',
    );
    const rejected = screen.getByTestId('W-ADMIN-03.history.verification-rejected');
    expect(rejected).toHaveTextContent('Verification application rejected');
    expect(rejected).toHaveTextContent('Reason: No link to the club.');
  });
});
