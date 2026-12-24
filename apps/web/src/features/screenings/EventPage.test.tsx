import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { fakeSockets } from '../../test/fakeSocket.ts';
import { photo, photoIn, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';
import { clock } from './format.ts';
import { deniz, event, EVENT, EVENT_GET, inDays, ROOM, screeningsApi, selin } from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const PAGE = `/film-events/${EVENT}`;
const base = `/api/film-events/${EVENT}`;
const going = {
  going: true,
  has_ticket: false,
  can_manage: false,
  can_edit_texts: false,
  can_report: true,
};
const ticket = { ...going, has_ticket: true };

describe('W-EVENT-02 · Film Event detail', () => {
  test('a guest is asked to log in', async () => {
    screeningsApi({ [EVENT_GET]: json(event()) });
    renderApp(PAGE);

    expect(await screen.findByTestId('W-EVENT-02.guest')).toBeInTheDocument();
  });

  test('an event I cannot see is not found', async () => {
    screeningsApi({ [EVENT_GET]: failure(404, 'not_found') });
    renderApp(PAGE, { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('the ticket card, the note, the links and who is going; everything links', async () => {
    screeningsApi({ [EVENT_GET]: json(event()) });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-EVENT-02');
    expect(await within(root).findByText('In Slow Cinema Club')).toBeInTheDocument();
    expect(screen.getByTestId('W-EVENT-02.back')).toHaveAttribute('href', `/rooms/${ROOM}`);
    const card = screen.getByTestId('W-EVENT-02.card');
    expect(within(card).getByRole('heading', { name: 'Kairo' })).toBeInTheDocument();
    expect(
      within(card).getByText('Caferağa, Bahariye Cd. No: 23, Kadıköy, İstanbul'),
    ).toBeInTheDocument();
    expect(screen.getByTestId('W-EVENT-02.note')).toHaveTextContent('Restored 4K print');
    const ticketLink = screen.getByTestId('W-EVENT-02.ticket-link');
    expect(ticketLink).toHaveAttribute('href', 'https://tickets.example/kairo');
    expect(ticketLink).toHaveAttribute('target', '_blank');
    expect(ticketLink).toHaveAttribute('rel', expect.stringContaining('noopener'));
    expect(screen.getByTestId('W-EVENT-02.festival-link')).toHaveAttribute(
      'href',
      'https://festival.example/kairo',
    );
    expect(screen.getByText('2 GOING')).toBeInTheDocument();
    expect(
      within(screen.getByTestId('W-EVENT-02.people')).getByRole('link', { name: /deniz/ }),
    ).toHaveAttribute('href', '/u/deniz');
    // Decision 5: no "Add to calendar" and no "Open in maps" in this version.
    expect(screen.queryByText(/Add to calendar/)).toBeNull();
    expect(screen.queryByText(/Venue on map/)).toBeNull();
  });

  test('Going, I have a ticket, then Leave (the acceptance flow)', async () => {
    const calls = screeningsApi({
      [EVENT_GET]: [
        json(event()),
        json(event({ me: going, going_count: 3 })),
        json(event({ me: ticket, going_count: 3 })),
        json(event()),
      ],
      [`PUT ${base}/participation`]: empty(204),
      [`PUT ${base}/ticket`]: empty(204),
      [`DELETE ${base}/participation`]: empty(204),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.going'));
    const toggle = await screen.findByTestId('W-EVENT-02.ticket');
    expect(screen.getByTestId('W-EVENT-02.not-going')).toBeInTheDocument();
    fireEvent.click(toggle);
    expect(await screen.findByText('Ticket card added to Home')).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByTestId('W-EVENT-02.ticket')).toHaveAttribute('aria-pressed', 'true'),
    );
    fireEvent.click(screen.getByTestId('W-EVENT-02.not-going'));
    expect(await screen.findByTestId('W-EVENT-02.going')).toBeInTheDocument();
    expect(calls.count(`PUT ${base}/participation`)).toBe(1);
    expect(calls.count(`PUT ${base}/ticket`)).toBe(1);
    expect(calls.count(`DELETE ${base}/participation`)).toBe(1);
  });

  test('the creator edits the event with its current values', async () => {
    const calls = screeningsApi({
      [EVENT_GET]: json(
        event({ me: { ...going, can_manage: true, can_edit_texts: true, can_report: false } }),
      ),
      [`PATCH ${base}`]: json(event({ venue_name: 'Kadıköy Sineması, Hall 2', changed: true })),
    });
    renderApp(PAGE, { as: user() });

    expect(screen.queryByTestId('W-EVENT-02.more')).toBeNull();
    fireEvent.click(await screen.findByTestId('W-EVENT-02.edit'));
    const dialog = await screen.findByTestId('W-EVENT-02.edit-dialog');
    expect(within(dialog).getByTestId('W-EVENT-02.edit-dialog.venue-name')).toHaveValue(
      'Kadıköy Sineması, Hall 1',
    );
    fireEvent.change(within(dialog).getByTestId('W-EVENT-02.edit-dialog.venue-name'), {
      target: { value: 'Kadıköy Sineması, Hall 2' },
    });
    fireEvent.click(within(dialog).getByTestId('W-EVENT-02.edit-dialog.save'));
    await waitFor(() => expect(calls.count(`PATCH ${base}`)).toBe(1));
    expect(calls.bodies(`PATCH ${base}`)[0]).toMatchObject({
      venue_name: 'Kadıköy Sineması, Hall 2',
      venue_address: 'Caferağa, Bahariye Cd. No: 23, Kadıköy, İstanbul',
      ticket_url: 'https://tickets.example/kairo',
      festival_url: 'https://festival.example/kairo',
    });
    expect(await screen.findByText('Kadıköy Sineması, Hall 2')).toBeInTheDocument();
  });

  test('a room moderator sees the texts read-only and still moves the event (#440, SR-24)', async () => {
    const calls = screeningsApi({
      [EVENT_GET]: json(event({ me: { ...going, can_manage: true } })),
      [`PATCH ${base}`]: json(event({ changed: true })),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.edit'));
    const dialog = await screen.findByTestId('W-EVENT-02.edit-dialog');
    expect(within(dialog).getByTestId('W-EVENT-02.edit-dialog.creator-only')).toHaveTextContent(
      'Only the creator can change the venue, the links and the note.',
    );
    for (const field of ['venue-name', 'venue-address', 'ticket-url', 'festival-url', 'note']) {
      expect(within(dialog).getByTestId(`W-EVENT-02.edit-dialog.${field}`)).toHaveAttribute(
        'readonly',
      );
    }
    expect(within(dialog).getByTestId('W-EVENT-02.edit-dialog.starts')).not.toHaveAttribute(
      'readonly',
    );
    fireEvent.click(within(dialog).getByTestId('W-EVENT-02.edit-dialog.save'));
    await waitFor(() => expect(calls.count(`PATCH ${base}`)).toBe(1));
    expect(calls.bodies(`PATCH ${base}`)[0]).toMatchObject({
      venue_name: 'Kadıköy Sineması, Hall 1',
      venue_address: 'Caferağa, Bahariye Cd. No: 23, Kadıköy, İstanbul',
    });
  });

  test('the creator gets no read-only note', async () => {
    screeningsApi({
      [EVENT_GET]: json(
        event({ me: { ...going, can_manage: true, can_edit_texts: true, can_report: false } }),
      ),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.edit'));
    const dialog = await screen.findByTestId('W-EVENT-02.edit-dialog');
    expect(within(dialog).queryByTestId('W-EVENT-02.edit-dialog.creator-only')).toBeNull();
    expect(within(dialog).getByTestId('W-EVENT-02.edit-dialog.venue-name')).not.toHaveAttribute(
      'readonly',
    );
  });

  test('Cancel event asks first, then the event shows as cancelled without who is going', async () => {
    const calls = screeningsApi({
      [EVENT_GET]: json(event({ me: { ...going, can_manage: true, can_report: false } })),
      [`POST ${base}/cancel`]: json(event({ cancelled: 'creator' })),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.cancel'));
    const dialog = await screen.findByTestId('W-EVENT-02.cancel-dialog');
    expect(
      within(dialog).getByText('Participants will be told, and ticket cards are removed.'),
    ).toBeInTheDocument();
    fireEvent.click(within(dialog).getByTestId('W-EVENT-02.cancel-dialog.confirm'));
    expect(await screen.findByText('CANCELLED')).toBeInTheDocument();
    expect(screen.queryByTestId('W-EVENT-02.people')).toBeNull();
    expect(screen.queryByTestId('W-EVENT-02.going')).toBeNull();
    expect(calls.bodies(`POST ${base}/cancel`)).toEqual([{}]);
  });

  test('the creator may add a note to the cancel; the banner quotes it (BG-SCR-06)', async () => {
    const creator = { id: user().id, username: 'ada', verified: false };
    const note = 'The print did not arrive.';
    const calls = screeningsApi({
      [EVENT_GET]: json(
        event({
          created_by: creator,
          created_by_name: 'ada',
          me: { ...going, can_manage: true, can_report: false },
        }),
      ),
      [`POST ${base}/cancel`]: json(
        event({
          created_by: creator,
          created_by_name: 'ada',
          cancelled: 'creator',
          cancelled_by: creator,
          cancelled_by_name: 'ada',
          cancel_note: note,
        }),
      ),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.cancel'));
    const dialog = await screen.findByTestId('W-EVENT-02.cancel-dialog');
    fireEvent.change(within(dialog).getByTestId('W-EVENT-02.cancel-dialog.note'), {
      target: { value: note },
    });
    fireEvent.click(within(dialog).getByTestId('W-EVENT-02.cancel-dialog.confirm'));
    const banner = await screen.findByTestId('W-EVENT-02.cancelled');
    expect(banner).toHaveTextContent('ada cancelled it.');
    expect(within(banner).getByTestId('W-EVENT-02.cancelled.cancel-note')).toHaveTextContent(
      `"${note}" · ada`,
    );
    expect(calls.bodies(`POST ${base}/cancel`)).toEqual([{ note }]);
  });

  test("a room moderator cancelling the creator's event gets no note field (BG-SCR-06)", async () => {
    screeningsApi({
      [EVENT_GET]: [json(event({ me: { ...going, can_manage: true, can_report: false } }))],
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.cancel'));
    const dialog = await screen.findByTestId('W-EVENT-02.cancel-dialog');
    expect(within(dialog).queryByTestId('W-EVENT-02.cancel-dialog.note')).toBeNull();
  });

  test('a cancelled event names the room moderator who cancelled it (BG-SCR-06)', async () => {
    screeningsApi({
      [EVENT_GET]: json(
        event({
          cancelled: 'room_moderator',
          cancelled_by: { id: 'u-selin', username: 'selin', verified: false },
          cancelled_by_name: 'selin',
        }),
      ),
    });
    renderApp(PAGE, { as: user() });

    const banner = await screen.findByTestId('W-EVENT-02.cancelled');
    expect(banner).toHaveTextContent('selin cancelled it.');
    expect(within(banner).queryByTestId('W-EVENT-02.cancelled.cancel-note')).toBeNull();
  });

  test('a member who does not manage it can report it from ⋯', async () => {
    screeningsApi({ [EVENT_GET]: json(event()) });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-EVENT-02.more'));
    expect(await screen.findByTestId('W-EVENT-02.more.report')).toHaveTextContent(
      'Report Film Event',
    );
  });

  test('changed while open: the page updates in place with a banner', async () => {
    const sockets = fakeSockets();
    const moved = inDays(6);
    screeningsApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't', expires_in: 30 }),
      [EVENT_GET]: [
        json(event({ me: ticket })),
        json(event({ me: ticket, starts_at: moved, changed: true })),
      ],
    });
    renderApp(PAGE, { as: user() });

    await screen.findByTestId('W-EVENT-02');
    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    act(() => sockets.last().open());
    act(() => sockets.last().receive({ type: 'screenings.event_updated', data: { id: EVENT } }));
    expect(await screen.findByTestId('W-EVENT-02.changed')).toHaveTextContent(
      `Time changed to ${clock(moved)}`,
    );
  });

  test('time and venue changed together: both are named, with the old venue (WSO-034)', async () => {
    const sockets = fakeSockets();
    const moved = inDays(6);
    screeningsApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't', expires_in: 30 }),
      [EVENT_GET]: [
        json(event({ me: ticket, venue_name: 'Hall 1' })),
        json(event({ me: ticket, venue_name: 'Rexx Hall', starts_at: moved, changed: true })),
      ],
    });
    renderApp(PAGE, { as: user() });

    await screen.findByTestId('W-EVENT-02');
    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    act(() => sockets.last().open());
    act(() => sockets.last().receive({ type: 'screenings.event_updated', data: { id: EVENT } }));
    const banner = await screen.findByTestId('W-EVENT-02.changed');
    expect(banner).toHaveTextContent(`Time changed to ${clock(moved)} · Venue changed just now.`);
    expect(banner).toHaveTextContent('Now at Rexx Hall (was Hall 1).');
    expect(banner).toHaveTextContent('Your ticket card is updated.');
  });

  test('a past event counts who went, not who is going (WSO-037)', async () => {
    screeningsApi({ [EVENT_GET]: json(event({ starts_at: inDays(-4) })) });
    renderApp(PAGE, { as: user() });

    await screen.findByTestId('W-EVENT-02.people');
    expect(screen.getByRole('heading', { name: '2 WENT' })).toBeInTheDocument();
    expect(screen.getByRole('list', { name: 'Who went' })).toBeInTheDocument();
    expect(screen.queryByText(/GOING/)).toBeNull();
  });

  test('who cancelled it and the note are said once (WSO-038)', async () => {
    const cancelled = event({ cancelled: 'creator', cancel_note: 'Hall flooded' });
    screeningsApi({ [EVENT_GET]: json(cancelled) });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-EVENT-02');
    expect(within(root).getAllByText(/Hall flooded/)).toHaveLength(1);
    expect(within(root).getAllByText(/deniz cancelled it|Cancelled by deniz/)).toHaveLength(1);
  });

  test('a marked ticket is green with a filled check (WSO-035)', async () => {
    screeningsApi({ [EVENT_GET]: json(event({ me: ticket })) });
    renderApp(PAGE, { as: user() });

    const mark = await screen.findByTestId('W-EVENT-02.ticket');
    expect(mark).toHaveClass('bg-success-container', 'text-success-text');
    expect(mark).not.toHaveClass('bg-surface-2');
    expect(mark).not.toHaveClass('text-text-primary');
  });

  test('cancelled while open: the banner says who cancelled it and that the ticket card went', async () => {
    const sockets = fakeSockets();
    screeningsApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't', expires_in: 30 }),
      [EVENT_GET]: [json(event({ me: ticket })), json(event({ me: ticket, cancelled: 'creator' }))],
    });
    renderApp(PAGE, { as: user() });

    await screen.findByTestId('W-EVENT-02');
    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    act(() => sockets.last().open());
    act(() => sockets.last().receive({ type: 'screenings.event_updated', data: { id: EVENT } }));
    const banner = await screen.findByTestId('W-EVENT-02.cancelled');
    expect(banner).toHaveTextContent('This event was cancelled.');
    expect(banner).toHaveTextContent('deniz cancelled it. Your ticket card was removed from Home.');
  });

  test('a long venue without spaces wraps at 360 px', async () => {
    const long = 'Kadıköysinemasıhallonewithaverylongnamewithoutspacesatall';
    screeningsApi({ [EVENT_GET]: json(event({ venue_name: long })) });
    renderApp(PAGE, { as: user(), width: 360 });

    const venue = await screen.findByText(long);
    expect(venue.closest('span')?.className).toContain('[overflow-wrap:anywhere]');
  });
});

describe('W-EVENT-02 · photos of the people (#483)', () => {
  test('a person with a photo I may see shows it; the others keep their initials', async () => {
    screeningsApi({
      [EVENT_GET]: json(event({ going: [{ ...deniz, photo_version: 'v1' }, selin] })),
      'GET /api/profiles/deniz/photo?v=v1': photo,
    });
    photoUrls();
    renderApp(PAGE, { as: user() });

    const people = await screen.findByTestId('W-EVENT-02.people');
    const denizChip = within(people).getByRole('link', { name: /deniz/ });
    await waitFor(() => expect(photoIn(denizChip)).toHaveAttribute('src', 'blob:photo'));
    const selinChip = within(people).getByRole('link', { name: /selin/ });
    expect(photoIn(selinChip)).toBeNull();
    expect(selinChip).toHaveTextContent(/^SE/);
  });
});
