import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { photo, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';
import { dayTime, fullDayTime } from './format.ts';
import {
  candidate,
  cure,
  deniz,
  event,
  EVENT,
  inDays,
  inHours,
  night,
  NIGHT,
  page,
  perfectDays,
  room,
  ROOM,
  ROOM_GET,
  screeningsApi,
  selin,
} from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const NIGHTS = `GET /api/rooms/${ROOM}/movie-nights`;
const EVENTS = `GET /api/rooms/${ROOM}/film-events`;
const PLANS = `/rooms/${ROOM}/plans`;

function plans(
  nights: ReturnType<typeof night>[] = [night()],
  events: ReturnType<typeof event>[] = [event()],
  routes = {},
) {
  return screeningsApi({
    [NIGHTS]: json(page(nights)),
    [EVENTS]: json(page(events)),
    ...routes,
  });
}

describe("W-NIGHT-01 / W-NIGHT-02 / W-EVENT-03 · a room's nights and events", () => {
  test('a guest is sent to log in and comes back to the plans', async () => {
    plans();
    const router = renderApp(PLANS);
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
    expect(router.state.location.search).toBe(`?next=${encodeURIComponent(PLANS)}`);
  });

  test('the room, the New… choices and the cards of its nights and events', async () => {
    plans();
    renderApp(PLANS, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-01');
    expect(within(root).getByText('In Slow Cinema Club')).toBeInTheDocument();
    expect(within(root).getByTestId('W-NIGHT-02')).toBeInTheDocument();
    expect(screen.getByTestId('W-NIGHT-02.new-movie-night')).toHaveAttribute(
      'href',
      `/rooms/${ROOM}/movie-nights/new`,
    );
    expect(screen.getByTestId('W-NIGHT-02.new-film-event')).toHaveAttribute(
      'href',
      `/rooms/${ROOM}/film-events/new`,
    );
    expect(
      screen.getByText('Movie Night: everyone watches online. Film Event: a real screening.'),
    ).toBeInTheDocument();
    expect(await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`)).toBeInTheDocument();
    expect(screen.getByTestId(`W-EVENT-03.card-${EVENT}`)).toBeInTheDocument();
    expect(screen.getByTestId('W-NIGHT-02.back')).toHaveAttribute('href', `/rooms/${ROOM}`);
  });

  test('a voting night I joined: badge, counters, countdown and Vote to the voting stage', async () => {
    plans();
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByText('VOTING OPEN')).toBeInTheDocument();
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.facts`)).toHaveTextContent(
      '3 going · 1 of 3 voted · 3 films',
    );
    expect(within(card).getByRole('timer')).toHaveTextContent(/Voting closes in 1 d 23 h|2 d/);
    expect(within(card).getByRole('link', { name: 'Sunday double feature?' })).toHaveAttribute(
      'href',
      `/movie-nights/${NIGHT}`,
    );
    expect(screen.getByTestId(`W-NIGHT-01.card-${NIGHT}.vote`)).toHaveAttribute(
      'href',
      `/movie-nights/${NIGHT}?vote=1`,
    );
    expect(screen.getByTestId(`W-NIGHT-01.card-${NIGHT}.details`)).toHaveAttribute(
      'href',
      `/movie-nights/${NIGHT}`,
    );
  });

  test('Join on a night I have not joined joins it and shows the card again', async () => {
    const joined = night();
    const calls = plans([night({ me: { ...joined.me, participant: false } })], [], {
      [NIGHTS]: [
        json(page([night({ me: { ...joined.me, participant: false } })])),
        json(page([joined])),
      ],
      [`PUT /api/movie-nights/${NIGHT}/participation`]: empty(204),
    });
    renderApp(PLANS, { as: user() });

    expect(
      await screen.findByText('Joining refreshes the suggestions nobody has voted on.'),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByTestId(`W-NIGHT-01.card-${NIGHT}.join`));
    expect(await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}.vote`)).toBeInTheDocument();
    expect(calls.count(`PUT /api/movie-nights/${NIGHT}/participation`)).toBe(1);
  });

  test('after the deadline Join is disabled with its reason', async () => {
    const base = night();
    plans([night({ voting_deadline: inHours(-1), me: { ...base.me, participant: false } })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByText('VOTING CLOSED')).toBeInTheDocument();
    const join = within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.join`);
    expect(join).toHaveAttribute('aria-disabled', 'true');
    expect(within(card).getByText('Voting has closed.')).toBeInTheDocument();
  });

  test('a decided night shows the winner as a link to the film', async () => {
    plans([night({ state: 'scheduled', winner: perfectDays, voting_deadline: inHours(-2) })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByText("TONIGHT'S FILM")).toBeInTheDocument();
    expect(within(card).getByRole('link', { name: 'Perfect Days' })).toHaveAttribute(
      'href',
      `/film/${perfectDays.id}`,
    );
  });

  test("a decided night's card counts the winner's yes votes (BG-SCR-04, W-NIGHT-01)", async () => {
    plans([
      night({
        state: 'scheduled',
        winner: perfectDays,
        voting_deadline: inHours(-2),
        participant_count: 7,
        winner_yes: 5,
        decision: 'votes',
      }),
    ]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.facts`)).toHaveTextContent(
      '7 going · 5 yes votes',
    );
  });

  test("a picked film's card does not count yes votes (BG-SCR-04)", async () => {
    plans([
      night({
        state: 'scheduled',
        winner: perfectDays,
        voting_deadline: inHours(-2),
        participant_count: 7,
        winner_yes: 0,
        decision: 'pick',
      }),
    ]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.facts`)).toHaveTextContent(
      '7 going · picked, nobody said yes',
    );
  });

  test('a cancelled night is struck through and says who cancelled it', async () => {
    plans([night({ state: 'cancelled', cancelled: 'creator' })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByText('CANCELLED')).toBeInTheDocument();
    expect(within(card).getByText('Cancelled by deniz')).toBeInTheDocument();
    expect(within(card).queryByTestId(`W-NIGHT-01.card-${NIGHT}.vote`)).toBeNull();
  });

  test("a cancelled night quotes its canceller's note (BG-SCR-06, W-NIGHT-01)", async () => {
    plans([
      night({
        state: 'cancelled',
        cancelled: 'creator',
        cancelled_by: deniz,
        cancelled_by_name: 'deniz',
        cancel_note: 'Half of us are sick, next week!',
      }),
    ]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByText('Cancelled by deniz')).toBeInTheDocument();
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.cancel-note`)).toHaveTextContent(
      '"Half of us are sick, next week!" · deniz',
    );
  });

  test('a room moderator who cancelled is named; hidden, the card says a room moderator', async () => {
    plans([
      night({
        id: 'n-named',
        state: 'cancelled',
        cancelled: 'room_moderator',
        cancelled_by: selin,
        cancelled_by_name: 'selin',
      }),
      night({ id: 'n-hidden', state: 'cancelled', cancelled: 'room_moderator' }),
    ]);
    renderApp(PLANS, { as: user() });

    expect(await screen.findByTestId('W-NIGHT-01.card-n-named')).toHaveTextContent(
      'Cancelled by selin',
    );
    expect(screen.getByTestId('W-NIGHT-01.card-n-hidden')).toHaveTextContent(
      'Cancelled by a room moderator',
    );
  });

  test('a blocked creator who cancelled is still named, without a note (BG-SCR-06)', async () => {
    plans([
      night({
        state: 'cancelled',
        cancelled: 'creator',
        created_by: null,
        created_by_name: 'deniz',
        cancelled_by: null,
        cancelled_by_name: null,
        cancel_note: null,
      }),
    ]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByText('Cancelled by deniz')).toBeInTheDocument();
    expect(within(card).queryByTestId(`W-NIGHT-01.card-${NIGHT}.cancel-note`)).toBeNull();
  });

  test('a moved night says when it was before (BG-SCR-05, UI-082)', async () => {
    const was = inDays(2);
    const now = inDays(3);
    plans([night({ time_changed: true, starts_at: now, previous_starts_at: was })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.time-changed`)).toBeInTheDocument();
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.was`)).toHaveTextContent(
      `Now ${dayTime(now)} (was ${dayTime(was)})`,
    );
  });

  test('a moved night without its previous start shows only the badge', async () => {
    plans([night({ time_changed: true, previous_starts_at: null })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    expect(within(card).getByTestId(`W-NIGHT-01.card-${NIGHT}.time-changed`)).toBeInTheDocument();
    expect(within(card).queryByTestId(`W-NIGHT-01.card-${NIGHT}.was`)).toBeNull();
  });

  test('open nights come first, soonest first; ended and cancelled after them', async () => {
    plans([
      night({ id: 'n-ended', state: 'ended', title: 'Ended one', starts_at: inDays(-3) }),
      night({
        id: 'n-later',
        title: 'Later one',
        starts_at: inDays(9),
        voting_deadline: inDays(8),
      }),
      night({ id: 'n-soon', title: 'Soon one', starts_at: inDays(2), voting_deadline: inDays(1) }),
    ]);
    renderApp(PLANS, { as: user() });

    await screen.findByTestId('W-NIGHT-01.card-n-soon');
    const order = screen
      .getAllByTestId(/^W-NIGHT-01\.card-n-[a-z]+$/)
      .map((card) => card.getAttribute('data-testid'));
    expect(order).toEqual([
      'W-NIGHT-01.card-n-soon',
      'W-NIGHT-01.card-n-later',
      'W-NIGHT-01.card-n-ended',
    ]);
  });

  test('Going, then "I have a ticket" (a toggle), then the ticket page', async () => {
    const going = event({
      me: {
        going: true,
        has_ticket: false,
        can_manage: false,
        can_edit_texts: false,
        can_report: true,
      },
    });
    const ticket = event({
      me: {
        going: true,
        has_ticket: true,
        can_manage: false,
        can_edit_texts: false,
        can_report: true,
      },
    });
    const calls = plans([], [event()], {
      [EVENTS]: [json(page([event()])), json(page([going])), json(page([ticket]))],
      [`PUT /api/film-events/${EVENT}/participation`]: empty(204),
      [`PUT /api/film-events/${EVENT}/ticket`]: empty(204),
    });
    renderApp(PLANS, { as: user() });

    // RR-065: the action says what it does, with no check mark (the check is the badge's).
    const goingButton = await screen.findByTestId(`W-EVENT-03.card-${EVENT}.going`);
    expect(goingButton).toHaveTextContent("I'm going");
    expect(goingButton).not.toHaveTextContent('check');
    fireEvent.click(goingButton);
    const toggle = await screen.findByTestId(`W-EVENT-03.card-${EVENT}.ticket`);
    expect(toggle).toHaveAttribute('aria-pressed', 'false');
    expect(screen.getByText("YOU'RE GOING")).toBeInTheDocument();
    fireEvent.click(toggle);
    await waitFor(() =>
      expect(screen.getByTestId(`W-EVENT-03.card-${EVENT}.ticket`)).toHaveAttribute(
        'aria-pressed',
        'true',
      ),
    );
    expect(screen.getByText('2 going · ticket card on your Home')).toBeInTheDocument();
    const open = screen.getByTestId(`W-EVENT-03.card-${EVENT}.open-ticket`);
    expect(open).toHaveAttribute('href', 'https://tickets.example/kairo');
    expect(open).toHaveAttribute('target', '_blank');
    expect(calls.count(`PUT /api/film-events/${EVENT}/ticket`)).toBe(1);
  });

  test('an event that started: Going is disabled with "This event has started."', async () => {
    plans([], [event({ starts_at: inHours(-1) })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-EVENT-03.card-${EVENT}`);
    expect(within(card).getByText('STARTED')).toBeInTheDocument();
    expect(within(card).getByTestId(`W-EVENT-03.card-${EVENT}.going`)).toHaveAttribute(
      'aria-disabled',
      'true',
    );
    expect(within(card).getAllByText('This event has started.')).toHaveLength(1);
    // The reason still belongs to the button (WSO-036).
    expect(within(card).getByTestId(`W-EVENT-03.card-${EVENT}.going`)).toHaveAccessibleDescription(
      'This event has started.',
    );
  });

  test('a cancelled event is struck through with who cancelled it, and no actions', async () => {
    plans([], [event({ cancelled: 'creator' })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-EVENT-03.card-${EVENT}`);
    expect(within(card).getByText('Cancelled by deniz')).toBeInTheDocument();
    expect(within(card).queryByTestId(`W-EVENT-03.card-${EVENT}.going`)).toBeNull();
  });

  test('a moved event says when it was before (BG-SCR-05, W-EVENT-03)', async () => {
    const was = inDays(4);
    plans([], [event({ changed: true, previous_starts_at: was })]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-EVENT-03.card-${EVENT}`);
    expect(within(card).getByTestId(`W-EVENT-03.card-${EVENT}.was`)).toHaveTextContent(
      `Was ${fullDayTime(was)}`,
    );
  });

  test("a cancelled event quotes its canceller's note (BG-SCR-06)", async () => {
    plans(
      [],
      [
        event({
          cancelled: 'creator',
          cancelled_by: deniz,
          cancelled_by_name: 'deniz',
          cancel_note: 'The print did not arrive.',
        }),
      ],
    );
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-EVENT-03.card-${EVENT}`);
    expect(within(card).getByText('Cancelled by deniz')).toBeInTheDocument();
    expect(within(card).getByTestId(`W-EVENT-03.card-${EVENT}.cancel-note`)).toHaveTextContent(
      '"The print did not arrive." · deniz',
    );
  });

  test('the film and the people are links (UI-022)', async () => {
    plans([], [event()]);
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-EVENT-03.card-${EVENT}`);
    for (const link of within(card).getAllByRole('link', { name: /Kairo/ })) {
      expect(link).toHaveAttribute('href', '/film/37180');
    }
  });

  test('a private conversation offers only a Movie Night', async () => {
    plans([], [], {
      [ROOM_GET]: json(room({ kind: 'direct', name: null })),
      [`GET /api/rooms/${ROOM}/members`]: json([
        { user: { id: 'u-ada', username: 'ada', verified: false }, role: 'member' },
        { user: deniz, role: 'member' },
      ]),
    });
    renderApp(PLANS, { as: user() });

    expect(await screen.findByTestId('W-NIGHT-02.new-movie-night')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NIGHT-02.new-film-event')).toBeNull();
    expect(screen.getByText('Film Events can be created in rooms.')).toBeInTheDocument();
    expect(await screen.findByText('With deniz')).toBeInTheDocument();
  });

  test('a room I cannot see is not found, never its plans', async () => {
    plans([], [], { [ROOM_GET]: failure(404, 'not_found') });
    renderApp(PLANS, { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NIGHT-02.new-movie-night')).toBeNull();
  });

  test('a failed load offers Try again', async () => {
    const calls = plans([], [], {
      [NIGHTS]: [failure(500, 'internal'), json(page([night()]))],
    });
    renderApp(PLANS, { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`)).toBeInTheDocument();
    expect(calls.count(NIGHTS)).toBe(2);
  });

  test('no plans yet', async () => {
    plans([], []);
    renderApp(PLANS, { as: user() });

    expect(await screen.findByTestId('W-NIGHT-02.empty')).toHaveTextContent(
      'No Movie Nights or Film Events yet',
    );
  });

  test('more nights load page by page', async () => {
    const calls = plans([night({ id: 'n-1', title: 'First' })], [], {
      [NIGHTS]: json(page([night({ id: 'n-1', title: 'First' })], true)),
      [`${NIGHTS}?page=2`]: json(page([night({ id: 'n-2', title: 'Second' })], false, 2)),
    });
    renderApp(PLANS, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-02.more-nights'));
    expect(await screen.findByTestId('W-NIGHT-01.card-n-2')).toBeInTheDocument();
    expect(calls.count(`${NIGHTS}?page=2`)).toBe(1);
    expect(screen.queryByTestId('W-NIGHT-02.more-nights')).toBeNull();
  });

  test('a long title without spaces wraps inside the card at 360 px', async () => {
    const long = 'Averyveryverylongnightnamewithoutanyspacesatall'.repeat(1);
    plans([night({ title: long, candidates: [candidate(cure)] })], []);
    renderApp(PLANS, { as: user(), width: 360 });

    const title = await screen.findByRole('link', { name: long });
    expect(title.closest('h3')?.className).toContain('[overflow-wrap:anywhere]');
  });
});

describe('W-NIGHT-01 · photos on a night card (#483)', () => {
  test('the avatar stack shows the photos I may see and initials for the rest', async () => {
    plans([night({ participants: [{ ...deniz, photo_version: 'v1' }, selin] })], [], {
      'GET /api/profiles/deniz/photo?v=v1': photo,
    });
    photoUrls();
    renderApp(PLANS, { as: user() });

    const card = await screen.findByTestId(`W-NIGHT-01.card-${NIGHT}`);
    await waitFor(() => expect(card.querySelectorAll('img[src="blob:photo"]')).toHaveLength(1));
  });
});
