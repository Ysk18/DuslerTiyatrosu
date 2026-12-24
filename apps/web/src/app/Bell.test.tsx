import type { Schemas } from '@solaris/api-types';
import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { refreshSession, setUser, signIn, signOutLocally } from '../api/session.ts';
import { appRoutes } from './router.tsx';
import { type FakeSocket, fakeSockets } from '../test/fakeSocket.ts';
import { photoIn, photoUrls } from '../test/photo.ts';
import {
  fakeApi,
  type Handler,
  json,
  matchRequest,
  messages,
  noContent,
  NOW,
  page,
  removedReview,
  settle,
  voteReminder,
} from '../notifications/testing.ts';

// W-NOTIF-01: the bell (C-BELL) in the shell's top bar, its dropdown and the live arrival toast
// (FR-12.9). Moved from features/notification with the shell; the behaviour is unchanged.

const latest = [matchRequest, messages, voteReminder, removedReview];

function renderApp(routes: Record<string, Handler> = {}) {
  const api = fakeApi({
    'POST /api/auth/ws-ticket': json({ ticket: 't-1', expires_in: 30 }),
    'GET /api/notifications/unread': json({ unread: 2 }),
    'GET /api/notifications?page=1': json(page(latest, 2)),
    ...routes,
  });
  const sockets = fakeSockets();
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/'] });
  render(<RouterProvider router={router} />);
  return { api, sockets, router };
}

const bell = (unread: number) =>
  screen.findByRole('button', {
    name: unread ? `Notifications, ${unread} unread` : 'Notifications',
  });

/**
 * Opens the bell's connection, as the server does, and waits for the counter it reads again on
 * opening (the fake API answers that with the same data, older than the frames sent next).
 */
async function connected(
  sockets: ReturnType<typeof fakeSockets>,
  api: ReturnType<typeof fakeApi>,
): Promise<FakeSocket> {
  await vi.waitFor(() => expect(sockets.all()).toHaveLength(1));
  const socket = sockets.last();
  const counts = api.count('GET /api/notifications/unread');
  act(() => socket.open());
  await vi.waitFor(() => expect(api.count('GET /api/notifications/unread')).toBe(counts + 1));
  await settle();
  return socket;
}

function receive(socket: FakeSocket, type: string, data: unknown) {
  act(() => socket.receive({ type, data }));
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.title = 'Solaris';
});

