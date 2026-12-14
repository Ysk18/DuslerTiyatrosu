import type { Schemas } from '@solaris/api-types';
import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { openAsAdmin } from './render.tsx';
import { ADMIN_ID, adminUser, empty, failure, fakeApi, json } from './testing.ts';

const NOW = new Date('2026-11-14T10:12:00Z');

const zeynep = adminUser({
  id: '0190e6c0-0000-7000-8000-0000000000d1',
  username: 'zeyneparslan',
  registered_at: '2026-09-22T12:00:00Z',
});
const at = (user: Schemas['AdminUser']) => `/api/admin/users/${user.id}`;
const noHistory = { entries: [], page: 1, page_size: 50 };

function routes(
  user: Schemas['AdminUser'],
  details: Schemas['AdminUserDetail'][],
  extra: Parameters<typeof fakeApi>[0] = {},
) {
  return fakeApi({
    [`GET ${at(user)}`]: details.map((detail) => json(detail)),
    [`GET ${at(user)}/history?page=1`]: json(noHistory),
    ...extra,
  });
}

const suspended = (
  user: Schemas['AdminUser'],
  ends: string | null,
): Schemas['AdminUserDetail'] => ({
  user: { ...user, suspension: { ends_at: ends } },
  suspension: {
    reason: 'Harassment in Horror Thursdays after two warnings',
    starts_at: '2026-11-14T08:00:00Z',
    ends_at: ends,
    origin: 'moderation_queue',
    by: { id: 'd', name: 'denizfilm', role: 'moderator', deleted: false },
  },
});

async function openUser(user: Schemas['AdminUser']) {
  openAsAdmin(`/admin/users/${user.id}`);
  return screen.findByTestId('W-ADMIN-03');
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(NOW);
});

afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
});

