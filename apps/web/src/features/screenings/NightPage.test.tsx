import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { fakeSockets } from '../../test/fakeSocket.ts';
import { photo, photoIn, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';
import {
  ada,
  candidate,
  closeUp,
  cure,
  deniz,
  film,
  filmPage,
  inHours,
  night,
  NIGHT,
  NIGHT_GET,
  perfectDays,
  ROOM,
  screeningsApi,
  selin,
} from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const PAGE = `/movie-nights/${NIGHT}`;
const VOTE = (filmId: number) => `PUT /api/movie-nights/${NIGHT}/votes/${filmId}`;
const PARTICIPATION = `/api/movie-nights/${NIGHT}/participation`;
const me = night().me;

describe('W-NIGHT-04 · Movie Night detail', () => {
  test('a guest is asked to log in and comes back here', async () => {
    screeningsApi({ [NIGHT_GET]: json(night()) });
    renderApp(PAGE);

    const guest = await screen.findByTestId('W-NIGHT-04.guest');
    expect(within(guest).getByTestId('W-NIGHT-04.guest.log-in')).toHaveAttribute(
      'href',
      `/login?next=${encodeURIComponent(PAGE)}`,
    );
  });

  test('a night I cannot see is not found', async () => {
    screeningsApi({ [NIGHT_GET]: failure(404, 'not_found') });
    renderApp(PAGE, { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('the card, who is going, the candidates and my votes; everything links', async () => {
    screeningsApi({
      [NIGHT_GET]: json(
        night({
          candidates: [
            candidate(perfectDays, { my_vote: true }),
            candidate(closeUp, { source: 'added', added_by: deniz, added_by_name: 'deniz' }),
            candidate(cure),
          ],
        }),
      ),
    });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-04');
    expect(screen.getByTestId('W-NIGHT-04.back')).toHaveAttribute('href', `/rooms/${ROOM}`);
    expect(await within(root).findByText('In Slow Cinema Club')).toBeInTheDocument();
    expect(within(root).getByTestId('W-NIGHT-04.card')).toHaveTextContent('VOTING OPEN');
    const people = screen.getByTestId('W-NIGHT-04.people');
    expect(within(people).getByRole('link', { name: /deniz/ })).toHaveAttribute('href', '/u/deniz');
    expect(within(people).getByRole('link', { name: /ada \(you\)/ })).toBeInTheDocument();
    expect(screen.getByText('CANDIDATES · 3 / 10')).toBeInTheDocument();
    expect(screen.getByText('You voted on 1 of 3 films')).toBeInTheDocument();
    const row = screen.getByTestId(`W-NIGHT-04.candidate-${closeUp.id}`);
    expect(within(row).getByRole('link', { name: 'Close-Up' })).toHaveAttribute(
      'href',
      `/film/${closeUp.id}`,
    );
    expect(within(row).getByRole('link', { name: '@deniz' })).toHaveAttribute('href', '/u/deniz');
    expect(
      within(screen.getByTestId(`W-NIGHT-04.candidate-${perfectDays.id}`)).getByText(
        'Picked for this group',
      ),
    ).toBeInTheDocument();
    expect(screen.getByTestId(`W-NIGHT-04.candidate-${perfectDays.id}.yes`)).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    expect(screen.getByTestId('W-NIGHT-04.vote')).toHaveAttribute('href', `${PAGE}?vote=1`);
  });

  test('a vote on a row is sent and the night read again', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: [
        json(night()),
        json(night({ candidates: [candidate(perfectDays, { my_vote: false })] })),
      ],
      [VOTE(perfectDays.id)]: empty(204),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId(`W-NIGHT-04.candidate-${perfectDays.id}.no`));
    await waitFor(() =>
      expect(screen.getByTestId(`W-NIGHT-04.candidate-${perfectDays.id}.no`)).toHaveAttribute(
        'aria-pressed',
        'true',
      ),
    );
    expect(calls.bodies(VOTE(perfectDays.id))).toEqual([{ yes: false }]);
  });

  test('the Yes and No pills are 44 px tap targets (RR-064)', async () => {
    screeningsApi({ [NIGHT_GET]: json(night()) });
    renderApp(PAGE, { as: user() });
    expect(await screen.findByTestId(`W-NIGHT-04.candidate-${perfectDays.id}.yes`)).toHaveClass(
      'h-11',
    );
  });

  test('Join sits at the top for someone who has not joined; no vote buttons until then', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: [json(night({ me: { ...me, participant: false } })), json(night())],
      [`PUT ${PARTICIPATION}`]: empty(204),
    });
    renderApp(PAGE, { as: user() });

    const join = await screen.findByTestId('W-NIGHT-04.join');
    expect(screen.queryByTestId(`W-NIGHT-04.candidate-${perfectDays.id}.yes`)).toBeNull();
    fireEvent.click(join);
    expect(await screen.findByTestId('W-NIGHT-04.leave')).toBeInTheDocument();
    expect(calls.count(`PUT ${PARTICIPATION}`)).toBe(1);
  });

  test('Leave asks first; the last participant is told the night will be cancelled', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: [
        json(night({ participant_count: 1, participants: [ada] })),
        json(
          night({
            state: 'cancelled',
            cancelled: 'no_participants',
            me: { ...me, participant: false },
          }),
        ),
      ],
      [`DELETE ${PARTICIPATION}`]: empty(204),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-04.leave'));
    const dialog = await screen.findByTestId('W-NIGHT-04.leave-dialog');
    expect(within(dialog).getByText('Leave this Movie Night?')).toBeInTheDocument();
    expect(
      within(dialog).getByText("You're the last one, so it will be cancelled."),
    ).toBeInTheDocument();
    fireEvent.click(within(dialog).getByTestId('W-NIGHT-04.leave-dialog.confirm'));
    expect(await screen.findByTestId('W-NIGHT-04.cancelled')).toBeInTheDocument();
    expect(calls.count(`DELETE ${PARTICIPATION}`)).toBe(1);
  });

  test('Add a film knows the candidates: Added for one already there, Add for a new one', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(night()),
      'GET /api/films?q=cure': json({
        films: [
          {
            id: cure.id,
            title: 'Cure',
            original_title: 'Cure',
            genres: [],
            poster_path: null,
            release_year: 1997,
          },
          {
            id: 9,
            title: 'The Cure',
            original_title: 'The Cure',
            genres: [],
            poster_path: null,
            release_year: 1917,
          },
        ],
        page: 1,
        has_more: false,
      }),
      [`POST /api/movie-nights/${NIGHT}/candidates`]: empty(204),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-04.add-film'));
    const dialog = await screen.findByTestId('W-NIGHT-04.add-dialog');
    expect(within(dialog).getByText('Candidates: 3 / 10.')).toBeInTheDocument();
    fireEvent.change(within(dialog).getByTestId('W-NIGHT-04.add-dialog.query'), {
      target: { value: 'cure' },
    });
    fireEvent.click(within(dialog).getByTestId('W-NIGHT-04.add-dialog.search'));
    const added = await within(dialog).findByTestId(`W-NIGHT-04.add-dialog.add-${cure.id}`);
    expect(added).toHaveAttribute('aria-disabled', 'true');
    expect(within(dialog).getByText(/already a candidate/)).toBeInTheDocument();
    fireEvent.click(within(dialog).getByTestId('W-NIGHT-04.add-dialog.add-9'));
    await waitFor(() =>
      expect(calls.bodies(`POST /api/movie-nights/${NIGHT}/candidates`)).toEqual([{ film: 9 }]),
    );
  });

  test('a full list: Add a film is disabled with the reason', async () => {
    const ten = Array.from({ length: 10 }, (_, i) => candidate(film(100 + i, `Film ${i}`)));
    screeningsApi({ [NIGHT_GET]: json(night({ candidates: ten })) });
    renderApp(PAGE, { as: user() });

    const add = await screen.findByTestId('W-NIGHT-04.add-film');
    expect(add).toHaveAttribute('aria-disabled', 'true');
    expect(
      screen.getByText('The list is full (10 films). Votes decide from here.'),
    ).toBeInTheDocument();
  });

  test('the creator changes the time or cancels; others get the ⋯ Report menu', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(night({ me: { ...me, can_manage: true, can_report: false } })),
      [`POST /api/movie-nights/${NIGHT}/cancel`]: json(
        night({ state: 'cancelled', cancelled: 'creator' }),
      ),
    });
    renderApp(PAGE, { as: user() });

    expect(await screen.findByTestId('W-NIGHT-04.change-time-open')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NIGHT-04.more')).toBeNull();
    fireEvent.click(screen.getByTestId('W-NIGHT-04.cancel'));
    const dialog = await screen.findByTestId('W-NIGHT-04.cancel-dialog');
    expect(within(dialog).getByText('Participants will be told.')).toBeInTheDocument();
    fireEvent.click(within(dialog).getByTestId('W-NIGHT-04.cancel-dialog.confirm'));
    expect(await screen.findByTestId('W-NIGHT-04.cancelled')).toHaveTextContent(
      'Cancelled by deniz',
    );
    expect(calls.bodies(`POST /api/movie-nights/${NIGHT}/cancel`)).toEqual([{}]);
  });

  test('a mark beside each person who voted on every film, never what (BG-SCR-03)', async () => {
    screeningsApi({ [NIGHT_GET]: json(night({ finished_voter_ids: [deniz.id] })) });
    renderApp(PAGE, { as: user() });

    const people = await screen.findByTestId('W-NIGHT-04.people');
    expect(
      within(people).getByRole('link', { name: /deniz.*voted on every film/ }),
    ).toBeInTheDocument();
    expect(within(people).getByRole('link', { name: /selin/ })).not.toHaveAccessibleName(
      /voted on every film/,
    );
    expect(screen.getByText('1 OF 3 VOTED')).toBeInTheDocument();
  });

  test('without per-person marks only the count says who voted', async () => {
    screeningsApi({ [NIGHT_GET]: json(night({ finished_voter_ids: [] })) });
    renderApp(PAGE, { as: user() });

    const people = await screen.findByTestId('W-NIGHT-04.people');
    expect(within(people).queryByText(/voted on every film/)).toBeNull();
    expect(screen.getByText('1 OF 3 VOTED')).toBeInTheDocument();
  });

  test("the creator may add a note to the cancel; it shows with the creator's name (BG-SCR-06)", async () => {
    const creator = { id: user().id, username: 'ada', verified: false };
    const note = 'Half of us are sick, next week!';
    const calls = screeningsApi({
      [NIGHT_GET]: json(
        night({ created_by: creator, created_by_name: 'ada', me: { ...me, can_manage: true } }),
      ),
      [`POST /api/movie-nights/${NIGHT}/cancel`]: json(
        night({
          created_by: creator,
          created_by_name: 'ada',
          state: 'cancelled',
          cancelled: 'creator',
          cancelled_by: creator,
          cancelled_by_name: 'ada',
          cancel_note: note,
        }),
      ),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-04.cancel'));
    const dialog = await screen.findByTestId('W-NIGHT-04.cancel-dialog');
    fireEvent.change(within(dialog).getByTestId('W-NIGHT-04.cancel-dialog.note'), {
      target: { value: `  ${note} ` },
    });
    fireEvent.click(within(dialog).getByTestId('W-NIGHT-04.cancel-dialog.confirm'));
    const banner = await screen.findByTestId('W-NIGHT-04.cancelled');
    expect(banner).toHaveTextContent('Cancelled by ada');
    expect(within(banner).getByTestId('W-NIGHT-04.cancelled.cancel-note')).toHaveTextContent(
      `"${note}" · ada`,
    );
    expect(calls.bodies(`POST /api/movie-nights/${NIGHT}/cancel`)).toEqual([{ note }]);
  });

  test("a room moderator cancelling someone else's night gets no note field (BG-SCR-06)", async () => {
    screeningsApi({
      [NIGHT_GET]: json(night({ me: { ...me, can_manage: true, can_report: false } })),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-04.cancel'));
    const dialog = await screen.findByTestId('W-NIGHT-04.cancel-dialog');
    expect(within(dialog).queryByTestId('W-NIGHT-04.cancel-dialog.note')).toBeNull();
  });

  test('a member who does not manage it can report it', async () => {
    screeningsApi({ [NIGHT_GET]: json(night()) });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-04.more'));
    expect(await screen.findByTestId('W-NIGHT-04.more.report')).toHaveTextContent(
      'Report Movie Night',
    );
  });

  test('Change time sends both times from the current night', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(night({ me: { ...me, can_manage: true } })),
      [`PATCH /api/movie-nights/${NIGHT}`]: json(night({ time_changed: true })),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId('W-NIGHT-04.change-time-open'));
    const dialog = await screen.findByTestId('W-NIGHT-04.change-time');
    fireEvent.click(within(dialog).getByTestId('W-NIGHT-04.change-time.save'));
    await waitFor(() => expect(calls.count(`PATCH /api/movie-nights/${NIGHT}`)).toBe(1));
    const [body] = calls.bodies(`PATCH /api/movie-nights/${NIGHT}`);
    expect(Object.keys(body)).toEqual(['starts_at', 'voting_deadline']);
    expect(await screen.findByText('TIME CHANGED')).toBeInTheDocument();
  });

  test('a change from the room reloads the night (live update)', async () => {
    const sockets = fakeSockets();
    const calls = screeningsApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't', expires_in: 30 }),
      [NIGHT_GET]: [json(night()), json(night({ title: 'Moved night' }))],
    });
    renderApp(PAGE, { as: user() });

    await screen.findByTestId('W-NIGHT-04');
    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    const socket = sockets.last();
    act(() => socket.open());
    act(() => socket.receive({ type: 'screenings.night_updated', data: { id: NIGHT } }));
    expect(await screen.findByText('Moved night')).toBeInTheDocument();
    expect(calls.count(NIGHT_GET)).toBeGreaterThanOrEqual(2);
  });

  test('a long title without spaces wraps at 360 px', async () => {
    const long = 'Anextremelylongmovienighttitlewithnospacesanywhere';
    screeningsApi({ [NIGHT_GET]: json(night({ title: long })) });
    renderApp(PAGE, { as: user(), width: 360 });

    const title = await screen.findByRole('link', { name: long });
    expect(title.closest('h2')?.className).toContain('[overflow-wrap:anywhere]');
  });
});