describe('the bell', () => {
  test('a signed-out visitor has no bell', () => {
    signOutLocally();
    fakeApi({});
    const router = createMemoryRouter(appRoutes, { initialEntries: ['/'] });
    render(<RouterProvider router={router} />);

    expect(screen.queryByRole('button', { name: /Notifications/ })).not.toBeInTheDocument();
  });

  test('shows the unread counter in the header and the tab title', async () => {
    renderApp();

    const button = await bell(2);

    expect(within(screen.getByRole('banner')).getByRole('button', { name: /Notifications/ })).toBe(
      button,
    );
    expect(button).toHaveTextContent('2');
    expect(document.title).toBe('(2) Home · Solaris');
  });

  test('opens the latest five, with "Mark all as read" and "See all"', async () => {
    const six = [...latest, { ...voteReminder, id: 'n-5' }, { ...voteReminder, id: 'n-6' }];
    renderApp({ 'GET /api/notifications?page=1': json(page(six, 2)) });
    const user = userEvent.setup();

    await user.click(await bell(2));

    const dropdown = await screen.findByRole('region', { name: 'Latest notifications' });
    const rows = await within(dropdown).findAllByRole('listitem');
    expect(rows).toHaveLength(5);
    expect(rows[0]).toHaveTextContent('Match request from mert');
    expect(within(rows[0]).getByLabelText('Verified')).toBeInTheDocument();
    expect(within(rows[0]).getByText('Unread')).toBeInTheDocument();
    expect(within(rows[2]).queryByText('Unread')).not.toBeInTheDocument();
    expect(within(dropdown).getByRole('link', { name: 'See all' })).toHaveAttribute(
      'href',
      '/notifications',
    );
    expect(within(dropdown).getByRole('button', { name: 'Mark all as read' })).toBeInTheDocument();
  });

  test('the dropdown says how many are unread and when each came, in words', async () => {
    vi.useFakeTimers({ toFake: ['Date'] });
    vi.setSystemTime(NOW);
    signIn('token');
    renderApp();
    const user = userEvent.setup();

    await user.click(await bell(2));

    const dropdown = await screen.findByTestId('W-NOTIF-01.panel');
    expect(within(dropdown).getByTestId('W-NOTIF-01.unread')).toHaveTextContent('2 unread');
    const row = await within(dropdown).findByTestId('W-NOTIF-01.row.match-requested');
    expect(within(row).getByText('5 min')).toBeInTheDocument();
    // The person is the bold key part, not the whole text (RR-011).
    expect(within(row).getByText('mert').tagName).toBe('STRONG');
  });

  // BG-SOC-07, BG-SOC-08: the server's key part and the film's poster, as on W-NOTIF-02.
  test("the dropdown draws the server's key part and a film notice's poster", async () => {
    const live = {
      ...voteReminder,
      id: 'n-live',
      kind: 'night_live' as const,
      text: 'Starting now: Perfect Days',
      parts: [
        { text: 'Starting now:', strong: true },
        { text: ' Perfect Days', strong: false },
      ],
      film: 976893,
      poster_path: '/perfect-days.jpg',
    };
    renderApp({ 'GET /api/notifications?page=1': json(page([live], 0)) });
    const user = userEvent.setup();

    await user.click(await bell(2));

    const row = await screen.findByTestId('W-NOTIF-01.row.night-live');
    expect(within(row).getByText('Starting now:').tagName).toBe('STRONG');
    expect(row.querySelector('img')).toHaveAttribute(
      'src',
      'https://image.tmdb.org/t/p/w92/perfect-days.jpg',
    );
  });

  test('the bell, its counter, the dropdown and its rows carry test ids', async () => {
    renderApp();
    const user = userEvent.setup();

    const button = await bell(2);
    expect(button).toHaveAttribute('data-testid', 'W-NOTIF-01.bell');
    expect(screen.getByTestId('W-NOTIF-01.count')).toHaveTextContent('2');
    await user.click(button);

    const dropdown = await screen.findByTestId('W-NOTIF-01.panel');
    // By kind, so a test finds the newest row of a kind without its id.
    expect(await within(dropdown).findByTestId('W-NOTIF-01.row.match-requested')).toHaveTextContent(
      'Match request from mert',
    );
    expect(within(dropdown).getByTestId('W-NOTIF-01.row.content-removed')).toBeInTheDocument();
    expect(within(dropdown).getByTestId('W-NOTIF-01.mark-all-read')).toBeInTheDocument();
    expect(within(dropdown).getByTestId('W-NOTIF-01.see-all')).toHaveAttribute(
      'href',
      '/notifications',
    );
  });

  test('a row opens its target, marks it read and closes the dropdown', async () => {
    let unreadNow = 2;
    const { api, router } = renderApp({
      'GET /api/notifications/unread': () => Response.json({ unread: unreadNow }),
      'POST /api/notifications/n-match/read': () => {
        unreadNow = 1;
        return new Response(null, { status: 204 });
      },
    });
    const user = userEvent.setup();
    await user.click(await bell(2));

    await user.click(await screen.findByRole('link', { name: /Match request from mert/ }));

    expect(router.state.location.pathname).toBe('/twins');
    expect(router.state.location.search).toBe('?tab=requests');
    expect(api.keys()).toContain('POST /api/notifications/n-match/read');
    expect(screen.queryByRole('region', { name: 'Latest notifications' })).not.toBeInTheDocument();
    expect(await bell(1)).toBeInTheDocument();
  });

  test('each kind opens the page where it can be acted on; removals open nothing', async () => {
    renderApp();
    const user = userEvent.setup();
    await user.click(await bell(2));
    const dropdown = await screen.findByRole('region', { name: 'Latest notifications' });

    expect(within(dropdown).getByRole('link', { name: /new messages from deniz/ })).toHaveAttribute(
      'href',
      '/rooms/r-deniz',
    );
    expect(within(dropdown).getByRole('link', { name: /Voting closes/ })).toHaveAttribute(
      'href',
      '/movie-nights/night-1',
    );
    expect(within(dropdown).queryByRole('link', { name: /review was removed/ })).toBeNull();
    expect(within(dropdown).getByText(/review was removed/)).toBeInTheDocument();
  });

  test('"Mark all as read" clears the counter', async () => {
    const { api } = renderApp({ 'POST /api/notifications/read-all': noContent() });
    const user = userEvent.setup();
    await user.click(await bell(2));

    await user.click(await screen.findByRole('button', { name: 'Mark all as read' }));

    expect(api.keys()).toContain('POST /api/notifications/read-all');
    expect(await bell(0)).toBeInTheDocument();
    expect(document.title).toBe('Home · Solaris');
  });

  // WDI-007: it said "You're all caught up" beside a counter of 2.
  test('a failed load says so and can be tried again', async () => {
    let broken = true;
    renderApp({
      'GET /api/notifications?page=1': () =>
        broken
          ? json({ error: { code: 'internal', message: 'x' } }, 500)()
          : json(page(latest, 2))(),
    });
    const user = userEvent.setup();
    await user.click(await bell(2));

    const dropdown = await screen.findByRole('region', { name: 'Latest notifications' });
    expect(await within(dropdown).findByRole('alert')).toHaveTextContent("Couldn't load this.");
    expect(dropdown).not.toHaveTextContent('all caught up');

    broken = false;
    await user.click(within(dropdown).getByRole('button', { name: 'Try again' }));
    expect(await within(dropdown).findAllByRole('listitem')).toHaveLength(4);
  });

  test('arrow keys move through the rows; Esc closes and gives focus back to the bell', async () => {
    renderApp();
    const user = userEvent.setup();
    const button = await bell(2);
    await user.click(button);
    await screen.findAllByRole('listitem');

    await user.keyboard('{ArrowDown}');
    expect(screen.getByRole('link', { name: /Match request from mert/ })).toHaveFocus();
    await user.keyboard('{ArrowDown}');
    expect(screen.getByRole('link', { name: /new messages from deniz/ })).toHaveFocus();
    await user.keyboard('{ArrowUp}');
    expect(screen.getByRole('link', { name: /Match request from mert/ })).toHaveFocus();

    await user.keyboard('{Escape}');
    expect(screen.queryByRole('region', { name: 'Latest notifications' })).not.toBeInTheDocument();
    expect(button).toHaveFocus();
  });
});

