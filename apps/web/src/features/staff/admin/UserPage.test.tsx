import type { Schemas } from '@solaris/api-types';
import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { ADMIN_ID, admin, empty, fakeApi, failure, json } from '../../../test/api.ts';
import { fakeGoogle } from '../../../test/google.ts';
import { renderApp } from '../../../test/render.tsx';
import { adminUser, historyEntry, LONG, MERT_ID, staffShell } from '../testing.ts';

afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  signOutLocally();
});

const PASSWORD = 'correct horse battery staple';

const USER = `/api/admin/users/${MERT_ID}`;
const HISTORY = `${USER}/history?page=1`;
const PAGE = `/admin/users/${MERT_ID}`;

const detail = (
  overrides: Partial<Schemas['AdminUserDetail']> = {},
): Schemas['AdminUserDetail'] => ({
  user: adminUser(),
  suspension: null,
  verification: null,
  ...overrides,
});
const history = (entries: Schemas['HistoryEntry'][] = [], pageSize = 20) =>
  json({ entries, page: 1, page_size: pageSize });

const SUSPENDED = detail({
  user: adminUser({ suspension: { ends_at: '2026-11-21T10:12:00Z' } }),
  suspension: {
    reason: 'Harassment in Horror Thursdays after two warnings',
    starts_at: '2026-11-14T10:12:00Z',
    ends_at: '2026-11-21T10:12:00Z',
    by: { name: 'deniz', role: 'moderator', deleted: false, id: 'd-1' },
    origin: 'moderation_queue',
  },
});
const VERIFIED = detail({
  user: adminUser({ username: 'modafilm', verified: true }),
  verification: { account_type: 'film_club', since: '2026-11-13T10:00:00Z' },
});

