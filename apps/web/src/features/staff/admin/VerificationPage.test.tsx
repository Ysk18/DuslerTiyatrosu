import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { ADMIN_ID, admin, fakeApi, failure, json } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { photo, photoIn, photoUrls } from '../../../test/photo.ts';
import { application, LONG, staffShell } from '../testing.ts';

afterEach(() => signOutLocally());

const LIST = 'GET /api/admin/verification/applications?page=0';
const ECE = application();
const DEMO16 = application({
  id: '01900000-0000-7000-8000-000000000303',
  user: '01900000-0000-7000-8000-000000000116',
  username: 'demo16',
  account_type: 'independent_cinema',
  description: 'A small neighbourhood cinema with one screen.',
  link: 'https://corner-cinema.test',
  created_at: '2026-11-14T10:00:00Z',
});
const APP = (id: string) => `/api/admin/verification/applications/${id}`;

describe('W-ADMIN-08 Verification requests', () => {
  test('lists the pending applications, oldest first, with a count', async () => {
    fakeApi({
      ...staffShell({ pending: [ECE, DEMO16] }),
      [LIST]: json({ applications: [ECE, DEMO16], page_size: 50 }),
    });
    renderApp('/admin/verification', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-08.count')).toHaveTextContent(
      '2 pending · oldest first',
    );
    const row = screen.getByTestId(`W-ADMIN-08.row-${ECE.id}`);
    expect(row).toHaveTextContent('ece');
    expect(row).toHaveTextContent('Film club');
    expect(row).toHaveTextContent('Pending');
    expect(screen.getByTestId(`W-ADMIN-08.row-${DEMO16.id}`)).toHaveTextContent(
      'Independent cinema',
    );
  });

  test('the count is the server total of every page (BG-STAFF-01) and drops after a decision', async () => {
    fakeApi({
      ...staffShell({ pending: [ECE, DEMO16], pendingTotal: 4 }),
      [LIST]: json({ applications: [ECE, DEMO16], page_size: 2, total: 4 }),
      [`POST ${APP(ECE.id)}/approve`]: json({ ...ECE, status: 'approved' }),
    });
    renderApp(`/admin/verification/${ECE.id}`, { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-08.count')).toHaveTextContent(
      '4 pending · oldest first',
    );
    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));

    await waitFor(() =>
      expect(screen.getByTestId('W-ADMIN-08.count')).toHaveTextContent('3 pending · oldest first'),
    );
  });

  test('a total of 0 next to a full page is unknown: the loaded rows are counted with +', async () => {
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE, DEMO16], page_size: 2, total: 0 }),
    });
    renderApp('/admin/verification', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-08.count')).toHaveTextContent(
      '2+ pending · oldest first',
    );
  });

  test("rows and the panel show the applicant's display name over @username, and the photo (BG-STAFF-02)", async () => {
    const moda = application({
      username: 'modafilm',
      display_name: 'Moda Film Club',
      photo_version: 'v7',
      registered_at: '2025-02-02T10:00:00Z',
    });
    const api = fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [moda], page_size: 50, total: 1 }),
      'GET /api/profiles/modafilm/photo?v=v7': photo,
    });
    photoUrls();
    renderApp(`/admin/verification/${moda.id}`, { as: admin() });

    const row = await screen.findByTestId(`W-ADMIN-08.row-${moda.id}`);
    expect(row).toHaveTextContent('Moda Film Club');
    expect(row).toHaveTextContent('@modafilm');
    const panel = await screen.findByTestId('W-ADMIN-08.panel');
    expect(within(panel).getByText('Moda Film Club')).toBeInTheDocument();
    expect(panel).toHaveTextContent('@modafilm · joined 2 Feb 2025');
    // #484: read with the session, so a photo that is not public but visible to staff loads.
    await waitFor(() => expect(photoIn(row)).toHaveAttribute('src', 'blob:photo'));
    await waitFor(() => expect(photoIn(panel)).toHaveAttribute('src', 'blob:photo'));
    for (const { init } of api.calls('GET /api/profiles/modafilm/photo?v=v7')) {
      expect(new Headers(init.headers).get('Authorization')).toMatch(/^Bearer /);
    }
  });

  test('a photo that cannot be read keeps the initials (#484)', async () => {
    const moda = application({
      username: 'modafilm',
      display_name: 'Moda Film Club',
      photo_version: 'v7',
    });
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [moda], page_size: 50, total: 1 }),
      'GET /api/profiles/modafilm/photo?v=v7': failure(404, 'not_found', 'Not found.'),
    });
    photoUrls();
    renderApp(`/admin/verification/${moda.id}`, { as: admin() });

    const panel = await screen.findByTestId('W-ADMIN-08.panel');
    expect(panel).toHaveTextContent('MFModa Film Club');
    await waitFor(() => expect(URL.createObjectURL).not.toHaveBeenCalled());
    expect(photoIn(panel)).toBeNull();
    expect(photoIn(screen.getByTestId(`W-ADMIN-08.row-${moda.id}`))).toBeNull();
  });

  test('without a display name (none, or a private profile) the username is shown and no photo', async () => {
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [ECE], page_size: 50, total: 1 }) });
    renderApp(`/admin/verification/${ECE.id}`, { as: admin() });

    const panel = await screen.findByTestId('W-ADMIN-08.panel');
    expect(panel).toHaveTextContent('@ece');
    expect(panel).toHaveTextContent('joined 4 Jan 2026');
    expect(screen.getByTestId(`W-ADMIN-08.row-${ECE.id}`)).toHaveTextContent('ece');
    expect(document.querySelector('img[src*="/photo"]')).toBeNull();
  });

  test('a row opens the application in the panel with the applicant and the link', async () => {
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [ECE, DEMO16], page_size: 50 }) });
    const router = renderApp('/admin/verification', { as: admin() });

    await userEvent.click(await screen.findByTestId(`W-ADMIN-08.row-${ECE.id}`));

    expect(router.state.location.pathname).toBe(`/admin/verification/${ECE.id}`);
    const panel = await screen.findByTestId('W-ADMIN-08.panel');
    expect(panel).toHaveTextContent('We run weekly screenings');
    expect(within(panel).getByRole('link', { name: /Open applicant's cinema/ })).toHaveAttribute(
      'href',
      '/u/ece',
    );
    const link = within(panel).getByRole('link', { name: /campus-film-club\.test/ });
    expect(link).toHaveAttribute('href', 'https://campus-film-club.test');
    expect(link).toHaveAttribute('rel', expect.stringContaining('noopener'));
  });

  test('a supporting link that is not http(s) is shown as text, not as a link', async () => {
    const odd = application({ link: 'javascript:alert(1)' });
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [odd], page_size: 50 }) });
    renderApp(`/admin/verification/${odd.id}`, { as: admin() });

    const panel = await screen.findByTestId('W-ADMIN-08.panel');
    expect(panel).toHaveTextContent('javascript:alert(1)');
    expect(within(panel).queryByRole('link', { name: /javascript/ })).not.toBeInTheDocument();
  });

  test('Approve approves, says so and opens the next application', async () => {
    const api = fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE, DEMO16], page_size: 50 }),
      [`POST ${APP(ECE.id)}/approve`]: json({ ...ECE, status: 'approved' }),
    });
    const router = renderApp(`/admin/verification/${ECE.id}`, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));

    expect(await screen.findByTestId('W-ADMIN-08.approved-toast')).toHaveTextContent(
      'Application approved',
    );
    expect(api.count(`POST ${APP(ECE.id)}/approve`)).toBe(1);
    await waitFor(() =>
      expect(router.state.location.pathname).toBe(`/admin/verification/${DEMO16.id}`),
    );
    expect(screen.queryByTestId(`W-ADMIN-08.row-${ECE.id}`)).not.toBeInTheDocument();
  });

  test('Reject asks for an optional note and sends it', async () => {
    const api = fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE], page_size: 50 }),
      [`POST ${APP(ECE.id)}/reject`]: json({ ...ECE, status: 'rejected' }),
    });
    const router = renderApp(`/admin/verification/${ECE.id}`, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-08.reject'));
    expect(
      screen.getByText('Shown as the reason on their status card and notification.'),
    ).toBeInTheDocument();
    await userEvent.type(screen.getByTestId('W-ADMIN-08.note'), 'Add a link to the club page');
    await userEvent.click(screen.getByTestId('W-ADMIN-08.reject-confirm'));

    expect(await screen.findByTestId('W-ADMIN-08.rejected-toast')).toHaveTextContent(
      'Application from @ece rejected. They can apply again.',
    );
    expect(api.bodies(`POST ${APP(ECE.id)}/reject`)).toEqual([
      { reason: 'Add a link to the club page' },
    ]);
    await waitFor(() => expect(router.state.location.pathname).toBe('/admin/verification'));
    expect(await screen.findByTestId('W-ADMIN-08.empty')).toHaveTextContent('No pending requests');
  });

  test('an application another Admin decided first is shown, not overwritten', async () => {
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE], page_size: 50 }),
      [`POST ${APP(ECE.id)}/approve`]: failure(409, 'conflict'),
      [`GET ${APP(ECE.id)}`]: json({
        ...ECE,
        status: 'approved',
        decided_by: 'someone-else',
        decided_by_name: 'ayse',
        decided_at: '2026-11-08T16:02:00Z',
      }),
    });
    renderApp(`/admin/verification/${ECE.id}`, { as: admin() });

    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));

    expect(await screen.findByTestId('W-ADMIN-08.already-decided')).toHaveTextContent(
      /ayse approved this application on .*\. Nothing was changed by you\./,
    );
    expect(screen.queryByTestId('W-ADMIN-08.approve')).not.toBeInTheDocument();
  });

  test('an Admin cannot decide on their own application', async () => {
    const own = application({ user: ADMIN_ID, username: 'bkoc' });
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [own], page_size: 50 }) });
    renderApp(`/admin/verification/${own.id}`, { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-08.own')).toHaveTextContent(
      "You can't decide on your own application. Ask another admin.",
    );
    expect(screen.queryByTestId('W-ADMIN-08.approve')).not.toBeInTheDocument();
  });

  test('an unknown application in the address says it no longer exists', async () => {
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE], page_size: 50 }),
      [`GET ${APP('gone')}`]: failure(404, 'not_found'),
    });
    renderApp('/admin/verification/gone', { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-08.panel-missing')).toHaveTextContent(
      'This application no longer exists.',
    );
  });

  test('no pending applications: the empty queue', async () => {
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [], page_size: 50 }) });
    renderApp('/admin/verification', { as: admin() });

    const empty = await screen.findByTestId('W-ADMIN-08.empty');
    expect(empty).toHaveTextContent('No pending requests');
    expect(empty).toHaveTextContent('New applications appear here, oldest first.');
  });

  test('a failed load says so; a 403 shows not found', async () => {
    fakeApi({ ...staffShell(), [LIST]: failure(500, 'internal') });
    renderApp('/admin/verification', { as: admin() });
    expect(await screen.findByTestId('W-ADMIN-08.error')).toHaveTextContent(
      "The verification requests couldn't be loaded",
    );
    signOutLocally();
  });

  test('a 403 shows the not-found page', async () => {
    fakeApi({ ...staffShell(), [LIST]: failure(403, 'forbidden') });
    renderApp('/admin/verification', { as: admin() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a long description and username render', async () => {
    const long = application({ username: LONG, description: LONG.repeat(3) });
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [long], page_size: 50 }) });
    renderApp(`/admin/verification/${long.id}`, { as: admin() });

    expect(await screen.findByTestId('W-ADMIN-08.panel')).toHaveTextContent(LONG.repeat(3));
  });
});