describe('change role (W-ADMIN-04)', () => {
  test('the confirm names the result, is disabled on the current role, and sends the role', async () => {
    const api = routes(
      zeynep,
      [
        { user: zeynep, suspension: null },
        { user: { ...zeynep, role: 'moderator' }, suspension: null },
      ],
      { [`PUT ${at(zeynep)}/role`]: empty(204) },
    );
    const head = await openUser(zeynep);

    await userEvent.click(within(head).getByRole('button', { name: 'Change role' }));

    const dialog = screen.getByRole('dialog', { name: 'Change role for @zeyneparslan' });
    expect(within(dialog).getByText('The new role applies from their next request.')).toBeVisible();
    expect(within(dialog).getByRole('radio', { name: /^User/ })).toBeChecked();
    expect(within(dialog).getByText('CURRENT')).toBeInTheDocument();
    expect(within(dialog).getByTestId('W-ADMIN-04.confirm')).toBeDisabled();

    await userEvent.click(within(dialog).getByRole('radio', { name: /^Moderator/ }));
    expect(within(dialog).getByRole('button', { name: 'Make Moderator' })).toBeEnabled();
    await userEvent.click(within(dialog).getByRole('button', { name: 'Make Moderator' }));

    const done = await screen.findByTestId('W-ADMIN-04.role-changed');
    expect(done).toHaveTextContent(
      '@zeyneparslan is now a Moderator. It applies from their next request.',
    );
    expect(api.bodies(`PUT ${at(zeynep)}/role`)).toEqual([{ role: 'moderator' }]);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    await waitFor(() => expect(api.count(`GET ${at(zeynep)}`)).toBe(2));
  });

  test('the inline result has no Undo (decisions are final), and says "an Admin"', async () => {
    routes(
      zeynep,
      [
        { user: zeynep, suspension: null },
        { user: { ...zeynep, role: 'admin' }, suspension: null },
      ],
      { [`PUT ${at(zeynep)}/role`]: empty(204) },
    );
    const head = await openUser(zeynep);
    await userEvent.click(within(head).getByRole('button', { name: 'Change role' }));
    await userEvent.click(screen.getByRole('radio', { name: /^Admin/ }));
    await userEvent.click(screen.getByRole('button', { name: 'Make Admin' }));

    const done = await screen.findByTestId('W-ADMIN-04.role-changed');
    expect(done).toHaveTextContent(
      '@zeyneparslan is now an Admin. It applies from their next request.',
    );
    expect(within(done).queryByRole('button')).not.toBeInTheDocument();
  });

  test('the dialog opens with the focus on the current role', async () => {
    const deniz = adminUser({ ...zeynep, role: 'moderator' });
    routes(deniz, [{ user: deniz, suspension: null }]);
    const head = await openUser(deniz);

    await userEvent.click(within(head).getByRole('button', { name: 'Change role' }));

    expect(screen.getByRole('radio', { name: /^Moderator/ })).toHaveFocus();
  });

  test('a 409 says to lift the suspension first and keeps the dialog', async () => {
    const mert = adminUser();
    const api = routes(mert, [suspended(mert, null)], {
      [`PUT ${at(mert)}/role`]: failure(
        409,
        'conflict',
        'the user is suspended: lift the suspension first',
      ),
    });
    const head = await openUser(mert);
    await userEvent.click(within(head).getByRole('button', { name: 'Change role' }));
    await userEvent.click(screen.getByRole('radio', { name: /^Admin/ }));
    await userEvent.click(screen.getByRole('button', { name: 'Make Admin' }));

    expect(await screen.findByTestId('W-ADMIN-04.error')).toHaveTextContent(
      '@mertkaya is suspended. Lift the suspension before making them staff.',
    );
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    // The page reads the user again, so it shows what changed.
    await waitFor(() => expect(api.count(`GET ${at(mert)}`)).toBe(2));
  });

  test('a 429 says how long to wait', async () => {
    routes(zeynep, [{ user: zeynep, suspension: null }], {
      [`PUT ${at(zeynep)}/role`]: failure(429, 'rate_limited', 'slow down', {
        'Retry-After': '1500',
      }),
    });
    const head = await openUser(zeynep);
    await userEvent.click(within(head).getByRole('button', { name: 'Change role' }));
    await userEvent.click(screen.getByRole('radio', { name: /^Moderator/ }));
    await userEvent.click(screen.getByRole('button', { name: 'Make Moderator' }));

    expect(await screen.findByTestId('W-ADMIN-04.error')).toHaveTextContent(
      'Too many changes in the last hour. Try again in 25 min.',
    );
  });
});