describe('live', () => {
  test('a new notification raises the counter and shows a toast that opens it', async () => {
    const { api, sockets, router } = renderApp({
      'POST /api/notifications/n-new/read': noContent(),
    });
    const user = userEvent.setup();
    await bell(2);
    const socket = await connected(sockets, api);

    const arrived = { ...messages, id: 'n-new', text: 'New message from deniz', count: 1 };
    receive(socket, 'notification.created', { notification: arrived, unread: 3 });

    expect(await bell(3)).toBeInTheDocument();
    expect(document.title).toBe('(3) Home · Solaris');
    const toast = await screen.findByRole('status', { name: 'New notification' });
    expect(toast).toHaveTextContent('New message from deniz');

    await user.click(within(toast).getByRole('link', { name: /New message from deniz/ }));
    expect(router.state.location.pathname).toBe('/rooms/r-deniz');
    expect(screen.queryByRole('status', { name: 'New notification' })).not.toBeInTheDocument();
  });

  test('the toast leaves after 6 s, waits while hovered, and ✕ dismisses it', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { api, sockets } = renderApp();
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    await bell(2);
    const socket = await connected(sockets, api);
    const toast = () => screen.queryByRole('status', { name: 'New notification' });

    receive(socket, 'notification.created', { notification: matchRequest, unread: 3 });
    expect(toast()).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(6000));
    expect(toast()).not.toBeInTheDocument();

    receive(socket, 'notification.updated', { notification: messages, unread: 3 });
    await user.hover(toast()!);
    act(() => vi.advanceTimersByTime(10_000));
    expect(toast()).toBeInTheDocument();
    await user.unhover(toast()!);
    act(() => vi.advanceTimersByTime(6000));
    expect(toast()).not.toBeInTheDocument();

    receive(socket, 'notification.created', { notification: voteReminder, unread: 4 });
    await user.click(screen.getByRole('button', { name: 'Dismiss' }));
    expect(toast()).not.toBeInTheDocument();
    expect(await bell(4)).toBeInTheDocument();
  });

  test('a read frame that comes before the answer is not counted twice', async () => {
    let unreadNow = 3;
    let answer = () => {};
    const { api, sockets } = renderApp({
      'GET /api/notifications/unread': () => Response.json({ unread: unreadNow }),
      'GET /api/notifications?page=1': json(page(latest, 3)),
      'POST /api/notifications/n-match/read': () =>
        new Promise<Response>((resolve) => {
          answer = () => {
            unreadNow = 2;
            resolve(new Response(null, { status: 204 }));
          };
        }),
    });
    const user = userEvent.setup();
    await user.click(await bell(3));
    await screen.findAllByRole('listitem');
    const socket = await connected(sockets, api);

    await user.click(screen.getByRole('link', { name: /Match request from mert/ }));
    // The server pushes the read to this tab too, before the POST answers.
    receive(socket, 'notification.read', { id: 'n-match', unread: 2 });
    expect(await bell(2)).toBeInTheDocument();

    await act(async () => answer());
    await settle();
    expect(await bell(2)).toBeInTheDocument();
    expect(api.keys()).toContain('POST /api/notifications/n-match/read');
  });

  test('a counter change does not restart the toast timer', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { api, sockets } = renderApp();
    await bell(2);
    const socket = await connected(sockets, api);
    const toast = () => screen.queryByRole('status', { name: 'New notification' });

    receive(socket, 'notification.created', { notification: matchRequest, unread: 3 });
    act(() => vi.advanceTimersByTime(4000));
    receive(socket, 'notification.read', { id: 'n-other', unread: 2 });
    expect(toast()).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(2000));
    expect(toast()).not.toBeInTheDocument();
  });

  test('reading on another device lowers the counter here', async () => {
    const { api, sockets } = renderApp();
    const user = userEvent.setup();
    await user.click(await bell(2));
    await screen.findAllByRole('listitem');
    const socket = await connected(sockets, api);

    receive(socket, 'notification.read', { id: 'n-match', unread: 1 });

    expect(await bell(1)).toBeInTheDocument();
    const row = screen.getByRole('link', { name: /Match request from mert/ }).closest('li')!;
    await vi.waitFor(() => expect(within(row).queryByText('Unread')).not.toBeInTheDocument());

    receive(socket, 'notification.read', { id: null, unread: 0 });
    expect(await bell(0)).toBeInTheDocument();
    expect(screen.queryAllByText('Unread')).toEqual([]);
  });

  test('a notification deleted on the server leaves the dropdown, and the counter follows', async () => {
    const { api, sockets } = renderApp();
    const user = userEvent.setup();
    await user.click(await bell(2));
    await screen.findByRole('link', { name: /Voting closes in 1 hour/ });
    const socket = await connected(sockets, api);

    receive(socket, 'notification.deleted', { ids: ['n-vote', 'n-unknown'], unread: 1 });

    expect(await bell(1)).toBeInTheDocument();
    expect(screen.queryByRole('link', { name: /Voting closes in 1 hour/ })).not.toBeInTheDocument();
    expect(screen.getByRole('link', { name: /Match request from mert/ })).toBeInTheDocument();
  });

  test('when the connection opens, the counter is read again', async () => {
    let unread = 2;
    const { sockets, api } = renderApp({
      'GET /api/notifications/unread': () => Response.json({ unread }),
    });
    await bell(2);

    unread = 5;
    await connected(sockets, api);

    expect(await bell(5)).toBeInTheDocument();
    expect(api.count('GET /api/notifications/unread')).toBe(2);
  });
});