describe('W-ADMIN-08 after a decision', () => {
  // WST-025.
  test('an application another Admin decided is counted and marked as decided', async () => {
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE, DEMO16], page_size: 50, total: 2 }),
      [`POST ${APP(ECE.id)}/approve`]: failure(409, 'conflict'),
      [`GET ${APP(ECE.id)}`]: json({
        ...ECE,
        status: 'rejected',
        decided_by: 'someone-else',
        decided_by_name: 'ayse',
        decided_at: '2026-11-08T16:02:00Z',
      }),
    });
    renderApp(`/admin/verification/${ECE.id}`, { as: admin() });
    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));

    const box = await screen.findByTestId('W-ADMIN-08.already-decided');
    expect(box).toHaveTextContent('Already decided by another admin');
    await waitFor(() => expect(box).toHaveFocus());
    expect(screen.getByTestId('W-ADMIN-08.count')).toHaveTextContent('1 pending · oldest first');
    expect(screen.getByTestId(`W-ADMIN-08.row-${ECE.id}`)).toHaveTextContent('Not approved');

    await userEvent.click(screen.getByRole('button', { name: 'Next application' }));
    expect(screen.queryByTestId(`W-ADMIN-08.row-${ECE.id}`)).not.toBeInTheDocument();
    await waitFor(() => expect(screen.getByRole('heading', { name: 'Application' })).toHaveFocus());
  });

  // WST-026.
  test('the focus goes to the next application, or to the list when none is left', async () => {
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE, DEMO16], page_size: 50, total: 2 }),
      [`POST ${APP(ECE.id)}/approve`]: json({ ...ECE, status: 'approved' }),
      [`POST ${APP(DEMO16.id)}/reject`]: json({ ...DEMO16, status: 'rejected' }),
    });
    renderApp(`/admin/verification/${ECE.id}`, { as: admin() });
    await userEvent.click(await screen.findByTestId('W-ADMIN-08.approve'));
    await waitFor(() => {
      expect(screen.getByTestId('W-ADMIN-08.panel')).toHaveTextContent('neighbourhood');
      expect(screen.getByRole('heading', { name: 'Application' })).toHaveFocus();
    });

    await userEvent.click(screen.getByTestId('W-ADMIN-08.reject'));
    await userEvent.click(screen.getByTestId('W-ADMIN-08.reject-confirm'));
    expect(await screen.findByTestId('W-ADMIN-08.empty')).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByRole('region', { name: 'Pending applications' })).toHaveFocus(),
    );
  });

  // WST-050.
  test('the pager reaches the applications after the first page', async () => {
    fakeApi({
      ...staffShell(),
      [LIST]: json({ applications: [ECE], page_size: 1, total: 2 }),
      'GET /api/admin/verification/applications?page=1': json({
        applications: [DEMO16],
        page_size: 1,
        total: 2,
      }),
    });
    const router = renderApp('/admin/verification', { as: admin() });
    expect(await screen.findByTestId('W-ADMIN-08.range')).toHaveTextContent('1–1 of 2');
    await userEvent.click(screen.getByRole('button', { name: 'Next page' }));

    const row = await screen.findByTestId(`W-ADMIN-08.row-${DEMO16.id}`);
    expect(screen.getByTestId('W-ADMIN-08.range')).toHaveTextContent('2–2 of 2');
    await userEvent.click(row);
    expect(router.state.location.search).toBe('?page=2');
    expect(await screen.findByTestId('W-ADMIN-08.panel')).toHaveTextContent('neighbourhood');
  });

  // WST-027.
  test('the Status column stays while an application is open', async () => {
    fakeApi({ ...staffShell(), [LIST]: json({ applications: [ECE], page_size: 50 }) });
    renderApp(`/admin/verification/${ECE.id}`, { as: admin() });

    expect(await screen.findByTestId(`W-ADMIN-08.row-${ECE.id}`)).toHaveTextContent('Pending');
  });
});