describe('suspend (W-ADMIN-05)', () => {
  async function openSuspend() {
    const head = await openUser(zeynep);
    await userEvent.click(within(head).getByRole('button', { name: 'Suspend' }));
    return screen.getByRole('dialog', { name: 'Suspend @zeyneparslan?' });
  }

  test("each duration's test id is on its visible label (the radio itself is screen-reader only)", async () => {
    routes(zeynep, [{ user: zeynep, suspension: null }]);
    const dialog = await openSuspend();

    for (const [id, name] of [
      ['1-day', '1 day'],
      ['7-days', '7 days'],
      ['30-days', '30 days'],
      ['custom-date', 'Custom date'],
      ['until-lifted', 'Until lifted'],
    ]) {
      const label = within(dialog).getByTestId(`W-ADMIN-05.duration-${id}`);
      expect(label.tagName).toBe('LABEL');
      expect(label).toContainElement(within(dialog).getByRole('radio', { name }));
    }

    await userEvent.click(within(dialog).getByTestId('W-ADMIN-05.duration-until-lifted'));

    expect(within(dialog).getByRole('radio', { name: 'Until lifted' })).toBeChecked();
  });

  test('7 days by default: shows the end, what happens, and suspends with a toast', async () => {
    const api = routes(
      zeynep,
      [{ user: zeynep, suspension: null }, suspended(zeynep, '2026-11-21T10:12:00Z')],
      { [`POST ${at(zeynep)}/suspension`]: empty(204) },
    );
    const dialog = await openSuspend();

    expect(within(dialog).getByRole('radio', { name: '7 days' })).toBeChecked();
    expect(
      within(dialog).getByText(/^Ends Sat 21 Nov 2026, \d{2}:12 \(your time zone\)$/),
    ).toBeVisible();
    expect(within(dialog).getByText('WHAT HAPPENS')).toBeInTheDocument();
    expect(
      within(dialog).getByText('Their open connections close (chat and live updates).'),
    ).toBeInTheDocument();

    await userEvent.click(within(dialog).getByRole('button', { name: 'Spam' }));
    expect(within(dialog).getByRole('button', { name: 'Spam' })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    const reason = within(dialog).getByRole('textbox', { name: 'Reason · required' });
    expect(reason).toHaveValue('Spam: ');
    await userEvent.type(reason, 'Posting the same betting link in 6 rooms in one hour.');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));

    expect(await screen.findByTestId('W-ADMIN-05.toast')).toHaveTextContent(
      '@zeyneparslan is suspended until Sat 21 Nov 2026.',
    );
    expect(api.bodies(`POST ${at(zeynep)}/suspension`)).toEqual([
      {
        reason: 'Spam: Posting the same betting link in 6 rooms in one hour.',
        ends_at: '2026-11-21T10:12:00.000Z',
      },
    ]);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    await waitFor(() => expect(api.count(`GET ${at(zeynep)}`)).toBe(2));
  });

  test('another chip replaces the first one and keeps the text', async () => {
    routes(zeynep, [{ user: zeynep, suspension: null }]);
    const dialog = await openSuspend();
    const reason = within(dialog).getByRole('textbox', { name: 'Reason · required' });

    await userEvent.click(within(dialog).getByRole('button', { name: 'Spam' }));
    await userEvent.type(reason, 'links');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Harassment' }));

    expect(reason).toHaveValue('Harassment: links');
    expect(within(dialog).getByRole('button', { name: 'Spam' })).toHaveAttribute(
      'aria-pressed',
      'false',
    );
  });

  test('without a reason nothing is sent and the field says why', async () => {
    const api = routes(zeynep, [{ user: zeynep, suspension: null }]);
    const dialog = await openSuspend();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Until lifted' }));
    expect(
      within(dialog).getByText('No end date. It lasts until an admin lifts it.'),
    ).toBeVisible();
    await userEvent.type(within(dialog).getByRole('textbox', { name: 'Reason · required' }), '   ');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));

    const reason = within(dialog).getByRole('textbox', { name: 'Reason · required' });
    expect(reason).toHaveFocus();
    expect(reason).toHaveAttribute('aria-invalid', 'true');
    expect(reason).toHaveAccessibleDescription(
      'Add a reason. The user sees it on the suspended screen.',
    );
    expect(api.count(`POST ${at(zeynep)}/suspension`)).toBe(0);
  });

  test('Until lifted sends no end, and the toast says so', async () => {
    const api = routes(zeynep, [{ user: zeynep, suspension: null }, suspended(zeynep, null)], {
      [`POST ${at(zeynep)}/suspension`]: empty(204),
    });
    const dialog = await openSuspend();
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Until lifted' }));
    await userEvent.type(
      within(dialog).getByRole('textbox', { name: 'Reason · required' }),
      'Spam bot.',
    );
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));

    expect(await screen.findByTestId('W-ADMIN-05.toast')).toHaveTextContent(
      '@zeyneparslan is suspended until an admin lifts it.',
    );
    expect(api.bodies(`POST ${at(zeynep)}/suspension`)).toEqual([
      { reason: 'Spam bot.', ends_at: null },
    ]);
  });

  test('a custom date ends at 23:59 that day, and a past date is refused', async () => {
    const api = routes(zeynep, [{ user: zeynep, suspension: null }], {
      [`POST ${at(zeynep)}/suspension`]: empty(204),
    });
    const dialog = await openSuspend();
    await userEvent.type(
      within(dialog).getByRole('textbox', { name: 'Reason · required' }),
      'Insults.',
    );
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Custom date' }));
    const date = within(dialog).getByLabelText('End date');

    await userEvent.type(date, '2026-11-01');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));
    expect(date).toHaveAccessibleDescription('Choose a date in the future.');
    expect(date).toHaveFocus();
    expect(api.count(`POST ${at(zeynep)}/suspension`)).toBe(0);

    await userEvent.clear(date);
    await userEvent.type(date, '2027-01-05');
    expect(within(dialog).getByText('Ends Tue 5 Jan 2027, 23:59 (your time zone)')).toBeVisible();
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));

    await screen.findByTestId('W-ADMIN-05.toast');
    expect(api.bodies(`POST ${at(zeynep)}/suspension`)).toEqual([
      { reason: 'Insults.', ends_at: new Date(2027, 0, 5, 23, 59).toISOString() },
    ]);
  });

  test('a failure keeps everything filled in and offers Try again', async () => {
    const api = routes(zeynep, [{ user: zeynep, suspension: null }], {
      [`POST ${at(zeynep)}/suspension`]: [failure(500, 'internal'), empty(204)],
    });
    const dialog = await openSuspend();
    const reason = within(dialog).getByRole('textbox', { name: 'Reason · required' });
    await userEvent.type(reason, 'Spam.');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));

    expect(await within(dialog).findByTestId('W-ADMIN-05.error')).toHaveTextContent(
      "The suspension wasn't saved. Nothing has changed. Try again.",
    );
    expect(reason).toHaveValue('Spam.');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Try again' }));

    await screen.findByTestId('W-ADMIN-05.toast');
    expect(api.count(`POST ${at(zeynep)}/suspension`)).toBe(2);
  });

  test('a 409 says the user is already suspended, and the page catches up', async () => {
    const api = routes(zeynep, [{ user: zeynep, suspension: null }, suspended(zeynep, null)], {
      [`POST ${at(zeynep)}/suspension`]: failure(409, 'conflict'),
    });
    const dialog = await openSuspend();
    await userEvent.type(
      within(dialog).getByRole('textbox', { name: 'Reason · required' }),
      'Spam.',
    );
    await userEvent.click(within(dialog).getByRole('button', { name: 'Suspend user' }));

    expect(await within(dialog).findByTestId('W-ADMIN-05.error')).toHaveTextContent(
      '@zeyneparslan is already suspended. Nothing has changed.',
    );
    await waitFor(() => expect(api.count(`GET ${at(zeynep)}`)).toBe(2));
    await userEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(
      await within(screen.getByTestId('W-ADMIN-03')).findByRole('button', {
        name: 'Lift suspension',
      }),
    ).toBeInTheDocument();
  });

  test('the dialog opens with the focus on the reason, and past days cannot be picked', async () => {
    routes(zeynep, [{ user: zeynep, suspension: null }]);
    const dialog = await openSuspend();

    expect(within(dialog).getByRole('textbox', { name: 'Reason · required' })).toHaveFocus();
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Custom date' }));
    const local = new Date(NOW);
    const today = `${local.getFullYear()}-${String(local.getMonth() + 1).padStart(2, '0')}-${String(local.getDate()).padStart(2, '0')}`;
    expect(within(dialog).getByLabelText('End date')).toHaveAttribute('min', today);
  });

  test('a Moderator cannot be suspended here until their role is User', async () => {
    const deniz = adminUser({ ...zeynep, username: 'denizfilm', role: 'moderator' });
    routes(deniz, [{ user: deniz, suspension: null }]);
    const head = await openUser(deniz);

    const suspend = within(head).getByRole('button', { name: 'Suspend' });
    expect(suspend).toHaveAttribute('aria-disabled', 'true');
    expect(suspend).toHaveAccessibleDescription(
      'Change their role to User before suspending them.',
    );
    await userEvent.click(suspend);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
});