describe('W-NIGHT-04 · after a change', () => {
  test('"Couldn\'t reach Solaris" goes once the night is read again (WSO-045)', async () => {
    const sockets = fakeSockets();
    screeningsApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't', expires_in: 30 }),
      [NIGHT_GET]: json(night()),
      [VOTE(perfectDays.id)]: () => Promise.reject(new TypeError('Failed to fetch')),
    });
    renderApp(PAGE, { as: user() });

    const no = `W-NIGHT-04.candidate-${perfectDays.id}.no`;
    fireEvent.click(await screen.findByTestId(no));
    expect(await screen.findByTestId('W-NIGHT-04.error-line')).toHaveTextContent(
      "Couldn't reach Solaris",
    );
    // The vote was not stored, so it is not shown as mine.
    expect(screen.getByTestId(no)).toHaveAttribute('aria-pressed', 'false');

    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    act(() => sockets.last().open());
    act(() => sockets.last().receive({ type: 'screenings.night_updated', data: { id: NIGHT } }));
    await waitFor(() => expect(screen.queryByTestId('W-NIGHT-04.error-line')).toBeNull());
  });

  test('why a vote was refused stays after the night is read again', async () => {
    screeningsApi({
      [NIGHT_GET]: json(night()),
      [VOTE(perfectDays.id)]: failure(409, 'conflict', 'Voting has closed.'),
    });
    renderApp(PAGE, { as: user() });

    fireEvent.click(await screen.findByTestId(`W-NIGHT-04.candidate-${perfectDays.id}.no`));
    expect(await screen.findByTestId('W-NIGHT-04.error-line')).toHaveTextContent(
      'Voting has closed.',
    );
    await act(() => new Promise((done) => setTimeout(done, 50)));
    expect(screen.getByTestId('W-NIGHT-04.error-line')).toBeInTheDocument();
  });

  test('who cancelled it and the note are said once (WSO-038)', async () => {
    const cancelled = night({
      state: 'cancelled',
      cancelled: 'creator',
      cancelled_by: deniz,
      cancel_note: 'Half of us are sick',
    });
    screeningsApi({ [NIGHT_GET]: json(cancelled) });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-04');
    expect(within(root).getAllByText(/Half of us are sick/)).toHaveLength(1);
    expect(within(root).getAllByText(/Cancelled by deniz/)).toHaveLength(1);
  });
});