describe('W-ADMIN-03 User', () => {
  test('shows the header, the facts, the actions and the history', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(SUSPENDED),
      [`GET ${HISTORY}`]: history([
        historyEntry(),
        historyEntry({
          kind: 'role_changed',
          at: '2026-10-01T09:00:00Z',
          old_role: 'user',
          new_role: 'moderator',
          by: null,
          reason: null,
          ends_at: null,
        }),
      ]),
    });
    renderApp(PAGE, { as: admin() });

    const page = await screen.findByTestId('W-ADMIN-03');
    expect(within(page).getByRole('heading', { level: 1 })).toHaveTextContent('mertkaya');
    expect(page).toHaveTextContent('mert.kaya@example.com');
    expect(page).toHaveTextContent('12 Mar 2026');
    expect(screen.getByTestId('W-ADMIN-03.lift-suspension')).toBeInTheDocument();
    expect(screen.queryByTestId('W-ADMIN-03.suspend')).not.toBeInTheDocument();

    const suspended = await screen.findByTestId('W-ADMIN-03.history.suspended');
    expect(suspended).toHaveTextContent('Suspended until Sat 21 Nov 2026');
    expect(suspended).toHaveTextContent('deniz · Moderator · from the moderation queue');
    expect(suspended).toHaveTextContent('Harassment in Horror Thursdays');
    expect(screen.getByTestId('W-ADMIN-03.history.role-changed')).toHaveTextContent(
      'Role changed: User → Moderator',
    );
    expect(screen.getByTestId('W-ADMIN-03.history.role-changed')).toHaveTextContent(
      'by the server operator',
    );
    expect(screen.getByTestId('W-ADMIN-03.history.account-created')).toHaveTextContent(
      'Account created',
    );
  });

  test('on their own page an Admin cannot change their role or suspend themselves', async () => {
    fakeApi({
      ...staffShell(),
      [`GET /api/admin/users/${ADMIN_ID}`]: json(
        detail({ user: adminUser({ id: ADMIN_ID, username: 'bkoc', role: 'admin' }) }),
      ),
      [`GET /api/admin/users/${ADMIN_ID}/history?page=1`]: history(),
    });
    renderApp(`/admin/users/${ADMIN_ID}`, { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-03.change-role')).toHaveAttribute(
      'aria-disabled',
      'true',
    );
    expect(screen.getByText("You can't change your own role.")).toBeInTheDocument();
    expect(screen.getByTestId('W-ADMIN-03.suspend')).toHaveAttribute('aria-disabled', 'true');
    expect(screen.getByText("You can't suspend yourself.")).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByRole('navigation', { name: 'Breadcrumb' })).toHaveTextContent(
        '@bkoc (you)',
      ),
    );
    // RR-072: the middle crumb links back to the list.
    expect(
      within(screen.getByRole('navigation', { name: 'Breadcrumb' })).getByRole('link', {
        name: 'Users',
      }),
    ).toHaveAttribute('href', '/admin/users');
  });

  test('a staff member cannot be suspended until their role is User', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail({ user: adminUser({ role: 'moderator' }) })),
      [`GET ${HISTORY}`]: history(),
    });
    renderApp(PAGE, { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-03.suspend')).toHaveAttribute(
      'aria-disabled',
      'true',
    );
    expect(
      screen.getByText('Change their role to User before suspending them.'),
    ).toBeInTheDocument();
  });

  test('Show older reads the next page of the history', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history([historyEntry()], 1),
      [`GET ${USER}/history?page=2`]: json({
        entries: [
          historyEntry({
            kind: 'suspension_lifted',
            at: '2026-09-02T18:40:00Z',
            reason: 'Appeal accepted',
          }),
        ],
        page: 2,
        page_size: 1,
      }),
      [`GET ${USER}/history?page=3`]: json({ entries: [], page: 3, page_size: 1 }),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByRole('button', { name: 'Show older' }));

    expect(await screen.findByTestId('W-ADMIN-03.history.suspension-lifted')).toHaveTextContent(
      'Appeal accepted',
    );
  });

  test.each([404, 403])('a %s shows the not-found page', async (status) => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: failure(status, 'not_found'),
      [`GET ${HISTORY}`]: history(),
    });
    renderApp(PAGE, { as: admin() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a failed load says so; Reload tries again', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [failure(500, 'internal'), json(detail())],
      [`GET ${HISTORY}`]: history(),
    });
    renderApp(PAGE, { as: admin() });

    const error = await screen.findByTestId('W-ADMIN-03.error');
    expect(error).toHaveTextContent("This user couldn't be loaded");
    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    expect(await screen.findByTestId('W-ADMIN-03.change-role')).toBeInTheDocument();
  });

  test('a long username renders', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail({ user: adminUser({ username: LONG }) })),
      [`GET ${HISTORY}`]: history(),
    });
    renderApp(PAGE, { as: admin() });

    expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(LONG);
  });
});