describe('lift (W-ADMIN-06)', () => {
  const mert = adminUser();

  test('shows the current suspension, needs a reason, and lifts with a toast', async () => {
    const api = routes(
      mert,
      [suspended(mert, '2026-11-21T10:12:00Z'), { user: mert, suspension: null }],
      {
        [`DELETE ${at(mert)}/suspension`]: empty(204),
      },
    );
    const head = await openUser(mert);
    expect(within(head).queryByRole('button', { name: 'Suspend' })).not.toBeInTheDocument();

    await userEvent.click(within(head).getByRole('button', { name: 'Lift suspension' }));

    const dialog = screen.getByRole('dialog', { name: 'Lift the suspension for @mertkaya?' });
    expect(
      within(dialog).getByText(
        'They can use Solaris again from their next request, and their profile, reviews and messages become visible again.',
      ),
    ).toBeVisible();
    expect(within(dialog).getByText('CURRENT SUSPENSION')).toBeInTheDocument();
    expect(
      within(dialog).getByText('Until Sat 21 Nov 2026 · by denizfilm (Moderator)'),
    ).toBeVisible();
    expect(
      within(dialog).getByText('Harassment in Horror Thursdays after two warnings'),
    ).toBeVisible();

    await userEvent.click(within(dialog).getByRole('button', { name: 'Lift suspension' }));
    const reason = within(dialog).getByRole('textbox', { name: 'Reason · required' });
    expect(reason).toHaveFocus();
    expect(reason).toHaveAccessibleDescription("Add a reason. It is kept in the user's history.");
    expect(api.count(`DELETE ${at(mert)}/suspension`)).toBe(0);

    await userEvent.type(reason, ' Appeal accepted ');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Lift suspension' }));

    expect(await screen.findByTestId('W-ADMIN-06.toast')).toHaveTextContent(
      'The suspension for @mertkaya is lifted.',
    );
    expect(api.bodies(`DELETE ${at(mert)}/suspension`)).toEqual([{ reason: 'Appeal accepted' }]);
    await waitFor(() => expect(api.count(`GET ${at(mert)}`)).toBe(2));
  });

  test('a 409 says the suspension already ended, and the page catches up', async () => {
    const api = routes(mert, [suspended(mert, null), { user: mert, suspension: null }], {
      [`DELETE ${at(mert)}/suspension`]: failure(409, 'conflict'),
    });
    const head = await openUser(mert);
    await userEvent.click(within(head).getByRole('button', { name: 'Lift suspension' }));
    const dialog = screen.getByRole('dialog');
    expect(within(dialog).getByText('Until lifted · by denizfilm (Moderator)')).toBeVisible();
    await userEvent.type(within(dialog).getByRole('textbox', { name: 'Reason · required' }), 'Ok.');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Lift suspension' }));

    expect(await within(dialog).findByTestId('W-ADMIN-06.error')).toHaveTextContent(
      '@mertkaya is no longer suspended. Nothing has changed.',
    );
    await waitFor(() => expect(api.count(`GET ${at(mert)}`)).toBe(2));
    // The message stays readable while the page behind it catches up.
    expect(within(dialog).getByTestId('W-ADMIN-06.error')).toBeVisible();
    await userEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(
      await within(screen.getByTestId('W-ADMIN-03')).findByRole('button', { name: 'Suspend' }),
    ).toBeInTheDocument();
  });
});

describe('my own page', () => {
  test('Change role and Suspend are disabled with the reason, and send nothing', async () => {
    const me = adminUser({ id: ADMIN_ID, username: 'bkoc', role: 'admin' });
    const api = routes(me, [{ user: me, suspension: null }]);
    const head = await openUser(me);

    const role = within(head).getByRole('button', { name: 'Change role' });
    const suspend = within(head).getByRole('button', { name: 'Suspend' });
    expect(role).toHaveAttribute('aria-disabled', 'true');
    expect(role).toHaveAccessibleDescription("You can't change your own role.");
    expect(suspend).toHaveAttribute('aria-disabled', 'true');
    expect(suspend).toHaveAccessibleDescription("You can't suspend yourself.");

    await userEvent.click(role);
    await userEvent.click(suspend);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(api.count(`PUT ${at(me)}/role`) + api.count(`POST ${at(me)}/suspension`)).toBe(0);
  });
});
