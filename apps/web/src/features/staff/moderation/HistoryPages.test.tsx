import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { admin, fakeApi, failure, json, moderator } from '../../../test/api.ts';
import { photo, photoIn, photoUrls } from '../../../test/photo.ts';
import { renderApp } from '../../../test/render.tsx';
import {
  adminUser,
  decision,
  itemDetail,
  LONG,
  MERT_ID,
  moderatedUser,
  queueItem,
  staffShell,
} from '../testing.ts';

afterEach(() => signOutLocally());

const DECISIONS = `GET /api/moderation/users/${MERT_ID}/decisions`;
const LIST_ID = '01900000-0000-7000-8000-0000000000e1';
const HISTORY = `GET /api/moderation/content/list/${LIST_ID}/history`;

const removal = decision({ suspended_until: '2026-11-21T10:11:00Z' });
const dismissal = decision({
  id: '01900000-0000-7000-8000-0000000000f2',
  action: 'dismiss',
  reason: null,
  details: null,
  decided_by_name: 'ayse',
  decided_at: '2026-11-03T19:40:00Z',
});

describe('W-MOD-04 User decision history', () => {
  test('lists the decisions about a user, newest first, each opening its content history', async () => {
    fakeApi({
      ...staffShell(),
      [DECISIONS]: json({
        decisions: [
          {
            decision: removal,
            target: { kind: 'list', id: LIST_ID },
            author_name: 'mertkaya',
            text: 'Films for people with taste',
          },
          {
            decision: dismissal,
            target: { kind: 'review', id: 'r-1' },
            author_name: 'mertkaya',
            text: 'A review',
          },
        ],
        next: null,
      }),
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: moderator() });

    const page = await screen.findByTestId('W-MOD-04');
    expect(within(page).getByRole('heading', { level: 1 })).toHaveTextContent('mertkaya');
    expect(page).toHaveTextContent('Decisions about their content and account, newest first');
    expect(within(page).getAllByRole('link', { name: '@mertkaya' })[0]).toHaveAttribute(
      'href',
      '/u/mertkaya',
    );
    const removed = screen.getByTestId(`W-MOD-04.decision-${removal.id}`);
    expect(removed).toHaveTextContent('List removed');
    expect(removed).toHaveTextContent('Suspended until Sat 21 Nov 2026');
    expect(removed).toHaveTextContent('deniz');
    expect(removed).toHaveTextContent('Harassment · Insults aimed at another member.');
    expect(within(removed).getByRole('link', { name: 'List removed' })).toHaveAttribute(
      'href',
      `/moderation/content/list/${LIST_ID}`,
    );
    expect(screen.getByTestId(`W-MOD-04.decision-${dismissal.id}`)).toHaveTextContent(
      'Review dismissed',
    );
  });

  test('older decisions load with Load more', async () => {
    fakeApi({
      ...staffShell(),
      [DECISIONS]: json({
        decisions: [
          {
            decision: removal,
            target: { kind: 'list', id: LIST_ID },
            author_name: 'mertkaya',
            text: 'x',
          },
        ],
        next: removal.id,
      }),
      [`${DECISIONS}?before=${removal.id}`]: json({
        decisions: [
          {
            decision: dismissal,
            target: { kind: 'review', id: 'r-1' },
            author_name: 'mertkaya',
            text: 'y',
          },
        ],
        next: null,
      }),
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: moderator() });

    await userEvent.click(await screen.findByTestId('W-MOD-04.load-more'));

    expect(await screen.findByTestId(`W-MOD-04.decision-${dismissal.id}`)).toBeInTheDocument();
  });

  test('an Admin sees the name with no decisions yet and a link to the admin user page', async () => {
    fakeApi({
      ...staffShell(),
      [DECISIONS]: json({ decisions: [], next: null }),
      [`GET /api/admin/users/${MERT_ID}`]: json({ user: adminUser() }),
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: admin() });

    expect(await screen.findByRole('heading', { level: 1, name: /mertkaya/ })).toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-04.empty')).toHaveTextContent('No decisions yet');
    expect(screen.getByRole('link', { name: 'Admin user page' })).toHaveAttribute(
      'href',
      `/admin/users/${MERT_ID}`,
    );
  });

  test('the header names the user from the decision page, with no decisions yet (BG-STAFF-07)', async () => {
    const user = moderatedUser({
      display_name: 'Mert Kaya',
      photo_version: 'p1',
      removals: 2,
      suspensions: 1,
      suspended_now: true,
    });
    const PHOTO = 'GET /api/profiles/mertkaya/photo?v=p1';
    const api = fakeApi({
      ...staffShell(),
      [DECISIONS]: json({ decisions: [], next: null, user }),
      [PHOTO]: photo,
    });
    photoUrls();
    renderApp(`/moderation/users/${MERT_ID}`, { as: moderator() });

    expect(
      await screen.findByRole('heading', { level: 1, name: 'Mert Kaya · @mertkaya' }),
    ).toBeInTheDocument();
    const card = screen.getByTestId('W-MOD-04.user');
    // WST-018: suspended now, so the cinema is hidden from staff too: a name, not a link.
    expect(within(card).getByText('Mert Kaya')).toBeInTheDocument();
    expect(within(card).queryByRole('link', { name: 'Mert Kaya' })).not.toBeInTheDocument();
    expect(card).toHaveTextContent('User');
    expect(card).toHaveTextContent(
      'Member since Jun 2025 · 2 removals · 1 suspension · suspended now',
    );
    // #484: the photo is read with the session.
    await waitFor(() => expect(photoIn(card)).toHaveAttribute('src', 'blob:photo'));
    const [{ init }] = api.calls(PHOTO);
    expect(new Headers(init.headers).get('Authorization')).toMatch(/^Bearer /);
    expect(screen.getByTestId('W-MOD-04.empty')).toHaveTextContent('No decisions yet');
    expect(screen.getByTestId('C-STAFF-BAR')).toHaveTextContent('@mertkaya');
  });

  test('a profile hidden from staff gives the username only', async () => {
    fakeApi({
      ...staffShell(),
      [DECISIONS]: json({ decisions: [], next: null, user: moderatedUser({ role: 'moderator' }) }),
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: moderator() });

    expect(await screen.findByRole('heading', { level: 1, name: '@mertkaya' })).toBeInTheDocument();
    const card = screen.getByTestId('W-MOD-04.user');
    expect(await screen.findByRole('navigation', { name: 'Breadcrumb' })).toHaveTextContent(
      /Moderation.*Users.*@mertkaya/,
    );
    expect(card).toHaveTextContent('Moderator');
    expect(card).toHaveTextContent('Member since Jun 2025');
  });

  test('an Admin with the user on the page does not read the admin user page', async () => {
    const api = fakeApi({
      ...staffShell(),
      [DECISIONS]: json({ decisions: [], next: null, user: moderatedUser() }),
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: admin() });

    await screen.findByTestId('W-MOD-04.user');
    expect(screen.getByRole('link', { name: 'Admin user page' })).toHaveAttribute(
      'href',
      `/admin/users/${MERT_ID}`,
    );
    expect(api.count(`GET /api/admin/users/${MERT_ID}`)).toBe(0);
  });

  test('the contract placeholder (empty username) falls back to the decisions and the admin page', async () => {
    const placeholder = moderatedUser({ username: '', joined_at: '1970-01-01T00:00:00Z' });
    fakeApi({
      ...staffShell(),
      [DECISIONS]: json({ decisions: [], next: null, user: placeholder }),
      [`GET /api/admin/users/${MERT_ID}`]: json({ user: adminUser() }),
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: admin() });

    expect(await screen.findByRole('heading', { level: 1, name: /mertkaya/ })).toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-04')).not.toHaveTextContent('Member since');
  });

  test.each([404, 403])('a %s shows the not-found page', async (status) => {
    fakeApi({ ...staffShell(), [DECISIONS]: failure(status, 'not_found') });
    renderApp(`/moderation/users/${MERT_ID}`, { as: moderator() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a failed load says so; Reload tries again', async () => {
    fakeApi({
      ...staffShell(),
      [DECISIONS]: [failure(500, 'internal'), json({ decisions: [], next: null })],
    });
    renderApp(`/moderation/users/${MERT_ID}`, { as: moderator() });

    await userEvent.click(
      within(await screen.findByTestId('W-MOD-04.error')).getByRole('button', { name: 'Reload' }),
    );

    expect(await screen.findByTestId('W-MOD-04.empty')).toBeInTheDocument();
  });
});

describe('W-MOD-05 Content decision history', () => {
  const first = queueItem({ id: 'i-1', opened_at: '2026-11-12T22:16:00Z' });
  const again = queueItem({
    id: 'i-2',
    opened_at: '2026-11-13T09:02:00Z',
    report_reasons: ['harassment'],
    text: 'Films for people with taste (edited)',
  });

  test('shows the content and every report, flag and decision about it', async () => {
    fakeApi({
      ...staffShell(),
      [HISTORY]: json([
        {
          item: first,
          decision: { ...dismissal, item_id: 'i-1', decided_at: '2026-11-12T23:05:00Z' },
          closed_at: '2026-11-12T23:05:00Z',
        },
        { item: again, decision: { ...removal, item_id: 'i-2' }, closed_at: removal.decided_at },
      ]),
    });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: moderator() });

    const page = await screen.findByTestId('W-MOD-05');
    expect(within(page).getByRole('heading', { level: 1 })).toHaveTextContent('List by @mertkaya');
    expect(page).toHaveTextContent('Removed · visible to staff');
    // WST-018: removed content is hidden from staff too.
    expect(within(page).queryByRole('link', { name: /Open the list/ })).not.toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-05.item-i-1')).toHaveTextContent('Reported');
    expect(screen.getByTestId(`W-MOD-05.decision-${dismissal.id}`)).toHaveTextContent('Dismissed');
    expect(screen.getByTestId(`W-MOD-05.decision-${removal.id}`)).toHaveTextContent('Removed');
    expect(screen.getByTestId(`W-MOD-05.decision-${removal.id}`)).toHaveTextContent('Item closed');
  });

  // WST-017: who reported it and when, one entry per report and per flag.
  test('every report and flag has its own entry with its time and reason', async () => {
    const report = (name: string, reason: 'harassment' | 'other', at: string) => ({
      reporter_id: `r-${name}`,
      reporter_name: name,
      reason,
      comment: null,
      created_at: at,
      text: first.text,
    });
    fakeApi({
      ...staffShell(),
      [HISTORY]: json([{ item: first, decision: null, closed_at: null }]),
      'GET /api/moderation/queue/i-1': json(
        itemDetail(first, {
          reports: [
            report('selin', 'harassment', '2026-11-12T22:20:00Z'),
            report('zeynep', 'other', '2026-11-12T22:31:00Z'),
          ],
          flags: [
            {
              reasons: ['flagged_word'],
              created_at: '2026-11-12T22:16:00Z',
              text: first.text,
              matches: [],
            },
          ],
        }),
      ),
    });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: moderator() });

    await screen.findByText('zeynep · Other');
    const entries = within(screen.getByRole('list', { name: 'History' }))
      .getAllByRole('listitem')
      .map((entry) => entry.textContent);
    expect(entries).toHaveLength(3);
    expect(entries[0]).toMatch(/12 Nov 2026|13 Nov 2026/);
    expect(entries[0]).toContain('zeynep · Other');
    expect(entries[1]).toContain('selin · Harassment');
    expect(entries[2]).toContain('Flagged by the content filter');
    expect(entries[2]).toContain('Flagged word');
  });

  test('an unknown kind or a 404 shows the not-found page', async () => {
    fakeApi({ ...staffShell(), [HISTORY]: failure(404, 'not_found') });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: moderator() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a content kind the queue does not know is not found', async () => {
    const api = fakeApi(staffShell());
    renderApp('/moderation/content/poster/x', { as: moderator() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(api.keys().some((key) => key.includes('/content/'))).toBe(false);
  });

  test('content without any history says so', async () => {
    fakeApi({ ...staffShell(), [HISTORY]: json([]) });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: moderator() });

    expect(await screen.findByTestId('W-MOD-05.empty')).toHaveTextContent('No history yet');
  });

  // SR-19: an Admin undoes a removal; Moderators cannot.
  const RESTORE = `POST /api/moderation/decisions/${removal.id}/restore`;
  const removed = () => ({
    item: again,
    decision: { ...removal, item_id: 'i-2' },
    closed_at: removal.decided_at,
  });
  const restored = {
    ...removal,
    item_id: 'i-2',
    restored_at: '2026-11-20T08:00:00Z',
    restored_by_name: 'ilker',
  };

  test('an Admin restores removed content and the history says who did', async () => {
    const api = fakeApi({
      ...staffShell(),
      [HISTORY]: [json([removed()]), json([{ ...removed(), decision: restored }])],
      [RESTORE]: json(restored),
    });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-MOD-05.restore'));

    expect(await screen.findByTestId('W-MOD-05.restored-toast')).toHaveTextContent(
      'The content was restored.',
    );
    expect(api.keys()).toContain(RESTORE);
    const entry = await screen.findByTestId(`W-MOD-05.decision-${removal.id}`);
    await within(entry).findByText(/Restored by @ilker/);
    expect(screen.getByTestId('W-MOD-05')).toHaveTextContent('Restored · visible to everyone');
    expect(screen.queryByTestId('W-MOD-05.restore')).not.toBeInTheDocument();
  });

  // WST-014: the newest removal counts, not the oldest one.
  test('content removed again after a restore is removed and can be restored', async () => {
    const again = decision({
      id: '01900000-0000-7000-8000-0000000000f9',
      decided_at: '2026-11-22T09:00:00Z',
    });
    const second = {
      ...removed(),
      item: queueItem({
        id: '01900000-0000-7000-8000-0000000000c9',
        opened_at: '2026-11-21T09:00:00Z',
      }),
      decision: again,
    };
    const api = fakeApi({
      ...staffShell(),
      [HISTORY]: json([{ ...removed(), decision: restored }, second]),
      [`POST /api/moderation/decisions/${again.id}/restore`]: json(again),
    });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-MOD-05.restore'));

    expect(api.count(`POST /api/moderation/decisions/${again.id}/restore`)).toBe(1);
  });

  test('a Moderator gets no restore button', async () => {
    fakeApi({ ...staffShell(), [HISTORY]: json([removed()]) });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: moderator() });

    await screen.findByTestId('W-MOD-05');
    expect(screen.queryByTestId('W-MOD-05.restore')).not.toBeInTheDocument();
  });

  test('a restore that fails says so and keeps the button', async () => {
    fakeApi({
      ...staffShell(),
      [HISTORY]: json([removed()]),
      [RESTORE]: failure(409, 'conflict', 'This content was restored already.'),
    });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-MOD-05.restore'));

    expect(await screen.findByTestId('W-MOD-05.restore-failed-toast')).toHaveTextContent(
      "The content wasn't restored: This content was restored already.",
    );
    expect(screen.getByTestId('W-MOD-05.restore')).toBeEnabled();
  });

  test('a long text renders', async () => {
    fakeApi({
      ...staffShell(),
      [HISTORY]: json([
        {
          item: queueItem({ text: LONG, report_reasons: ['other'] }),
          decision: null,
          closed_at: null,
        },
      ]),
    });
    renderApp(`/moderation/content/list/${LIST_ID}`, { as: moderator() });

    expect(await screen.findByTestId('W-MOD-05')).toHaveTextContent(LONG);
  });
});