describe('W-ADMIN-04 Change role', () => {
  test("makes the user a Moderator with the Admin's password and says so on the page", async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [json(detail()), json(detail({ user: adminUser({ role: 'moderator' }) }))],
      [`GET ${HISTORY}`]: history(),
      [`PUT ${USER}/role`]: empty(204),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.change-role'));
    const dialog = screen.getByTestId('W-ADMIN-04');
    expect(dialog).toHaveTextContent('Change role for @mertkaya');
    expect(dialog).toHaveTextContent('The new role applies from their next request.');
    expect(dialog).toHaveTextContent('Every Admin and @mertkaya get an e-mail about the change.');
    expect(within(dialog).getByTestId('W-ADMIN-04.confirm')).toBeDisabled();
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-04.role-moderator'));
    expect(within(dialog).getByTestId('W-ADMIN-04.confirm')).toHaveTextContent('Make Moderator');
    // Without the password the role cannot be sent (SR-08, ADR 0037).
    expect(within(dialog).getByTestId('W-ADMIN-04.confirm')).toBeDisabled();
    await userEvent.type(within(dialog).getByTestId('W-ADMIN-04.password'), PASSWORD);
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-04.confirm'));

    expect(await screen.findByTestId('W-ADMIN-04.role-changed')).toHaveTextContent(
      '@mertkaya is now a Moderator. It applies from their next request.',
    );
    expect(api.bodies(`PUT ${USER}/role`)).toEqual([{ role: 'moderator', password: PASSWORD }]);
    expect(screen.queryByTestId('W-ADMIN-04')).not.toBeInTheDocument();
  });

  test('a wrong password keeps the dialog open and changes nothing', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history(),
      [`PUT ${USER}/role`]: [failure(422, 'validation', 'wrong password'), empty(204)],
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.change-role'));
    await userEvent.click(screen.getByTestId('W-ADMIN-04.role-admin'));
    await userEvent.type(screen.getByTestId('W-ADMIN-04.password'), 'not my password');
    await userEvent.click(screen.getByTestId('W-ADMIN-04.confirm'));

    expect(await screen.findByTestId('W-ADMIN-04.password-error')).toHaveTextContent(
      "Your password is incorrect. The role wasn't changed.",
    );
    expect(screen.getByTestId('W-ADMIN-04')).toBeInTheDocument();
    expect(screen.queryByTestId('W-ADMIN-04.role-changed')).not.toBeInTheDocument();
    // Typing again clears the error.
    await userEvent.type(screen.getByTestId('W-ADMIN-04.password'), '!');
    expect(screen.queryByTestId('W-ADMIN-04.password-error')).not.toBeInTheDocument();
    expect(api.count(`PUT ${USER}/role`)).toBe(1);
  });

  test('an Admin without a password confirms with Google again', async () => {
    fakeGoogle('google-token');
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [json(detail()), json(detail({ user: adminUser({ role: 'admin' }) }))],
      [`GET ${HISTORY}`]: history(),
      [`PUT ${USER}/role`]: [failure(422, 'validation', 'not confirmed'), empty(204)],
    });
    renderApp(PAGE, { as: { ...admin(), has_password: false, google_linked: true } });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.change-role'));
    const dialog = screen.getByTestId('W-ADMIN-04');
    expect(within(dialog).queryByTestId('W-ADMIN-04.password')).not.toBeInTheDocument();
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-04.role-admin'));
    expect(within(dialog).getByTestId('W-ADMIN-04.confirm')).toBeDisabled();
    await userEvent.click(
      await within(dialog).findByRole('button', { name: 'Continue with Google' }),
    );
    expect(dialog).toHaveTextContent('Confirmed with Google.');
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-04.confirm'));

    // A refused Google confirmation is used up: the button comes back.
    expect(await screen.findByTestId('W-ADMIN-04.confirmation-error')).toHaveTextContent(
      "Couldn't confirm with Google. Use the Google account connected to Solaris. The role wasn't changed.",
    );
    await userEvent.click(
      await within(dialog).findByRole('button', { name: 'Continue with Google' }),
    );
    await userEvent.click(within(dialog).getByTestId('W-ADMIN-04.confirm'));

    expect(await screen.findByTestId('W-ADMIN-04.role-changed')).toHaveTextContent(
      '@mertkaya is now an Admin.',
    );
    expect(api.bodies(`PUT ${USER}/role`)).toEqual([
      { role: 'admin', google_id_token: 'google-token' },
      { role: 'admin', google_id_token: 'google-token' },
    ]);
  });

  test('a suspended user cannot become staff: the dialog says why', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history(),
      [`PUT ${USER}/role`]: failure(409, 'conflict'),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.change-role'));
    await userEvent.click(screen.getByTestId('W-ADMIN-04.role-admin'));
    await userEvent.type(screen.getByTestId('W-ADMIN-04.password'), PASSWORD);
    await userEvent.click(screen.getByTestId('W-ADMIN-04.confirm'));

    expect(await screen.findByTestId('W-ADMIN-04.error')).toHaveTextContent(
      '@mertkaya is suspended. Lift the suspension before making them staff.',
    );
  });
});