describe('the counter and the session', () => {
  const ada: Schemas['Me'] = {
    id: '0195f3a0-0000-7000-8000-000000000001',
    username: 'ada',
    email: 'ada@example.com',
    role: 'user',
    country: 'TR',
    created_at: '2026-11-01T00:00:00Z',
    google_linked: false,
    has_password: true,
    passkey_count: 0,
  };

  test('a refreshed access token keeps the counter', async () => {
    signIn('token', ada);
    const { api, sockets } = renderApp({
      'POST /api/auth/refresh': json({
        access_token: 'token-2',
        token_type: 'Bearer',
        expires_in: 900,
        user: ada,
      }),
    });
    // The open connection stays open, so nothing reads the counter again.
    await connected(sockets, api);

    await act(async () => {
      await refreshSession();
    });
    await settle();

    expect(api.count('POST /api/auth/refresh')).toBe(1);
    expect(await bell(2)).toHaveTextContent('2');
    expect(document.title).toBe('(2) Home · Solaris');
  });

  test('a changed setting of the account keeps the counter', async () => {
    signIn('token', ada);
    renderApp();
    await bell(2);

    act(() => setUser({ ...ada, country: 'DE' }));

    expect(await bell(2)).toHaveTextContent('2');
  });

  test('another account does not see the counter of the one before', async () => {
    signIn('token', ada);
    renderApp();
    await bell(2);

    act(() => signIn('token-b', { ...ada, id: '0195f3a0-0000-7000-8000-000000000002' }));

    expect(await bell(0)).toBeInTheDocument();
  });
});

