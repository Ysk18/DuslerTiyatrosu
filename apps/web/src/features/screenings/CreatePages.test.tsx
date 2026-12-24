import { fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { failure, json, user } from '../../test/api.ts';
import { parseDateText } from '../../design/index.ts';
import { renderApp } from '../../test/render.tsx';
import { fromLocalInput, toLocalInput } from './format.ts';
import {
  deniz,
  event,
  EVENT,
  inDays,
  night,
  NIGHT,
  room,
  ROOM,
  ROOM_GET,
  screeningsApi,
} from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const NEW_NIGHT = `/rooms/${ROOM}/movie-nights/new`;
const NEW_EVENT = `/rooms/${ROOM}/film-events/new`;
const local = (days: number, hour: number) => {
  const date = new Date();
  date.setDate(date.getDate() + days);
  date.setHours(hour, 0, 0, 0);
  return toLocalInput(date);
};

/** Types a `datetime-local` value into a date field (C-DATE-TIME-FIELD reads it with its time). */
function type(testId: string, value: string) {
  fireEvent.change(screen.getByTestId(testId), { target: { value } });
}

/** What a date-time field shows, as a `datetime-local` value. */
function shown(testId: string): string {
  const date = (screen.getByTestId(testId) as HTMLInputElement).value;
  const time = (screen.getByTestId(`${testId}-time`) as HTMLInputElement).value;
  const parsed = parseDateText(date);
  return parsed ? `${parsed.date}T${time}` : '';
}

describe('W-NIGHT-03 · Create Movie Night', () => {
  test('a guest is sent to log in first', async () => {
    screeningsApi();
    const router = renderApp(NEW_NIGHT);
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
  });

  test('the form names the room, starts with the default times and the time zone', async () => {
    screeningsApi();
    renderApp(NEW_NIGHT, { as: user() });

    expect(await screen.findByText('In Slow Cinema Club')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'New Movie Night' })).toBeInTheDocument();
    expect(shown('W-NIGHT-03.starts')).toBe(local(2, 21));
    // The evening before, 23:00 (22 hours before the start).
    expect(shown('W-NIGHT-03.deadline')).toBe(local(1, 23));
    expect(screen.getAllByText(/^Your time zone: /)).toHaveLength(2);
    expect(screen.getByTestId('W-NIGHT-03.starts')).toHaveAttribute(
      'data-max',
      expect.stringMatching(/^\d{4}-\d{2}-\d{2}T23:59$/),
    );
  });

  test('it is a dialog over its room, and Cancel goes back to the room (WSO-040)', async () => {
    screeningsApi({
      [`GET /api/rooms/${ROOM}/messages`]: json([]),
      [`GET /api/rooms/${ROOM}/members`]: json([]),
      'GET /api/rooms/mine': json([]),
    });
    const router = renderApp(NEW_NIGHT, { as: user() });

    const dialog = await screen.findByRole('dialog', { name: 'New Movie Night' });
    expect(await screen.findByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slow Cinema Club');
    expect(dialog).toHaveTextContent('0 / 80');
    expect(dialog).toHaveTextContent("We'll suggest up to 5 films for this group.");
    fireEvent.click(screen.getByTestId('W-NIGHT-03.cancel'));
    await waitFor(() => expect(router.state.location.pathname).toBe(`/rooms/${ROOM}`));
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(screen.getByTestId('W-CHAT-07.room-name')).toBeInTheDocument();
  });

  test('Create sends the night and opens it', async () => {
    const calls = screeningsApi({ 'POST /api/movie-nights': json(night(), 201) });
    const router = renderApp(NEW_NIGHT, { as: user() });

    await screen.findByTestId('W-NIGHT-03');
    type('W-NIGHT-03.title', '  Friday Kaurismäki?  ');
    type('W-NIGHT-03.starts', local(4, 20));
    type('W-NIGHT-03.deadline', local(3, 18));
    fireEvent.click(screen.getByTestId('W-NIGHT-03.create'));

    await waitFor(() => expect(router.state.location.pathname).toBe(`/movie-nights/${NIGHT}`));
    expect(calls.bodies('POST /api/movie-nights')).toEqual([
      {
        room: ROOM,
        title: 'Friday Kaurismäki?',
        starts_at: fromLocalInput(local(4, 20)),
        voting_deadline: fromLocalInput(local(3, 18)),
      },
    ]);
  });

  test('moving the start moves the default deadline with it', async () => {
    screeningsApi();
    renderApp(NEW_NIGHT, { as: user() });

    await screen.findByTestId('W-NIGHT-03');
    type('W-NIGHT-03.starts', local(6, 21));
    expect(shown('W-NIGHT-03.deadline')).toBe(local(5, 23));
  });

  test('a deadline after the start is refused under the deadline, nothing is sent', async () => {
    const calls = screeningsApi();
    renderApp(NEW_NIGHT, { as: user() });

    await screen.findByTestId('W-NIGHT-03');
    type('W-NIGHT-03.deadline', local(2, 22));
    fireEvent.click(screen.getByTestId('W-NIGHT-03.create'));

    expect(await screen.findByTestId('W-NIGHT-03.deadline-error')).toHaveTextContent(
      'Voting has to close before the night starts.',
    );
    expect(screen.getByTestId('W-NIGHT-03.deadline')).toHaveAttribute('aria-invalid', 'true');
    expect(calls.count('POST /api/movie-nights')).toBe(0);
  });

  test('a start in the past asks for a time in the future', async () => {
    screeningsApi();
    renderApp(NEW_NIGHT, { as: user() });

    await screen.findByTestId('W-NIGHT-03');
    type('W-NIGHT-03.starts', local(-1, 21));
    type('W-NIGHT-03.deadline', local(-2, 21));
    fireEvent.click(screen.getByTestId('W-NIGHT-03.create'));

    expect(await screen.findByTestId('W-NIGHT-03.starts-error')).toHaveTextContent(
      'Pick a time in the future.',
    );
  });

  test('the server refusing a start too far ahead says so under the start', async () => {
    screeningsApi({
      'POST /api/movie-nights': failure(
        422,
        'validation',
        'The start can be at most 180 days ahead.',
      ),
    });
    renderApp(NEW_NIGHT, { as: user() });

    await screen.findByTestId('W-NIGHT-03');
    fireEvent.click(screen.getByTestId('W-NIGHT-03.create'));
    expect(await screen.findByTestId('W-NIGHT-03.starts-error')).toHaveTextContent(
      'Pick a start within the next 180 days.',
    );
  });

  test('too many tries count down on the button', async () => {
    screeningsApi({
      'POST /api/movie-nights': failure(429, 'rate_limited', 'slow down', { 'Retry-After': '42' }),
    });
    renderApp(NEW_NIGHT, { as: user() });

    await screen.findByTestId('W-NIGHT-03');
    fireEvent.click(screen.getByTestId('W-NIGHT-03.create'));
    expect(await screen.findByText(/Try again in 0:4\d/)).toBeInTheDocument();
  });

  test('in a private conversation it is a night for the two of us', async () => {
    screeningsApi({
      [ROOM_GET]: json(room({ kind: 'direct', name: null })),
      [`GET /api/rooms/${ROOM}/members`]: json([
        { user: { id: 'u-ada', username: 'ada', verified: false }, role: 'member' },
        { user: deniz, role: 'member' },
      ]),
    });
    renderApp(NEW_NIGHT, { as: user() });

    expect(await screen.findByText('With deniz')).toBeInTheDocument();
    expect(screen.getByTestId('W-NIGHT-03.create')).toBeInTheDocument();
  });

  test('a room I cannot see is not found, never a form', async () => {
    screeningsApi({ [ROOM_GET]: failure(404, 'not_found') });
    renderApp(NEW_NIGHT, { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NIGHT-03.create')).toBeNull();
  });
});

describe('W-EVENT-01 · Create Film Event', () => {
  const SEARCH = 'GET /api/films?q=kairo';
  const results = json({
    films: [
      {
        id: 37180,
        title: 'Kairo',
        original_title: 'Kairo',
        genres: ['Horror'],
        poster_path: null,
        release_year: 2001,
      },
    ],
    page: 1,
    has_more: false,
  });

  async function fill() {
    await screen.findByTestId('W-EVENT-01');
    type('W-EVENT-01.film.query', 'kairo');
    fireEvent.click(screen.getByTestId('W-EVENT-01.film.search'));
    fireEvent.click(await screen.findByTestId('W-EVENT-01.film.result-37180'));
    type('W-EVENT-01.starts', local(10, 20));
    type('W-EVENT-01.venue-name', 'Kadıköy Sineması, Hall 1');
    type('W-EVENT-01.venue-address', 'Bahariye Cd. 23, Kadıköy');
  }

  test('search a film, fill the screening and create it', async () => {
    const calls = screeningsApi({
      [SEARCH]: results,
      'POST /api/film-events': json(event(), 201),
    });
    const router = renderApp(NEW_EVENT, { as: user() });

    await fill();
    expect(screen.getByTestId('W-EVENT-01.film.chosen')).toHaveTextContent('Kairo (2001)');
    type('W-EVENT-01.ticket-url', 'https://tickets.example/kairo');
    type('W-EVENT-01.note', 'Doors 20:30.');
    fireEvent.click(screen.getByTestId('W-EVENT-01.create'));

    await waitFor(() => expect(router.state.location.pathname).toBe(`/film-events/${EVENT}`));
    expect(calls.bodies('POST /api/film-events')).toEqual([
      {
        room: ROOM,
        film: 37180,
        starts_at: fromLocalInput(local(10, 20)),
        venue_name: 'Kadıköy Sineması, Hall 1',
        venue_address: 'Bahariye Cd. 23, Kadıköy',
        ticket_url: 'https://tickets.example/kairo',
        festival_url: null,
        note: 'Doors 20:30.',
      },
    ]);
  });

  test('the date offers a year at most', async () => {
    screeningsApi();
    renderApp(NEW_EVENT, { as: user() });

    const starts = await screen.findByTestId('W-EVENT-01.starts');
    const max = new Date(starts.getAttribute('data-max') ?? '');
    const days = (max.getTime() - Date.now()) / 86_400_000;
    expect(days).toBeGreaterThan(364);
    expect(days).toBeLessThan(366.1);
  });

  test('an http:// link is refused under the field, nothing is sent', async () => {
    const calls = screeningsApi({ [SEARCH]: results });
    renderApp(NEW_EVENT, { as: user() });

    await fill();
    type('W-EVENT-01.ticket-url', 'http://biletinial.example/kairo');
    fireEvent.click(screen.getByTestId('W-EVENT-01.create'));
    expect(await screen.findByTestId('W-EVENT-01.ticket-url-error')).toHaveTextContent(
      'Use a secure https:// link',
    );
    expect(calls.count('POST /api/film-events')).toBe(0);
  });

  test('a blocked site is refused under the link', async () => {
    screeningsApi({
      [SEARCH]: results,
      'POST /api/film-events': failure(422, 'validation', 'This text links to a blocked site.'),
    });
    renderApp(NEW_EVENT, { as: user() });

    await fill();
    type('W-EVENT-01.ticket-url', 'https://blocked.example/kairo');
    fireEvent.click(screen.getByTestId('W-EVENT-01.create'));
    expect(await screen.findByTestId('W-EVENT-01.ticket-url-error')).toHaveTextContent(
      'This site is blocked',
    );
  });

  test('the venue placeholder does not look like a filled-in value (RR-066)', async () => {
    screeningsApi({});
    renderApp(NEW_EVENT, { as: user() });
    expect(await screen.findByTestId('W-EVENT-01.venue-name')).toHaveAttribute(
      'placeholder',
      'Cinema or venue name',
    );
  });

  test('without a film or a venue it says what is missing', async () => {
    const calls = screeningsApi();
    renderApp(NEW_EVENT, { as: user() });

    await screen.findByTestId('W-EVENT-01');
    fireEvent.click(screen.getByTestId('W-EVENT-01.create'));
    expect(await screen.findByTestId('W-EVENT-01.film-error')).toHaveTextContent('Choose a film.');
    expect(screen.getByTestId('W-EVENT-01.venue-name-error')).toHaveTextContent(
      'Enter the venue name.',
    );
    expect(calls.count('POST /api/film-events')).toBe(0);
  });

  test('a private conversation has no Film Events', async () => {
    screeningsApi({ [ROOM_GET]: json(room({ kind: 'direct', name: null })) });
    renderApp(NEW_EVENT, { as: user() });

    expect(await screen.findByText('Film Events can be created in rooms.')).toBeInTheDocument();
    expect(screen.queryByTestId('W-EVENT-01.create')).toBeNull();
  });

  test('a room I cannot see is not found', async () => {
    screeningsApi({ [ROOM_GET]: failure(404, 'not_found') });
    renderApp(NEW_EVENT, { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a long venue name without spaces stays in the form at 360 px', async () => {
    screeningsApi({ [SEARCH]: results, 'POST /api/film-events': json(event(), 201) });
    renderApp(NEW_EVENT, { as: user(), width: 360 });

    await screen.findByTestId('W-EVENT-01');
    const long = 'Kadıköysinemasıhallonewithaverylongnamewithoutspaces';
    type('W-EVENT-01.venue-name', long);
    expect(screen.getByTestId('W-EVENT-01.venue-name')).toHaveValue(long);
    expect(inDays(1)).toBeTruthy();
  });
});
