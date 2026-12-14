import type { Schemas } from '@solaris/api-types';
import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { openAsAdmin } from './render.tsx';
import { ADMIN_ID, failure, fakeApi, json } from './testing.ts';

type Application = Schemas['Application'];

const LIST = 'GET /api/admin/verification/applications?page=0';

const app = (overrides: Partial<Application>): Application => ({
  id: '0190e6c0-0000-7000-8000-000000000a01',
  user: '0190e6c0-0000-7000-8000-0000000000c1',
  username: 'modafilm',
  registered_at: '2025-03-14T09:00:00Z',
  account_type: 'film_club',
  description: 'Moda Film Club, weekly screenings since 2019.',
  link: 'https://modafilm.org',
  status: 'pending',
  created_at: '2026-11-08T10:05:00Z',
  decided_at: null,
  decided_by: null,
  decided_by_name: null,
  rejection_reason: null,
  ...overrides,
});

const moda = app({});
const kadikoy = app({
  id: '0190e6c0-0000-7000-8000-000000000a02',
  user: '0190e6c0-0000-7000-8000-0000000000c2',
  username: 'kadikoysinema',
  account_type: 'independent_cinema',
  created_at: '2026-11-09T10:05:00Z',
});
const pending = (apps: Application[]) => json({ applications: apps, page_size: 50 });

afterEach(() => signOutLocally());