describe('W-NIGHT-04 · voting stage', () => {
  const three = night({
    candidates: [
      candidate(perfectDays, { my_vote: true }),
      candidate(closeUp, { source: 'added', added_by: deniz, added_by_name: 'deniz' }),
      candidate(cure),
    ],
  });

  test('opens at the first film without my vote; Yes and → vote and move on', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(three),
      [VOTE(closeUp.id)]: empty(204),
      [VOTE(cure.id)]: empty(204),
    });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    const stage = await screen.findByTestId('W-NIGHT-04.stage');
    expect(within(stage).getByText('2 OF 3')).toBeInTheDocument();
    expect(within(stage).getByTestId('W-NIGHT-04.stage.card')).toHaveAccessibleName(
      'Close-Up, 2 of 3. Vote no or yes.',
    );
    fireEvent.click(within(stage).getByTestId('W-NIGHT-04.stage.yes'));
    expect(await within(stage).findByText('3 OF 3')).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'ArrowLeft' });
    expect(await screen.findByTestId('W-NIGHT-04.stage.done')).toHaveTextContent(
      'You voted on every film',
    );
    expect(calls.bodies(VOTE(closeUp.id))).toEqual([{ yes: true }]);
    expect(calls.bodies(VOTE(cure.id))).toEqual([{ yes: false }]);
    expect(screen.getByRole('link', { name: 'Back to the room' })).toHaveAttribute(
      'href',
      `/rooms/${ROOM}`,
    );
  });

  test('a key held down votes on one film only', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(three),
      [VOTE(closeUp.id)]: empty(204),
      [VOTE(cure.id)]: empty(204),
    });
    renderApp(`${PAGE}?vote=1`, { as: user() });
    const stage = await screen.findByTestId('W-NIGHT-04.stage');

    fireEvent.keyDown(window, { key: 'ArrowRight' });
    fireEvent.keyDown(window, { key: 'ArrowRight', repeat: true });
    await waitFor(() => expect(calls.count(VOTE(closeUp.id))).toBe(1));
    expect(screen.queryByTestId('W-NIGHT-04.stage.done')).not.toBeInTheDocument();
    expect(within(stage).getByText('3 OF 3')).toBeInTheDocument();
    expect(calls.count(VOTE(cure.id))).toBe(0);
  });

  test('Enter held down on Yes votes on one film only', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(three),
      [VOTE(closeUp.id)]: empty(204),
      [VOTE(cure.id)]: empty(204),
    });
    renderApp(`${PAGE}?vote=1`, { as: user() });
    const stage = await screen.findByTestId('W-NIGHT-04.stage');

    act(() => within(stage).getByTestId('W-NIGHT-04.stage.yes').focus());
    await userEvent.keyboard('{Enter>3/}');
    await waitFor(() => expect(calls.count(VOTE(closeUp.id))).toBe(1));
    expect(screen.queryByTestId('W-NIGHT-04.stage.done')).not.toBeInTheDocument();
    expect(within(stage).getByText('3 OF 3')).toBeInTheDocument();
    expect(calls.count(VOTE(cure.id))).toBe(0);
  });

  test('a key pressed the moment the stage appears counts', async () => {
    screeningsApi({ [NIGHT_GET]: json(three), [VOTE(closeUp.id)]: empty(204) });
    // Runs as soon as the stage is in the page, before anything that waits for the paint.
    const appears = new MutationObserver(() => {
      if (!screen.queryByTestId('W-NIGHT-04.stage')) return;
      appears.disconnect();
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' }));
    });
    appears.observe(document.body, { childList: true, subtree: true });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    expect(await screen.findByText('3 OF 3')).toBeInTheDocument();
  });

  test('Backspace goes back to the last vote; Esc closes the stage', async () => {
    screeningsApi({ [NIGHT_GET]: json(three), [VOTE(closeUp.id)]: empty(204) });
    const router = renderApp(`${PAGE}?vote=1`, { as: user() });

    const stage = await screen.findByTestId('W-NIGHT-04.stage');
    fireEvent.keyDown(window, { key: 'ArrowRight' });
    expect(await within(stage).findByText('3 OF 3')).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Backspace' });
    expect(await within(stage).findByText('2 OF 3')).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => expect(router.state.location.search).toBe(''));
    expect(screen.queryByTestId('W-NIGHT-04.stage')).toBeNull();
  });

  // RR-063: the hint says what Backspace does; the stage takes the focus and says the film.
  test('on a computer: key hints that match, focus on the stage, the film announced', async () => {
    screeningsApi({ [NIGHT_GET]: json(three), [VOTE(closeUp.id)]: empty(204) });
    renderApp(`${PAGE}?vote=1`, { as: user(), width: 1440 });

    const stage = await screen.findByTestId('W-NIGHT-04.stage');
    expect(
      within(stage).getByText('Backspace goes back to the last film · Esc closes'),
    ).toBeInTheDocument();
    expect(within(stage).getAllByText('←', { selector: 'kbd' })).toHaveLength(1);
    await waitFor(() => expect(stage).toContainElement(document.activeElement as HTMLElement));
    expect(screen.getByTestId('W-NIGHT-04.stage.live')).toHaveTextContent(
      'Close-Up, 2 of 3. Vote no or yes.',
    );
  });

  // RR-063: on a touch screen only No and Yes, a swipe, and a visible way back.
  test('on a touch screen: no key hints, a back button and a swipe to vote', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(three),
      [VOTE(closeUp.id)]: empty(204),
      [VOTE(cure.id)]: empty(204),
    });
    renderApp(`${PAGE}?vote=1`, { as: user(), width: 390, touch: true });

    const stage = await screen.findByTestId('W-NIGHT-04.stage');
    expect(within(stage).queryByText(/Backspace/)).toBeNull();
    expect(stage.querySelector('kbd')).toBeNull();
    expect(within(stage).queryByTestId('W-NIGHT-04.stage.back')).toBeNull();

    const card = within(stage).getByTestId('W-NIGHT-04.stage.card');
    fireEvent.pointerDown(card, { clientX: 200, pointerId: 1 });
    fireEvent.pointerMove(card, { clientX: 340, pointerId: 1 });
    fireEvent.pointerUp(card, { clientX: 340, pointerId: 1 });
    expect(await within(stage).findByText('3 OF 3')).toBeInTheDocument();
    expect(calls.bodies(VOTE(closeUp.id))).toEqual([{ yes: true }]);

    fireEvent.click(within(stage).getByTestId('W-NIGHT-04.stage.back'));
    expect(await within(stage).findByText('2 OF 3')).toBeInTheDocument();
  });

  test("the card names the film's director between year and runtime (BG-SCR-07)", async () => {
    const kurosawa = { id: 5026, name: 'Kiyoshi Kurosawa' };
    screeningsApi({
      [NIGHT_GET]: json(
        night({
          candidates: [
            candidate(perfectDays, { my_vote: true }),
            candidate({ ...cure, directors: [kurosawa] }),
          ],
        }),
      ),
    });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    const card = await screen.findByTestId('W-NIGHT-04.stage.card');
    expect(card).toHaveTextContent('1997 · Kiyoshi Kurosawa · 1 h 51 min');
  });

  test('Review my votes starts again from the first film', async () => {
    const all = night({
      candidates: [candidate(perfectDays, { my_vote: true }), candidate(cure, { my_vote: false })],
    });
    screeningsApi({ [NIGHT_GET]: json(all) });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Review my votes' }));
    expect(await screen.findByText('1 OF 2')).toBeInTheDocument();
  });

  test('on a phone it opens at its top, full screen and without key hints (WSO-030)', async () => {
    const focus = vi.spyOn(HTMLElement.prototype, 'focus');
    screeningsApi({ [NIGHT_GET]: json(three) });
    renderApp(`${PAGE}?vote=1`, { as: user(), width: 360 });

    const stage = await screen.findByTestId('W-NIGHT-04.stage');
    await waitFor(() => expect(stage).toHaveFocus());
    const taken = focus.mock.contexts.indexOf(stage);
    expect(focus.mock.calls[taken]).toEqual([{ preventScroll: true }]);
    focus.mockRestore();
    expect(within(stage).queryByText(/Backspace/)).toBeNull();
    expect(stage.querySelector('kbd')).toBeNull();
    // Nothing of the shell takes the room the counter and Close need.
    expect(screen.queryByRole('navigation')).toBeNull();
    expect(within(stage).getByTestId('W-NIGHT-04.stage.close')).toBeInTheDocument();
  });

  test('closing it gives the focus back to the Vote button that opened it (WSO-032)', async () => {
    screeningsApi({ [NIGHT_GET]: json(three) });
    renderApp(PAGE, { as: user() });

    for (const opener of ['W-NIGHT-04.vote', 'W-NIGHT-04.vote-stage']) {
      const vote = await screen.findByTestId(opener);
      vote.focus();
      fireEvent.click(vote);
      await screen.findByTestId('W-NIGHT-04.stage');
      fireEvent.keyDown(window, { key: 'Escape' });
      await waitFor(() => expect(screen.getByTestId(opener)).toHaveFocus());
    }
  });

  test('opened from the room, closing it moves the focus to Vote (WSO-032)', async () => {
    screeningsApi({ [NIGHT_GET]: json(three) });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    await screen.findByTestId('W-NIGHT-04.stage');
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => expect(screen.getByTestId('W-NIGHT-04.vote')).toHaveFocus());
  });

  test('a vote stamps the film as it goes, once (WSO-031)', async () => {
    screeningsApi({ [NIGHT_GET]: json(three), [VOTE(closeUp.id)]: empty(204) });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    await screen.findByTestId('W-NIGHT-04.stage');
    fireEvent.keyDown(window, { key: 'ArrowRight' });
    const cast = await screen.findByTestId('W-NIGHT-04.stage.cast');
    expect(cast).toHaveTextContent('YES');
    expect(cast).toHaveTextContent('Close-Up');
    // It is only a sign: the next film is already there to vote on.
    expect(cast).toHaveAttribute('aria-hidden', 'true');
    expect(screen.getByTestId('W-NIGHT-04.stage.card')).toHaveAccessibleName(/^Cure/);
    await waitFor(() => expect(screen.queryByTestId('W-NIGHT-04.stage.cast')).toBeNull());
  });

  test('someone not taking part never gets the stage', async () => {
    screeningsApi({ [NIGHT_GET]: json(night({ me: { ...me, participant: false } })) });
    renderApp(`${PAGE}?vote=1`, { as: user() });

    expect(await screen.findByTestId('W-NIGHT-04.join')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NIGHT-04.stage')).toBeNull();
  });
});