describe('W-ADMIN-05 Suspend', () => {
  test('a reason is required; a reason chip alone is not a reason', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history(),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.suspend'));
    const dialog = screen.getByTestId('W-ADMIN-05');
    expect(dialog).toHaveTextContent('Suspend @mertkaya?');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Spam' }));
    expect(screen.getByTestId('W-ADMIN-05.reason')).toHaveValue('Spam: ');
    await userEvent.click(screen.getByTestId('W-ADMIN-05.confirm'));

    expect(
      screen.getByText('Add a reason. The user sees it on the suspended screen.'),
    ).toBeInTheDocument();
    expect(api.count(`POST ${USER}/suspension`)).toBe(0);
  });

  test('suspends for 7 days and confirms with a toast', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [json(detail()), json(SUSPENDED)],
      [`GET ${HISTORY}`]: history(),
      [`POST ${USER}/suspension`]: empty(204),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.suspend'));
    await userEvent.type(
      screen.getByTestId('W-ADMIN-05.reason'),
      'Spam: ticket links in every room',
    );
    await userEvent.click(screen.getByTestId('W-ADMIN-05.duration-7-days'));
    expect(screen.getByTestId('W-ADMIN-05')).toHaveTextContent('Their next request is refused');
    await userEvent.click(screen.getByTestId('W-ADMIN-05.confirm'));

    expect(await screen.findByTestId('W-ADMIN-05.toast')).toHaveTextContent(
      /@mertkaya is suspended until \w{3} \d{1,2} \w{3} 2\d{3}\./,
    );
    const [body] = api.bodies(`POST ${USER}/suspension`);
    expect(body.reason).toBe('Spam: ticket links in every room');
    const days = (new Date(body.ends_at).getTime() - Date.now()) / 86_400_000;
    expect(days).toBeGreaterThan(6.9);
    expect(days).toBeLessThan(7.1);
  });

  test('until lifted sends no end date', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history(),
      [`POST ${USER}/suspension`]: empty(204),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.suspend'));
    await userEvent.type(screen.getByTestId('W-ADMIN-05.reason'), 'Repeated harassment');
    await userEvent.click(screen.getByTestId('W-ADMIN-05.duration-until-lifted'));
    await userEvent.click(screen.getByTestId('W-ADMIN-05.confirm'));

    expect(await screen.findByTestId('W-ADMIN-05.toast')).toHaveTextContent(
      '@mertkaya is suspended until an admin lifts it.',
    );
    expect(api.bodies(`POST ${USER}/suspension`)).toEqual([
      { reason: 'Repeated harassment', ends_at: null },
    ]);
  });

  test('a failed suspension keeps the dialog open and says nothing changed', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history(),
      [`POST ${USER}/suspension`]: failure(500, 'internal'),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.suspend'));
    await userEvent.type(screen.getByTestId('W-ADMIN-05.reason'), 'Spam');
    await userEvent.click(screen.getByTestId('W-ADMIN-05.confirm'));

    expect(await screen.findByTestId('W-ADMIN-05.error')).toHaveTextContent(
      "The suspension wasn't saved. Nothing has changed. Try again.",
    );
    expect(screen.getByTestId('W-ADMIN-05')).toBeInTheDocument();
  });
});

describe('W-ADMIN-06 Lift suspension', () => {
  test('shows the current suspension, needs a reason and lifts it', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [json(SUSPENDED), json(detail())],
      [`GET ${HISTORY}`]: history(),
      [`DELETE ${USER}/suspension`]: empty(204),
    });
    renderApp(PAGE, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-03.lift-suspension'));
    const dialog = screen.getByTestId('W-ADMIN-06');
    expect(dialog).toHaveTextContent('Lift the suspension for @mertkaya?');
    expect(dialog).toHaveTextContent('Harassment in Horror Thursdays after two warnings');
    expect(dialog).toHaveTextContent('deniz');
    await userEvent.click(screen.getByTestId('W-ADMIN-06.confirm'));
    expect(screen.getByText("Add a reason. It is kept in the user's history.")).toBeInTheDocument();

    await userEvent.type(screen.getByTestId('W-ADMIN-06.reason'), 'Appeal accepted');
    await userEvent.click(screen.getByTestId('W-ADMIN-06.confirm'));

    expect(await screen.findByTestId('W-ADMIN-06.toast')).toHaveTextContent(
      'The suspension for @mertkaya is lifted.',
    );
    expect(api.bodies(`DELETE ${USER}/suspension`)).toEqual([{ reason: 'Appeal accepted' }]);
  });
});

