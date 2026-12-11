import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { fakeSockets } from '../../test/fakeSocket.ts';
import { screeningsRoutes } from './routes.tsx';
import {
  failure,
  fakeApi,
  festivalEvent,
  inTurn,
  json,
  noContent,
  sequence,
  ticket,
  TICKET,
} from './testing.ts';

const EVENT = 'GET /api/film-events/e-atlas';

function renderEvent() {
  const router = createMemoryRouter(screeningsRoutes, {
    initialEntries: ['/film-events/e-atlas'],
  });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => {
  signIn('token');
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date('2026-12-01T12:00:00Z'));
});
afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test('asks a signed-out visitor to log in', () => {
  signOutLocally();
  fakeApi({});

  renderEvent();

  expect(screen.getByText('Log in to see this Film Event.')).toBeInTheDocument();
});

test('an event the viewer may not see is not available', async () => {
  fakeApi({ [EVENT]: failure(404, 'not_found', 'Not found.') });

  renderEvent();

  expect(await screen.findByText('This Film Event is not available.')).toBeInTheDocument();
});

test('shows the film, the venue, the links and who is going', async () => {
  fakeApi({ [EVENT]: json(festivalEvent) });

  renderEvent();

  const page = await screen.findByTestId('W-EVENT-02');
  expect(within(page).getByRole('heading', { name: 'Winter Sleep' })).toBeInTheDocument();
  expect(within(page).getByText('Atlas 1948')).toBeInTheDocument();
  expect(within(page).getByText('İstiklal Cd. 131, Beyoğlu')).toBeInTheDocument();
  expect(within(page).getByText('Meet at the entrance.')).toBeInTheDocument();
  const ticket = within(page).getByRole('link', { name: 'Tickets (opens in a new tab)' });
  expect(ticket).toHaveAttribute('href', 'https://biletinial.com/atlas');
  expect(ticket).toHaveAttribute('rel', 'noopener noreferrer');
  expect(
    within(page).getByRole('link', { name: 'Festival page (opens in a new tab)' }),
  ).toHaveAttribute('href', 'https://film.iksv.org/en');
  expect(within(page).getByText('3 going')).toBeInTheDocument();
  const going = within(page).getByRole('list', { name: 'Going' });
  expect(within(going).getByLabelText('Verified')).toBeInTheDocument();
  expect(within(page).getByTestId('W-EVENT-02.ticket')).toBeChecked();
});

test('a member says they are going, then marks a ticket', async () => {
  const outsider = { ...festivalEvent, me: { going: false, has_ticket: false, can_manage: false } };
  const going = { ...outsider, me: { going: true, has_ticket: false, can_manage: false } };
  const calls = fakeApi({
    [EVENT]: sequence(json(outsider), sequence(json(going), json(festivalEvent))),
    'PUT /api/film-events/e-atlas/participation': noContent(),
    'PUT /api/film-events/e-atlas/ticket': noContent(),
  });
  const user = userEvent.setup();

  renderEvent();
  expect(await screen.findByTestId('W-EVENT-02')).toBeInTheDocument();
  expect(screen.queryByTestId('W-EVENT-02.ticket')).not.toBeInTheDocument();
  await user.click(screen.getByTestId('W-EVENT-02.going'));
  await user.click(await screen.findByTestId('W-EVENT-02.ticket'));

  expect(calls.keys()).toEqual(
    expect.arrayContaining([
      'PUT /api/film-events/e-atlas/participation',
      'PUT /api/film-events/e-atlas/ticket',
    ]),
  );
});

test('leaving says the ticket card goes too', async () => {
  const calls = fakeApi({
    [EVENT]: json(festivalEvent),
    'DELETE /api/film-events/e-atlas/participation': noContent(),
  });
  const user = userEvent.setup();

  renderEvent();
  await user.click(await screen.findByTestId('W-EVENT-02.not-going'));

  expect(calls.keys()).toContain('DELETE /api/film-events/e-atlas/participation');
});

test('the creator changes the venue and removes a link', async () => {
  const calls = fakeApi({
    [EVENT]: json(festivalEvent),
    'PATCH /api/film-events/e-atlas': json({
      ...festivalEvent,
      venue_name: 'Atlas',
      changed: true,
    }),
  });
  const user = userEvent.setup();

  renderEvent();
  await user.click(await screen.findByRole('button', { name: 'Change event' }));
  const venue = screen.getByLabelText('Venue name');
  await user.clear(venue);
  await user.type(venue, 'Atlas');
  await user.clear(screen.getByLabelText('Festival link (optional)'));
  await user.click(screen.getByRole('button', { name: 'Save changes' }));

  const body = calls.bodyOf('PATCH /api/film-events/e-atlas') as Record<string, unknown>;
  expect(body.venue_name).toBe('Atlas');
  expect(body.festival_url).toBeNull();
  expect(body.ticket_url).toBe('https://biletinial.com/atlas');
  expect(await screen.findByText('Changed')).toBeInTheDocument();
});