describe('W-NIGHT-05 · result and countdown', () => {
  const scheduled = night({
    state: 'scheduled',
    winner: perfectDays,
    voting_deadline: inHours(-3),
    starts_at: inHours(50),
  });

  test('the winner, the countdown and where to watch it', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: json(scheduled),
      [`GET /api/films/${perfectDays.id}?country=TR`]: json(filmPage()),
    });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-05');
    expect(within(root).getByText("TONIGHT'S FILM")).toBeInTheDocument();
    expect(within(root).getByTestId('W-NIGHT-05.winner')).toHaveAttribute(
      'href',
      `/film/${perfectDays.id}`,
    );
    expect(screen.getByTestId('W-NIGHT-05.countdown')).toHaveAttribute('role', 'timer');
    expect(screen.getByTestId('W-NIGHT-05.countdown')).toHaveTextContent(/2 d (1 h 59|2 h 0) min/);
    const where = await screen.findByTestId('W-NIGHT-05.where-to-watch');
    expect(within(where).getByRole('link', { name: 'MUBI, opens in a new tab' })).toHaveAttribute(
      'href',
      'https://mubi.com/search?q=Perfect%20Days',
    );
    expect(within(root).getByText(/Wim Wenders/)).toBeInTheDocument();
    expect(screen.queryByText(/Add to calendar/)).toBeNull();
    expect(calls.count(`GET /api/films/${perfectDays.id}?country=TR`)).toBe(1);
  });

  test('nobody said yes: the creator picks the film', async () => {
    const calls = screeningsApi({
      [NIGHT_GET]: [
        json(
          night({
            state: 'awaiting_pick',
            voting_deadline: inHours(-1),
            me: { ...me, can_pick: true },
          }),
        ),
        json(scheduled),
      ],
      [`POST /api/movie-nights/${NIGHT}/pick`]: empty(204),
    });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-05');
    expect(within(root).getByRole('heading', { name: 'Pick the film' })).toBeInTheDocument();
    const pick = screen.getByTestId('W-NIGHT-05.pick-confirm');
    expect(pick).toHaveAttribute('aria-disabled', 'true');
    // RR-017: the whole row is the choice, title included; the film page is a separate link.
    const group = within(root).getByRole('radiogroup');
    expect(within(group).queryByRole('link', { name: 'Perfect Days' })).toBeNull();
    fireEvent.click(
      within(screen.getByTestId(`W-NIGHT-05.pick-${perfectDays.id}`)).getByText('Perfect Days'),
    );
    expect(pick).toHaveTextContent('Pick Perfect Days');
    expect(within(group).getByRole('radio', { name: /Perfect Days/ })).toBeChecked();
    fireEvent.click(pick);
    await waitFor(() =>
      expect(calls.bodies(`POST /api/movie-nights/${NIGHT}/pick`)).toEqual([
        { film: perfectDays.id },
      ]),
    );
  });

  test('others wait for the creator to pick', async () => {
    screeningsApi({
      [NIGHT_GET]: json(night({ state: 'awaiting_pick', voting_deadline: inHours(-1) })),
    });
    renderApp(PAGE, { as: user() });

    expect(await screen.findByText('Nobody said yes. deniz picks the film.')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NIGHT-05.pick-confirm')).toBeNull();
  });

  test('the winner says how many said yes, from the stored count (BG-SCR-04)', async () => {
    screeningsApi({
      [NIGHT_GET]: json({ ...scheduled, participant_count: 7, winner_yes: 5, decision: 'votes' }),
      [`GET /api/films/${perfectDays.id}?country=TR`]: json(filmPage()),
    });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-05');
    expect(
      await within(root).findByText('5 of 7 said yes · Wim Wenders · 2 h 4 min'),
    ).toBeVisible();
  });

  test('a tie decided by the group score still counts the yes votes (BG-SCR-04)', async () => {
    screeningsApi({
      [NIGHT_GET]: json({
        ...scheduled,
        participant_count: 7,
        winner_yes: 3,
        decision: 'tie_break',
      }),
      [`GET /api/films/${perfectDays.id}?country=TR`]: json(filmPage()),
    });
    renderApp(PAGE, { as: user() });

    expect(await screen.findByText(/^3 of 7 said yes/)).toBeInTheDocument();
  });

  test('a picked film never says the votes are in (BG-SCR-04, UI-145)', async () => {
    screeningsApi({
      [NIGHT_GET]: json({ ...scheduled, participant_count: 7, winner_yes: 0, decision: 'pick' }),
      [`GET /api/films/${perfectDays.id}?country=TR`]: json(filmPage()),
    });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-05');
    expect(await within(root).findByText(/^Picked after nobody said yes/)).toBeInTheDocument();
    expect(within(root).queryByText(/\d+ of \d+ said yes|votes are in/i)).toBeNull();
  });

  test("the night's own film details: no film page read when they are there (BG-SCR-07)", async () => {
    const withDetails = {
      ...perfectDays,
      directors: [{ id: 2725, name: 'Wim Wenders' }],
      platforms: [
        {
          key: 'mubi',
          name: 'MUBI',
          search_url: 'https://mubi.com/search?q=Perfect%20Days',
          kinds: ['stream' as const],
          logo_path: '/mubi.png',
        },
        {
          key: 'prime_video',
          name: 'Prime Video',
          search_url: 'https://www.primevideo.com/search?phrase=Perfect%20Days',
          kinds: ['rent' as const],
          logo_path: null,
        },
      ],
    };
    const calls = screeningsApi({ [NIGHT_GET]: json({ ...scheduled, winner: withDetails }) });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-05');
    expect(within(root).getByText(/Wim Wenders · 2 h 4 min/)).toBeInTheDocument();
    const where = screen.getByTestId('W-NIGHT-05.where-to-watch');
    expect(where).toHaveTextContent('Where to watch · Turkey');
    const mubi = within(where).getByRole('link', { name: 'MUBI, opens in a new tab' });
    expect(mubi).toHaveAttribute('href', 'https://mubi.com/search?q=Perfect%20Days');
    expect(mubi.querySelector('img')).toHaveAttribute('src', expect.stringContaining('/mubi.png'));
    expect(
      within(where).getByRole('link', { name: 'Prime Video, opens in a new tab' }),
    ).toBeVisible();
    expect(calls.keys().filter((key) => key.startsWith('GET /api/films/'))).toEqual([]);
  });

  test('a live night points to the room chat', async () => {
    screeningsApi({
      [NIGHT_GET]: json(
        night({ state: 'live', winner: perfectDays, starts_at: inHours(-1), ends_at: inHours(1) }),
      ),
      [`GET /api/films/${perfectDays.id}?country=TR`]: json(filmPage()),
    });
    renderApp(PAGE, { as: user() });

    const root = await screen.findByTestId('W-NIGHT-05');
    // RR-067: one state label.
    expect(within(root).getAllByText('NOW PLAYING')).toHaveLength(1);
    expect(within(root).getByTestId('W-NIGHT-05.room')).toHaveAttribute('href', `/rooms/${ROOM}`);
  });
});

describe('W-NIGHT-04 · photos of the people (#483)', () => {
  test('a person with a photo I may see shows it; the others keep their initials', async () => {
    screeningsApi({
      [NIGHT_GET]: json(night({ participants: [{ ...deniz, photo_version: 'v1' }, selin] })),
      'GET /api/profiles/deniz/photo?v=v1': photo,
    });
    photoUrls();
    renderApp(PAGE, { as: user() });

    const people = await screen.findByTestId('W-NIGHT-04.people');
    const denizChip = within(people).getByRole('link', { name: /deniz/ });
    await waitFor(() => expect(photoIn(denizChip)).toHaveAttribute('src', 'blob:photo'));
    const selinChip = within(people).getByRole('link', { name: /selin/ });
    expect(photoIn(selinChip)).toBeNull();
    expect(selinChip).toHaveTextContent(/^SE/);
  });
});