describe('W-ADMIN-07 Revoke blue tick', () => {
  test('revokes the tick with a reason the user sees', async () => {
    const api = fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [
        json(VERIFIED),
        json(detail({ user: adminUser({ username: 'modafilm' }) })),
      ],
      [`GET ${HISTORY}`]: history(),
      [`POST ${USER}/revoke-verification`]: empty(204),
    });
    renderApp(PAGE, { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-03')).toHaveTextContent(
      'Film club · since 13 Nov 2026',
    );
    await userEvent.click(screen.getByTestId('W-ADMIN-03.revoke-blue-tick'));
    const dialog = screen.getByTestId('W-ADMIN-07');
    expect(dialog).toHaveTextContent('Revoke the blue tick for @modafilm?');
    expect(dialog).toHaveTextContent('The tick disappears everywhere');
    await userEvent.type(screen.getByTestId('W-ADMIN-07.reason'), 'The club closed');
    await userEvent.click(screen.getByTestId('W-ADMIN-07.confirm'));

    expect(await screen.findByTestId('W-ADMIN-07.toast')).toHaveTextContent(
      'The blue tick for @modafilm is removed.',
    );
    expect(api.bodies(`POST ${USER}/revoke-verification`)).toEqual([{ reason: 'The club closed' }]);
    await waitFor(() =>
      expect(screen.queryByTestId('W-ADMIN-03.revoke-blue-tick')).not.toBeInTheDocument(),
    );
  });
});

describe('W-ADMIN-03 after the audit', () => {
  // WST-066.
  test('after a revoked tick the focus is on a button that is still there', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: [
        json(VERIFIED),
        json(detail({ user: adminUser({ username: 'modafilm' }) })),
      ],
      [`GET ${HISTORY}`]: history(),
      [`POST ${USER}/revoke-verification`]: empty(204),
    });
    renderApp(PAGE, { as: admin() });
    await userEvent.click(await screen.findByTestId('W-ADMIN-03.revoke-blue-tick'));
    await userEvent.type(screen.getByTestId('W-ADMIN-07.reason'), 'The club closed');
    await userEvent.click(screen.getByTestId('W-ADMIN-07.confirm'));
    await waitFor(() =>
      expect(screen.queryByTestId('W-ADMIN-03.revoke-blue-tick')).not.toBeInTheDocument(),
    );

    expect(screen.getByTestId('W-ADMIN-03.change-role')).toHaveFocus();
  });

  // WST-020 and WST-018: the API answers 404 for a suspended profile, also to staff.
  test('an active user has the Active badge and a cinema link', async () => {
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(VERIFIED),
      [`GET ${HISTORY}`]: history(),
    });
    renderApp(PAGE, { as: admin() });
    const page = await screen.findByTestId('W-ADMIN-03');
    await within(page).findByText('Active');
    expect(within(page).getByRole('link', { name: /View cinema/ })).toBeInTheDocument();
  });

  test('a suspended user has no cinema link: it would open "Nothing here"', async () => {
    fakeApi({ ...staffShell(), [`GET ${USER}`]: json(SUSPENDED), [`GET ${HISTORY}`]: history() });
    renderApp(PAGE, { as: admin() });
    const page = await screen.findByTestId('W-ADMIN-03');
    await within(page).findByTestId('W-ADMIN-03.lift-suspension');
    expect(within(page).queryByRole('link', { name: /View cinema/ })).not.toBeInTheDocument();
    expect(within(page).queryByText('Active')).not.toBeInTheDocument();
  });

  // WST-064, the same cause.
  test('the Suspend dialog stays until the answer comes', async () => {
    let answer!: (response: Response) => void;
    fakeApi({
      ...staffShell(),
      [`GET ${USER}`]: json(detail()),
      [`GET ${HISTORY}`]: history(),
      [`POST ${USER}/suspension`]: () => new Promise<Response>((resolve) => (answer = resolve)),
    });
    renderApp(PAGE, { as: admin() });
    await userEvent.click(await screen.findByTestId('W-ADMIN-03.suspend'));
    await userEvent.type(screen.getByTestId('W-ADMIN-05.reason'), 'Insults');
    await userEvent.click(screen.getByTestId('W-ADMIN-05.confirm'));
    await userEvent.keyboard('{Escape}');
    expect(screen.getByTestId('W-ADMIN-05')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Cancel' })).toBeDisabled();

    answer(new Response(null, { status: 204 }));
    await waitFor(() => expect(screen.queryByTestId('W-ADMIN-05')).not.toBeInTheDocument());
  });
});