describe('the verification queue (W-ADMIN-08)', () => {
  test('lists pending applications oldest first with a count', async () => {
    fakeApi({ [LIST]: pending([moda, kadikoy]) });

    openAsAdmin('/admin/verification');

    expect(await screen.findByTestId('W-ADMIN-08.count')).toHaveTextContent(
      '2 pending · oldest first',
    );
    const rows = screen.getAllByTestId('W-ADMIN-08.row');
    expect(rows[0]).toHaveTextContent('@modafilm');
    expect(rows[0]).toHaveTextContent('Film club');
    expect(rows[1]).toHaveTextContent('Independent cinema');
    // The page sets its crumbs in an effect, one render after its content (#198).
    const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
    await waitFor(() => expect(crumbs).toHaveTextContent('Admin›Verification requests'));
  });

  test('an empty queue says so', async () => {
    fakeApi({ [LIST]: pending([]) });

    openAsAdmin('/admin/verification');

    expect(await screen.findByTestId('W-ADMIN-08.empty')).toHaveTextContent('No pending requests');
  });

  test('a non-admin answer (403) is page not found', async () => {
    fakeApi({ [LIST]: failure(403, 'forbidden') });

    openAsAdmin('/admin/verification');

    expect(await screen.findByText(/page not found/i)).toBeInTheDocument();
  });

  test('opening an application shows its details; approving removes it and opens the next', async () => {
    const api = fakeApi({
      [LIST]: pending([moda, kadikoy]),
      [`POST /api/admin/verification/applications/${moda.id}/approve`]: json(
        app({ status: 'approved', decided_by: ADMIN_ID, decided_by_name: 'bkoc' }),
      ),
    });

    const router = openAsAdmin('/admin/verification');
    await userEvent.click(
      await screen.findByRole('link', { name: 'Open application from @modafilm' }),
    );

    const panel = await screen.findByTestId('W-ADMIN-08.panel');
    expect(panel).toHaveTextContent('Joined 14 Mar 2025');
    expect(panel).toHaveTextContent('Moda Film Club, weekly screenings since 2019.');
    expect(within(panel).getByRole('link', { name: /modafilm\.org/ })).toHaveAttribute(
      'rel',
      'noopener noreferrer nofollow',
    );

    await userEvent.click(within(panel).getByTestId('W-ADMIN-08.approve'));

    expect(await screen.findByTestId('W-ADMIN-08.approved-toast')).toHaveTextContent(
      'Approved @modafilm as a verified film club. They have been notified.',
    );
    expect(api.count(`POST /api/admin/verification/applications/${moda.id}/approve`)).toBe(1);
    expect(screen.getAllByTestId('W-ADMIN-08.row')).toHaveLength(1);
    expect(router.state.location.pathname).toBe(`/admin/verification/${kadikoy.id}`);
  });

  test('rejecting sends the optional note', async () => {
    const reject = `POST /api/admin/verification/applications/${moda.id}/reject`;
    const api = fakeApi({
      [LIST]: pending([moda]),
      [reject]: json(app({ status: 'rejected', rejection_reason: 'No link to the club.' })),
    });

    openAsAdmin(`/admin/verification/${moda.id}`);
    await userEvent.click(await screen.findByTestId('W-ADMIN-08.reject'));
    await userEvent.type(screen.getByTestId('W-ADMIN-08.note'), '  No link to the club. ');
    await userEvent.click(screen.getByTestId('W-ADMIN-08.reject-confirm'));

    expect(await screen.findByTestId('W-ADMIN-08.rejected-toast')).toBeInTheDocument();
    expect(api.bodies(reject)).toEqual([{ reason: 'No link to the club.' }]);
    expect(await screen.findByTestId('W-ADMIN-08.empty')).toBeInTheDocument();
  });

  test('a decision another admin made first is shown, not overwritten', async () => {
    fakeApi({
      [LIST]: pending([moda]),
      [`POST /api/admin/verification/applications/${moda.id}/approve`]: failure(409, 'conflict'),
      [`GET /api/admin/verification/applications/${moda.id}`]: json(
        app({
          status: 'approved',
          decided_at: '2026-11-08T16:02:00',
          decided_by_name: 'aysedemir',
        }),
      ),
    });

    openAsAdmin(`/admin/verification/${moda.id}`);
    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));

    const note = await screen.findByTestId('W-ADMIN-08.already-decided');
    expect(note).toHaveTextContent('Already decided by another admin');
    expect(note).toHaveTextContent(
      'aysedemir approved this application on Sun 8 Nov 2026, 16:02. Nothing was changed by you.',
    );
    expect(screen.queryByTestId('W-ADMIN-08.approve')).not.toBeInTheDocument();
  });

  test("an admin can't decide on their own application", async () => {
    const own = app({ user: ADMIN_ID, username: 'bkoc' });
    fakeApi({ [LIST]: pending([own]) });

    openAsAdmin(`/admin/verification/${own.id}`);

    expect(await screen.findByTestId('W-ADMIN-08.own')).toBeInTheDocument();
    expect(screen.queryByTestId('W-ADMIN-08.approve')).not.toBeInTheDocument();
  });

  test('the staff navigation and the statistics link lead here', async () => {
    fakeApi({ [LIST]: pending([]), 'GET /api/admin/statistics': failure(500, 'internal') });

    const router = openAsAdmin('/admin');
    await userEvent.click(await screen.findByTestId('W-ADMIN-01.verification-requests'));

    expect(router.state.location.pathname).toBe('/admin/verification');
    expect(
      within(screen.getByRole('navigation', { name: 'Staff' })).getByRole('link', {
        name: 'Verification requests',
      }),
    ).toHaveAttribute('aria-current', 'page');
  });

  test('an application I decided myself says so', async () => {
    fakeApi({
      [LIST]: pending([kadikoy]),
      [`GET /api/admin/verification/applications/${moda.id}`]: json(
        app({
          status: 'rejected',
          decided_at: '2026-11-08T16:02:00',
          decided_by: ADMIN_ID,
          decided_by_name: 'bkoc',
        }),
      ),
    });

    openAsAdmin(`/admin/verification/${moda.id}`);

    const note = await screen.findByTestId('W-ADMIN-08.already-decided');
    expect(note).toHaveTextContent('Already decided');
    expect(note).toHaveTextContent('You rejected this application on Sun 8 Nov 2026, 16:02.');
    expect(note).not.toHaveTextContent('another admin');
  });

  test('a full queue is read again when its last listed application is decided', async () => {
    const approve = `POST /api/admin/verification/applications/${moda.id}/approve`;
    const api = fakeApi({
      [LIST]: [
        json({ applications: [moda], page_size: 1 }),
        json({ applications: [kadikoy], page_size: 1 }),
      ],
      [approve]: json(app({ status: 'approved' })),
    });

    openAsAdmin(`/admin/verification/${moda.id}`);
    expect(await screen.findByTestId('W-ADMIN-08.count')).toHaveTextContent('1+ pending');
    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));

    expect(await screen.findByText('@kadikoysinema')).toBeInTheDocument();
    expect(api.count(LIST)).toBe(2);
    expect(screen.queryByTestId('W-ADMIN-08.empty')).not.toBeInTheDocument();
  });
});
