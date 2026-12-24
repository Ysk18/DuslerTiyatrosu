import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import {
  ago,
  blueTickRemoved,
  DAY,
  MINUTE,
  matchRequest,
  messages,
  NOW,
  page,
  releasedToday,
  removedReview,
  voteReminder,
} from '../../../notifications/testing.ts';
import { empty, failure, json, user } from '../../../test/api.ts';
import { fakeSockets } from '../../../test/fakeSocket.ts';
import { renderApp } from '../../../test/render.tsx';
import { socialApi } from '../testing.ts';

const ALL = 'GET /api/notifications?page=1';
const UNREAD = 'GET /api/notifications?page=1&unread=true';
/** The shell's counter (the bell); the page shows the same count. */
const COUNT = 'GET /api/notifications/unread';
const rows = [matchRequest, messages, blueTickRemoved, voteReminder, removedReview, releasedToday];

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(NOW);
});
afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
  vi.unstubAllGlobals();
});

describe('W-NOTIF-02 notifications', () => {
  test('a guest is sent to Log in', async () => {
    socialApi({ [ALL]: json(page(rows, 3)) });
    const router = renderApp('/notifications');
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
  });

  test('the list: grouped by day, each row opens its target, the unread count', async () => {
    socialApi({ [ALL]: json(page(rows, 3)), [COUNT]: json({ unread: 3 }) });
    renderApp('/notifications', { as: user() });

    const list = await screen.findByTestId('W-NOTIF-02');
    expect(within(list).getByTestId('W-NOTIF-02.unread')).toHaveTextContent('3 unread');
    expect(within(list).getByRole('heading', { name: 'Today' })).toBeInTheDocument();
    expect(within(list).getByRole('heading', { name: 'This week' })).toBeInTheDocument();
    expect(within(list).getByRole('heading', { name: 'Earlier' })).toBeInTheDocument();

    expect(screen.getByTestId('W-NOTIF-02.row.match-requested')).toHaveAttribute(
      'href',
      '/twins?tab=requests',
    );
    expect(screen.getByTestId('W-NOTIF-02.row.direct-message')).toHaveAttribute(
      'href',
      '/rooms/r-deniz',
    );
    expect(screen.getByTestId('W-NOTIF-02.row.verification-revoked')).toHaveAttribute(
      'href',
      '/settings/verified',
    );
    expect(screen.getByTestId('W-NOTIF-02.row.vote-reminder')).toHaveAttribute(
      'href',
      '/movie-nights/night-1',
    );
    expect(screen.getByTestId('W-NOTIF-02.row.release-reminder')).toHaveAttribute(
      'href',
      '/film/27205',
    );
    // A removal opens nothing: a button that only marks it read.
    expect(screen.getByTestId('W-NOTIF-02.row.content-removed').tagName).toBe('BUTTON');
    // Times as copy.md writes them.
    expect(
      within(screen.getByTestId('W-NOTIF-02.row.match-requested')).getByText('5 min'),
    ).toBeInTheDocument();
    expect(
      within(screen.getByTestId('W-NOTIF-02.row.verification-revoked')).getByText('Yesterday'),
    ).toBeInTheDocument();
  });

  test('opening an unread row marks it read', async () => {
    const api = socialApi({
      [ALL]: json(page(rows, 3)),
      'POST /api/notifications/n-match/read': empty(204),
      'GET /api/matches/twins': json({ status: 'ready', ratings_needed: 0, twins: [] }),
      'GET /api/matches/requests': json({ received: [], sent: [] }),
      'GET /api/matches': json({ matches: [] }),
    });
    const router = renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByTestId('W-NOTIF-02.row.match-requested'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/twins'));
    expect(router.state.location.search).toBe('?tab=requests');
    await waitFor(() => expect(api.count('POST /api/notifications/n-match/read')).toBe(1));
  });

  test('Mark all as read, then the Unread tab is all caught up', async () => {
    const api = socialApi({
      [ALL]: json(page(rows, 3)),
      [COUNT]: [json({ unread: 3 }), json({ unread: 0 })],
      'POST /api/notifications/read-all': empty(204),
      [UNREAD]: json(page([], 0)),
    });
    renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByTestId('W-NOTIF-02.mark-all-read'));
    await waitFor(() => expect(api.count('POST /api/notifications/read-all')).toBe(1));
    await waitFor(() =>
      expect(screen.queryByTestId('W-NOTIF-02.mark-all-read')).not.toBeInTheDocument(),
    );
    expect(screen.getByTestId('W-NOTIF-02.unread')).toHaveTextContent('0 unread');

    fireEvent.click(screen.getByTestId('W-NOTIF-02.tab.unread'));
    const caughtUp = await screen.findByTestId('W-NOTIF-02.all-caught-up');
    expect(within(caughtUp).getByText("You're all caught up")).toBeInTheDocument();
    expect(api.count(UNREAD)).toBe(1);
  });

  test('Mark all as read in Unread empties it, and the focus stays near (WDI-016, WDI-020)', async () => {
    socialApi({
      [UNREAD]: json(page([matchRequest, messages], 2)),
      [COUNT]: json({ unread: 2 }),
      'POST /api/notifications/read-all': empty(204),
    });
    renderApp('/notifications?filter=unread', { as: user() });

    await screen.findByTestId('W-NOTIF-02.row.match-requested');
    const all = screen.getByTestId('W-NOTIF-02.mark-all-read');
    act(() => all.focus());
    fireEvent.click(all);
    expect(await screen.findByTestId('W-NOTIF-02.all-caught-up')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NOTIF-02.row.match-requested')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-NOTIF-02.tab.unread')).toHaveFocus();
  });

  test('the filter is in the address (WDI-016)', async () => {
    socialApi({ [ALL]: json(page(rows, 3)), [UNREAD]: json(page([matchRequest], 1)) });
    const router = renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByTestId('W-NOTIF-02.tab.unread'));
    await waitFor(() => expect(router.state.location.search).toBe('?filter=unread'));
    fireEvent.click(screen.getByTestId('W-NOTIF-02.tab.all'));
    await waitFor(() => expect(router.state.location.search).toBe(''));
  });

  // "See all" in the bell goes to the same page without the tab's own press.
  test('leaving Unread by its address never shows the unread rows under All', async () => {
    let answer: (response: Response) => void = () => {};
    const held = new Promise<Response>((resolve) => (answer = resolve));
    socialApi({ [ALL]: () => held, [UNREAD]: json(page([matchRequest], 1)) });
    const router = renderApp('/notifications?filter=unread', { as: user() });
    await screen.findByTestId('W-NOTIF-02.row.match-requested');

    await act(() => router.navigate('/notifications'));
    expect(screen.queryByTestId('W-NOTIF-02.row.match-requested')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-NOTIF-02')).toHaveAttribute('aria-busy', 'true');

    await act(async () => answer(await failure(500, 'internal')({})));
    expect(await screen.findByRole('button', { name: 'Try again' })).toBeInTheDocument();
    expect(screen.queryByTestId('W-NOTIF-02.row.match-requested')).not.toBeInTheDocument();
  });

  test('Mark all as read and Load more say when they fail (WDI-015)', async () => {
    socialApi({
      [ALL]: json(page([matchRequest], 1, { has_more: true })),
      [COUNT]: json({ unread: 1 }),
      'GET /api/notifications?page=2': failure(500, 'internal'),
      'POST /api/notifications/read-all': failure(500, 'internal'),
    });
    renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    expect(await screen.findByText('Couldn’t load more. Try again.')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-NOTIF-02.mark-all-read'));
    expect(await screen.findByText("Couldn't mark them as read. Try again.")).toBeInTheDocument();
  });

  test('the last page moves the focus to its first row (WDI-020)', async () => {
    socialApi({
      [ALL]: json(page([matchRequest], 1, { has_more: true })),
      'GET /api/notifications?page=2': json(page([removedReview], 1, { page: 2 })),
    });
    renderApp('/notifications', { as: user() });

    const more = await screen.findByRole('button', { name: 'Load more' });
    act(() => more.focus());
    fireEvent.click(more);
    await waitFor(() => expect(screen.getByTestId('W-NOTIF-02.row.content-removed')).toHaveFocus());
  });

  test('more pages load on demand', async () => {
    socialApi({
      [ALL]: json(page([matchRequest], 1, { has_more: true })),
      'GET /api/notifications?page=2': json(page([removedReview], 1, { page: 2 })),
    });
    renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    expect(await screen.findByTestId('W-NOTIF-02.row.content-removed')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
  });

  // #383: an answer for All must not land in Unread.
  test('Load more that answers after the tab changed adds nothing to the other tab', async () => {
    let answer: () => void = () => {};
    const held = new Promise<Response>((resolve) => {
      answer = () => resolve(Response.json(page([removedReview], 1, { page: 2 })));
    });
    const api = socialApi({
      [ALL]: json(page([matchRequest], 1, { has_more: true })),
      'GET /api/notifications?page=2': () => held,
      [UNREAD]: json(page([matchRequest], 1)),
    });
    renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    await waitFor(() => expect(api.count('GET /api/notifications?page=2')).toBe(1));
    fireEvent.click(screen.getByTestId('W-NOTIF-02.tab.unread'));
    await screen.findByTestId('W-NOTIF-02.row.match-requested');
    await act(async () => {
      answer();
      await held;
      await new Promise((resolve) => setTimeout(resolve, 0));
    });

    expect(screen.getByTestId('W-NOTIF-02.row.match-requested')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NOTIF-02.row.content-removed')).not.toBeInTheDocument();
  });

  test('a notification that arrives live joins the top of the list', async () => {
    const sockets = fakeSockets();
    const api = socialApi({
      'POST /api/auth/ws-ticket': json({ ticket: 't-1', expires_in: 30 }),
      [ALL]: json(page([removedReview], 0)),
    });
    renderApp('/notifications', { as: user() });

    await screen.findByTestId('W-NOTIF-02.row.content-removed');
    await vi.waitFor(() => expect(sockets.all().length).toBeGreaterThan(0));
    const socket = sockets.last();
    act(() => socket.open());
    // Connecting reads the list again (resync); the frame comes after that answer.
    await vi.waitFor(() => expect(api.count(ALL)).toBe(2));
    await screen.findByTestId('W-NOTIF-02.row.content-removed');
    act(() =>
      socket.receive({
        type: 'notification.created',
        data: { notification: { ...matchRequest, time: ago(MINUTE / 2) }, unread: 1 },
      }),
    );
    const row = await screen.findByTestId('W-NOTIF-02.row.match-requested');
    expect(within(row).getByText('now')).toBeInTheDocument();
    expect(screen.getByTestId('W-NOTIF-02.unread')).toHaveTextContent('1 unread');
  });

  test('nothing at all: all caught up', async () => {
    socialApi({ [ALL]: json(page([], 0)) });
    renderApp('/notifications', { as: user() });

    expect(await screen.findByTestId('W-NOTIF-02.all-caught-up')).toBeInTheDocument();
    expect(screen.queryByTestId('W-NOTIF-02.mark-all-read')).not.toBeInTheDocument();
  });

  test('a failed load offers Try again', async () => {
    const api = socialApi({ [ALL]: [failure(500, 'internal'), json(page(rows, 3))] });
    renderApp('/notifications', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-NOTIF-02.row.match-requested')).toBeInTheDocument();
    expect(api.count(ALL)).toBe(2);
  });

  test('a long text without spaces wraps inside its row', async () => {
    const long = 'm'.repeat(60);
    socialApi({
      [ALL]: json(page([{ ...matchRequest, text: long, time: ago(2 * DAY) }], 1)),
    });
    renderApp('/notifications', { as: user(), width: 360 });

    const text = await screen.findByText(long);
    expect(text.className).toMatch(/overflow-wrap|break/);
  });
});

describe('W-NOTIF-02 rows from the backend gaps contract', () => {
  const moderator = {
    ...voteReminder,
    id: 'n-moderator',
    kind: 'room_moderator' as const,
    text: "You're now a room moderator in Horror Thursdays",
    parts: [
      { text: "You're now a room moderator", strong: true },
      { text: ' in Horror Thursdays', strong: false },
    ],
    target_kind: 'room',
    target_id: 'r-horror',
    room: 'r-horror',
    read: false,
    time: ago(5 * MINUTE),
  };
  const decided = {
    ...voteReminder,
    id: 'n-decided',
    kind: 'night_decided' as const,
    text: 'Perfect Days won the vote',
    parts: [
      { text: 'Perfect Days', strong: true },
      { text: ' won the vote', strong: false },
    ],
    film: 976893,
    poster_path: '/perfect-days.jpg',
    time: ago(10 * MINUTE),
  };

  test("the server's strong runs are the bold part of the text (BG-SOC-07)", async () => {
    socialApi({ [ALL]: json(page([moderator, decided], 1)) });
    renderApp('/notifications', { as: user() });

    const row = await screen.findByTestId('W-NOTIF-02.row.room-moderator');
    expect(row).toHaveTextContent("You're now a room moderator in Horror Thursdays");
    const strong = row.querySelectorAll('strong');
    expect([...strong].map((part) => part.textContent)).toEqual(["You're now a room moderator"]);
    expect(row).toHaveAttribute('href', '/rooms/r-horror');
    const won = screen.getByTestId('W-NOTIF-02.row.night-decided');
    expect([...won.querySelectorAll('strong')].map((part) => part.textContent)).toEqual([
      'Perfect Days',
    ]);
    expect(won).toHaveAttribute('href', '/movie-nights/night-1');
  });

  test('one plain run (no key part from the server) keeps the guessed key part', async () => {
    socialApi({ [ALL]: json(page([matchRequest], 1)) });
    renderApp('/notifications', { as: user() });

    const row = await screen.findByTestId('W-NOTIF-02.row.match-requested');
    expect([...row.querySelectorAll('strong')].map((part) => part.textContent)).toEqual(['mert']);
  });

  test("a film notice leads with the film's poster, else the kind's icon (BG-SOC-08)", async () => {
    socialApi({
      [ALL]: json(
        page(
          [decided, { ...decided, id: 'n-decided-2', kind: 'night_live', poster_path: null }],
          0,
        ),
      ),
    });
    renderApp('/notifications', { as: user() });

    const row = await screen.findByTestId('W-NOTIF-02.row.night-decided');
    const poster = row.querySelector('img');
    expect(poster).toHaveAttribute('src', 'https://image.tmdb.org/t/p/w92/perfect-days.jpg');
    expect(poster).toHaveAttribute('alt', '');
    const live = screen.getByTestId('W-NOTIF-02.row.night-live');
    expect(live.querySelector('img')).toBeNull();
    expect(live.querySelector('[data-icon="play_circle"]')).not.toBeNull();
  });

  test("the actor's tick names the account type (BG-SOC-09)", async () => {
    socialApi({
      [ALL]: json(
        page(
          [
            {
              ...matchRequest,
              kind: 'match_approved',
              actor: { ...matchRequest.actor!, account_type: 'independent_cinema' },
            },
            matchRequest,
          ],
          1,
        ),
      ),
    });
    renderApp('/notifications', { as: user() });

    const approved = await screen.findByTestId('W-NOTIF-02.row.match-approved');
    expect(within(approved).getByRole('img', { name: 'Verified' })).toHaveAttribute(
      'title',
      'Verified independent cinema. This account was verified by the Solaris team.',
    );
    const requested = screen.getByTestId('W-NOTIF-02.row.match-requested');
    expect(within(requested).getByRole('img', { name: 'Verified' })).toHaveAttribute(
      'title',
      'Verified account. This account was verified by the Solaris team.',
    );
  });
});