test('an http link is refused before sending', async () => {
  const calls = fakeApi({ [EVENT]: json(festivalEvent) });
  const user = userEvent.setup();

  renderEvent();
  await user.click(await screen.findByRole('button', { name: 'Change event' }));
  const ticket = screen.getByLabelText('Ticket link (optional)');
  await user.clear(ticket);
  await user.type(ticket, 'http://tickets.example');
  await user.click(screen.getByRole('button', { name: 'Save changes' }));

  expect(screen.getByRole('alert')).toHaveTextContent('Use a secure https:// link');
  expect(calls.keys()).toEqual([EVENT]);
});

test('the creator cancels after confirming', async () => {
  const calls = fakeApi({
    [EVENT]: json(festivalEvent),
    'POST /api/film-events/e-atlas/cancel': json({ ...festivalEvent, cancelled: 'creator' }),
  });
  const user = userEvent.setup();

  renderEvent();
  await user.click(await screen.findByRole('button', { name: 'Cancel event' }));
  const dialog = screen.getByRole('dialog', { name: 'Cancel this event?' });
  expect(dialog).toHaveTextContent('Participants will be told, and ticket cards are removed.');
  await user.click(within(dialog).getByRole('button', { name: 'Cancel event' }));

  expect(calls.keys()).toContain('POST /api/film-events/e-atlas/cancel');
  expect(await screen.findByText('This event was cancelled.')).toBeInTheDocument();
});

test('a started event can no longer be joined or changed', async () => {
  vi.setSystemTime(new Date('2026-12-12T18:00:00Z'));
  // A token from eleven days ago would be refreshed by the live connection, and refused here.
  signIn('token');
  fakeApi({
    [EVENT]: json({ ...festivalEvent, me: { going: false, has_ticket: false, can_manage: true } }),
  });

  renderEvent();

  expect(await screen.findByText('This event has started.')).toBeInTheDocument();
  expect(screen.queryByTestId('W-EVENT-02.going')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Change event' })).not.toBeInTheDocument();
});

test('a member who does not manage the event reports it (W-EVENT-02)', async () => {
  const calls = fakeApi({
    [EVENT]: json({
      ...festivalEvent,
      me: { going: true, has_ticket: false, can_manage: false, can_report: true },
    }),
    'POST /api/reports': noContent(),
  });
  const user = userEvent.setup();

  renderEvent();
  await user.click(await screen.findByTestId('W-EVENT-02.more'));
  await user.click(screen.getByTestId('W-EVENT-02.more.report'));
  const dialog = screen.getByRole('dialog', { name: 'Report Film Event' });
  expect(within(dialog).getByText('Winter Sleep at Atlas 1948')).toBeInTheDocument();
  await user.click(within(dialog).getByRole('radio', { name: 'Harassment' }));
  await user.click(within(dialog).getByTestId('W-SAFETY-03.send'));

  expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
  expect(calls.bodyOf('POST /api/reports')).toEqual({
    target: { kind: 'film_event', id: 'e-atlas' },
    reason: 'harassment',
    comment: null,
  });
});

test('whoever manages the event gets no Report entry (FR-02.11)', async () => {
  fakeApi({ [EVENT]: json(festivalEvent) });

  renderEvent();

  await screen.findByTestId('W-EVENT-02');
  expect(screen.queryByTestId('W-EVENT-02.more')).not.toBeInTheDocument();
});

test('the creator gets no Report entry once the event is cancelled (FR-02.11)', async () => {
  // #211 review: `can_manage` is false on a cancelled or started event, but it is still the
  // creator's own.
  fakeApi({
    [EVENT]: json({
      ...festivalEvent,
      cancelled: 'creator',
      me: { going: true, has_ticket: true, can_manage: false, can_report: false },
    }),
  });

  renderEvent();

  await screen.findByTestId('W-EVENT-02');
  expect(screen.queryByTestId('W-EVENT-02.more')).not.toBeInTheDocument();
});

test('reloads when the room says this event changed (J3), not for another event', async () => {
  const sockets = fakeSockets();
  const moved = { ...festivalEvent, venue_name: 'Kadıköy Sineması', changed: true };
  const event = inTurn(festivalEvent, festivalEvent, moved);
  fakeApi({ [EVENT]: event, [TICKET]: ticket() });

  renderEvent();
  await screen.findByTestId('W-EVENT-02');
  await waitFor(() => expect(sockets.all()).toHaveLength(1));
  act(() => sockets.last().open());
  await waitFor(() => expect(event.served()).toBe(2));

  act(() => {
    sockets.last().receive({ type: 'screenings.event_updated', data: { id: 'e-other' } });
    sockets.last().receive({ type: 'screenings.night_updated', data: { id: 'e-atlas' } });
  });
  expect(event.served()).toBe(2);

  act(() => sockets.last().receive({ type: 'screenings.event_updated', data: { id: 'e-atlas' } }));
  expect(await screen.findByText('Kadıköy Sineması')).toBeInTheDocument();
});
