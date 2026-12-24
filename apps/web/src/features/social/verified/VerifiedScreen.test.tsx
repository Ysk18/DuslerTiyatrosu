import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { failure, json, user } from '../../../test/api.ts';
import { blueTickRemoved } from '../../../notifications/testing.ts';
import { fakeSockets } from '../../../test/fakeSocket.ts';
import { renderApp } from '../../../test/render.tsx';
import { application, offline, socialApi } from '../testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const ME = 'GET /api/verification/me';
const SEND = 'POST /api/verification/applications';

function fill(description: string, link: string) {
  fireEvent.click(screen.getByTestId('W-VERIFIED-02.type.film-club'));
  fireEvent.change(screen.getByTestId('W-VERIFIED-02.description'), {
    target: { value: description },
  });
  fireEvent.change(screen.getByTestId('W-VERIFIED-02.link'), { target: { value: link } });
}

describe('W-VERIFIED-01 intro', () => {
  test('a guest is sent to Log in', async () => {
    socialApi({ [ME]: json({ application: null }) });
    const router = renderApp('/settings/verified');
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
  });

  test('without an application: what the blue tick is, and Apply', async () => {
    socialApi({ [ME]: json({ application: null }) });
    const router = renderApp('/settings/verified', { as: user() });

    const intro = await screen.findByTestId('W-VERIFIED-01');
    expect(within(intro).getByRole('heading', { name: 'The blue tick' })).toBeInTheDocument();
    expect(within(intro).getByText("It isn't for personal or fan accounts")).toBeInTheDocument();
    expect(within(intro).getByText('Independent cinema')).toBeInTheDocument();
    fireEvent.click(within(intro).getByTestId('W-VERIFIED-01.apply'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/settings/verified/apply'));
    expect(await screen.findByTestId('W-VERIFIED-02')).toBeInTheDocument();
  });

  test('on a phone the page leads back to Settings', async () => {
    socialApi({ [ME]: json({ application: null }) });
    renderApp('/settings/verified', { as: user(), width: 360 });

    expect(await screen.findByTestId('W-VERIFIED-01.back')).toHaveAttribute('href', '/settings');
  });
});

describe('W-VERIFIED-02 form', () => {
  test('empty fields and a bare link say what to fix, and nothing is sent', async () => {
    const api = socialApi({ [ME]: json({ application: null }) });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    expect(
      await screen.findByText('Tell us a little about the account. This field is required.'),
    ).toBeInTheDocument();
    expect(screen.getByText('Choose the kind of account.')).toBeInTheDocument();
    fireEvent.change(screen.getByTestId('W-VERIFIED-02.link'), { target: { value: 'not a link' } });
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    expect(
      await screen.findByText('Enter a full web address, like https://example.com'),
    ).toBeInTheDocument();
    expect(api.count(SEND)).toBe(0);
  });

  test('sending: a link without https gets it (UI-151), then the status shows pending', async () => {
    const api = socialApi({
      [ME]: [json({ application: null }), json({ application: application() })],
      [SEND]: json(application(), 201),
    });
    const router = renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('We run weekly screenings and discussions in Kadıköy since 2017.', 'kadikoyfilmclub.org');
    expect(await screen.findByText('Looks good')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));

    expect(await screen.findByTestId('W-VERIFIED-03.pending')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/verified');
    expect(api.bodies(SEND)).toEqual([
      {
        account_type: 'film_club',
        description: 'We run weekly screenings and discussions in Kadıköy since 2017.',
        link: 'https://kadikoyfilmclub.org',
      },
    ]);
    expect(screen.queryByTestId('W-VERIFIED-03.apply-again')).not.toBeInTheDocument();
  });

  test('a failed send keeps the answers', async () => {
    socialApi({ [ME]: json({ application: null }), [SEND]: offline() });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('We run weekly screenings and discussions in Kadıköy since 2017.', 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));

    const error = await screen.findByTestId('W-VERIFIED-02.error');
    expect(error).toHaveTextContent("Couldn't send your application");
    expect(error).toHaveTextContent('Your answers are kept. Check your connection and try again.');
    expect(screen.getByTestId('W-VERIFIED-02.link')).toHaveValue('https://k.org');
  });

  test('a short description is told the minimum before anything is sent (WDI-012)', async () => {
    const api = socialApi({ [ME]: json({ application: null }) });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    expect(screen.getByText('At least 20 characters.')).toBeInTheDocument();
    fill('Short text.', 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    expect(
      await screen.findByText('Tell us a little about the account, in at least 20 characters.'),
    ).toBeInTheDocument();
    expect(api.count(SEND)).toBe(0);
  });

  // The server's refusal starts with the field it refuses and is written for the user (#458): the
  // page picks the field by that first word only and shows the sentence under it.
  test.each([
    ['description', 'Description must be 20–500 characters.'],
    ['description', "Description can't contain special characters. Line breaks are fine."],
    ['link', 'Link must be a full https:// address of at most 500 characters.'],
    ['link', 'Link goes to a site that is blocked on Solaris.'],
  ])("the server's refusal is shown under the %s field: %s", async (field, sent) => {
    socialApi({ [ME]: json({ application: null }), [SEND]: failure(422, 'validation', sent) });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('We run weekly screenings and discussions.', 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    const other = field === 'link' ? 'description' : 'link';
    expect(await screen.findByTestId(`W-VERIFIED-02.${field}-error`)).toHaveTextContent(sent);
    expect(screen.queryByTestId(`W-VERIFIED-02.${other}-error`)).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-VERIFIED-02.error')).not.toBeInTheDocument();
  });

  test('a link refusal is not read for words: "description" in it does not move it', async () => {
    const sent = 'Link must not repeat the description.';
    socialApi({ [ME]: json({ application: null }), [SEND]: failure(422, 'validation', sent) });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('We run weekly screenings and discussions.', 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    expect(await screen.findByTestId('W-VERIFIED-02.link-error')).toHaveTextContent(sent);
    expect(screen.queryByTestId('W-VERIFIED-02.description-error')).not.toBeInTheDocument();
  });

  test('a refusal that names no field is the general failure, not a field error', async () => {
    const sent = 'Something else is wrong.';
    socialApi({ [ME]: json({ application: null }), [SEND]: failure(422, 'validation', sent) });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('We run weekly screenings and discussions.', 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    const error = await screen.findByTestId('W-VERIFIED-02.error');
    expect(error).toHaveTextContent("Couldn't send your application");
    expect(error).toHaveTextContent('Your answers are kept.');
    expect(error).not.toHaveTextContent(/connection/);
    expect(screen.queryByTestId('W-VERIFIED-02.description-error')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-VERIFIED-02.link-error')).not.toBeInTheDocument();
    expect(screen.queryByText(sent)).not.toBeInTheDocument();
  });

  test('after Send the focus is on the first field to fix (WDI-014)', async () => {
    socialApi({ [ME]: json({ application: null }) });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    const send = screen.getByTestId('W-VERIFIED-02.send');
    fireEvent.click(send);
    await waitFor(() => expect(screen.getByTestId('W-VERIFIED-02.type.film-club')).toHaveFocus());
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.type.film-club'));
    expect(screen.queryByText('Choose the kind of account.')).not.toBeInTheDocument();
    fireEvent.click(send);
    await waitFor(() => expect(screen.getByTestId('W-VERIFIED-02.description')).toHaveFocus());
    fireEvent.change(screen.getByTestId('W-VERIFIED-02.description'), {
      target: { value: 'We run weekly screenings and discussions.' },
    });
    fireEvent.click(send);
    await waitFor(() => expect(screen.getByTestId('W-VERIFIED-02.link')).toHaveFocus());
  });

  test('after sending, the focus is on the status (WDI-019)', async () => {
    socialApi({
      [ME]: [json({ application: null }), json({ application: application() })],
      [SEND]: json(application(), 201),
    });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('We run weekly screenings and discussions.', 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    await waitFor(() =>
      expect(screen.getByRole('heading', { name: 'Application sent' })).toHaveFocus(),
    );
  });

  test('opening the form while pending lands on the status', async () => {
    socialApi({ [ME]: json({ application: application() }) });
    const router = renderApp('/settings/verified/apply', { as: user() });

    expect(await screen.findByTestId('W-VERIFIED-03.pending')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/verified');
  });

  test('after a rejection the form has the last answers and the reason above it', async () => {
    socialApi({
      [ME]: json({
        application: application({
          status: 'rejected',
          decided_at: '2026-11-15T09:00:00Z',
          rejection_reason: "The link doesn't show that this account runs the club.",
        }),
      }),
    });
    renderApp('/settings/verified/apply', { as: user() });

    const form = await screen.findByTestId('W-VERIFIED-02');
    expect(within(form).getByText('Not approved this time')).toBeInTheDocument();
    expect(
      within(form).getByText("The link doesn't show that this account runs the club."),
    ).toBeInTheDocument();
    expect(screen.getByTestId('W-VERIFIED-02.link')).toHaveValue('https://kadikoyfilmclub.org');
    expect(screen.getByTestId('W-VERIFIED-02.type.film-club')).toBeChecked();
  });
});

describe('W-VERIFIED-02 description limit (BG-SOC-06)', () => {
  test('a kept description over 500 characters is counted and must be shortened first', async () => {
    const long = 'We screen films every week. '.repeat(22).trim();
    const api = socialApi({
      [ME]: json({
        application: application({
          status: 'rejected',
          decided_at: '2026-11-15T09:00:00Z',
          rejection_reason: 'Tell us more about the club.',
          description: long,
        }),
      }),
    });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    expect(screen.getByText(`${long.length} / 500`)).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    expect(
      await screen.findByText('The description must be 20–500 characters.'),
    ).toBeInTheDocument();
    expect(api.count(SEND)).toBe(0);
  });

  test('500 characters are sent', async () => {
    const api = socialApi({
      [ME]: [json({ application: null }), json({ application: application() })],
      [SEND]: json(application(), 201),
    });
    renderApp('/settings/verified/apply', { as: user() });

    await screen.findByTestId('W-VERIFIED-02');
    fill('ç'.repeat(500), 'https://k.org');
    fireEvent.click(screen.getByTestId('W-VERIFIED-02.send'));
    await waitFor(() => expect(api.count(SEND)).toBe(1));
  });
});

describe('W-VERIFIED-02 account type cards (RR-054)', () => {
  test('each card has its type icon and the radio on the right; the counter sits by the label', async () => {
    socialApi({ [ME]: json({ application: null }) });
    renderApp('/settings/verified/apply', { as: user() });

    const card = await screen.findByTestId('W-VERIFIED-02.type.film-club');
    const icons = [...card.querySelectorAll('[data-icon]')].map((icon) =>
      icon.getAttribute('data-icon'),
    );
    expect(icons).toEqual(['groups', 'radio_button_unchecked']);
    const counter = screen.getByText('0 / 500');
    const label = screen.getByText('Description', { selector: 'label' });
    expect(label.parentElement).toContainElement(counter);
  });
});

describe('W-VERIFIED-03 status', () => {
  test('pending: what was sent, in the viewer time zone', async () => {
    socialApi({ [ME]: json({ application: application() }) });
    renderApp('/settings/verified', { as: user() });

    const pending = await screen.findByTestId('W-VERIFIED-03.pending');
    expect(within(pending).getByText('Application sent')).toBeInTheDocument();
    expect(within(pending).getByText('Film club')).toBeInTheDocument();
    expect(within(pending).getByText('kadikoyfilmclub.org')).toBeInTheDocument();
    expect(within(pending).getByText('13 Nov 2026')).toBeInTheDocument();
  });

  // RR-055: on a phone the status page names itself next to the back arrow (pending-phone-web).
  test('on a phone the status page shows ← Verified account', async () => {
    socialApi({ [ME]: json({ application: application() }) });
    renderApp('/settings/verified', { as: user(), width: 390, touch: true });

    await screen.findByTestId('W-VERIFIED-03.pending');
    const heading = screen.getByRole('heading', { level: 1, name: 'Verified account' });
    expect(heading).not.toHaveClass('sr-only');
  });

  test('approved: the name with the tick and Create a public room', async () => {
    socialApi({
      [ME]: json({
        application: application({ status: 'approved', decided_at: '2026-11-15T09:00:00Z' }),
      }),
    });
    renderApp('/settings/verified', { as: user({ username: 'kadikoyfilmclub' }) });

    const approved = await screen.findByTestId('W-VERIFIED-03.approved');
    expect(within(approved).getByText("You're verified")).toBeInTheDocument();
    expect(within(approved).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
    expect(screen.getByTestId('W-VERIFIED-03.create-room')).toHaveAttribute('href', '/rooms/new');
  });

  test('not approved: the reason and Apply again', async () => {
    socialApi({
      [ME]: json({
        application: application({
          status: 'rejected',
          rejection_reason: 'Please link a page that names this account.',
        }),
      }),
    });
    const router = renderApp('/settings/verified', { as: user() });

    const rejected = await screen.findByTestId('W-VERIFIED-03.not-approved');
    expect(within(rejected).getByTestId('W-VERIFIED-03.reason')).toHaveTextContent(
      'Please link a page that names this account.',
    );
    fireEvent.click(screen.getByTestId('W-VERIFIED-03.apply-again'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/settings/verified/apply'));
  });

  test('blue tick removed: the reason, and a long one wraps', async () => {
    const long = 'x'.repeat(48);
    socialApi({
      [ME]: json({
        application: application({
          status: 'revoked',
          revocation_reason: long,
          revoked_at: '2026-12-01T09:00:00Z',
        }),
      }),
    });
    renderApp('/settings/verified', { as: user(), width: 360 });

    const removed = await screen.findByTestId('W-VERIFIED-03.blue-tick-removed');
    expect(within(removed).getByText('Your blue tick was removed')).toBeInTheDocument();
    const reason = within(removed).getByText(long);
    expect(reason.className).toMatch(/overflow-wrap|break/);
    expect(screen.getByTestId('W-VERIFIED-03.apply-again')).toBeInTheDocument();
  });

  test('the page follows a decision that arrives live (WDI-013)', async () => {
    const sockets = fakeSockets();
    const api = socialApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't-1', expires_in: 30 }),
      [ME]: [
        json({ application: application() }),
        json({ application: application() }),
        json({
          application: application({ status: 'approved', decided_at: '2026-11-15T09:00:00Z' }),
        }),
      ],
    });
    renderApp('/settings/verified', { as: user() });

    await screen.findByTestId('W-VERIFIED-03.pending');
    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    act(() => sockets.last().open());
    await vi.waitFor(() => expect(api.count(ME)).toBe(2));
    act(() =>
      sockets.last().receive({
        type: 'notification.created',
        data: { notification: { ...blueTickRemoved, kind: 'verification_approved' }, unread: 1 },
      }),
    );
    expect(await screen.findByTestId('W-VERIFIED-03.approved')).toBeInTheDocument();
  });

  test('a failed load offers Try again', async () => {
    const api = socialApi({ [ME]: [failure(500, 'internal'), json({ application: null })] });
    renderApp('/settings/verified', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-VERIFIED-01')).toBeInTheDocument();
    expect(api.count(ME)).toBe(2);
  });
});