// #485: a person's notice leads with their photo when the reader may see it, else the initial.
describe("the actor's photo", () => {
  /** The photo's answer, in this fake API's shape. */
  const photo = () => new Response('image', { headers: { 'Content-Type': 'image/png' } });
  const withPhoto = { ...matchRequest, actor: { ...matchRequest.actor!, photo_version: 'v1' } };

  test('a row shows the photo the server sent; without a version, the initial', async () => {
    photoUrls();
    const { api } = renderApp({
      'GET /api/notifications?page=1': json(page([withPhoto, messages], 2)),
      'GET /api/profiles/mert/photo?v=v1': photo,
    });
    const user = userEvent.setup();

    await user.click(await bell(2));

    const dropdown = await screen.findByTestId('W-NOTIF-01.panel');
    const mert = await within(dropdown).findByTestId('W-NOTIF-01.row.match-requested');
    await vi.waitFor(() => expect(photoIn(mert)).toHaveAttribute('src', 'blob:photo'));
    const deniz = within(dropdown).getByTestId('W-NOTIF-01.row.direct-message');
    expect(photoIn(deniz)).toBeNull();
    expect(api.keys().filter((key) => key.includes('/photo'))).toEqual([
      'GET /api/profiles/mert/photo?v=v1',
    ]);
  });

  test('the toast of a new notice shows the photo too', async () => {
    photoUrls();
    const { api, sockets } = renderApp({ 'GET /api/profiles/mert/photo?v=v1': photo });
    await bell(2);
    const socket = await connected(sockets, api);

    receive(socket, 'notification.created', { notification: withPhoto, unread: 3 });

    const toast = await screen.findByRole('status', { name: 'New notification' });
    await vi.waitFor(() => expect(photoIn(toast)).toHaveAttribute('src', 'blob:photo'));
  });
});
