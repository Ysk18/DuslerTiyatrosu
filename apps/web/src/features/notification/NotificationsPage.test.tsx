import type { Schemas } from '@solaris/api-types';
import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { type FakeSocket, fakeSockets } from '../../test/fakeSocket.ts';
import {
  blueTickRemoved,
  fakeApi,
  type Handler,
  json,
  matchRequest,
  messages,
  noContent,
  NOW,
  page,
  releasedToday,
  removedReview,
  reportReviewed,
  settle,
  voteReminder,
} from './testing.ts';

// W-NOTIF-02: the notifications page (FR-12.4, FR-12.9).

const all = [matchRequest, messages, voteReminder, removedReview];

function renderAt(path: string, routes: Record<string, Handler> = {}) {
  const api = fakeApi({
    'POST /api/auth/ws-ticket': json({ ticket: 't-1', expires_in: 30 }),
    'GET /api/notifications/unread': json({ unread: 2 }),
    'GET /api/notifications?page=1': json(page(all, 2)),
    ...routes,
  });
  const sockets = fakeSockets();
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return { api, sockets, router };
}

const main = () => screen.getByRole('main');

/**
 * Opens the page's connection, as the server does, and waits for the page 0 it reloads on
 * opening (the fake API answers that with the same data, older than the frames sent next).
 */
async function connected(
  sockets: ReturnType<typeof fakeSockets>,
  api: ReturnType<typeof fakeApi>,
): Promise<FakeSocket> {
  await vi.waitFor(() => expect(sockets.all()).toHaveLength(1));
  const socket = sockets.last();
  const pages = api.count('GET /api/notifications?page=1');
  act(() => socket.open());
  await vi.waitFor(() => expect(api.count('GET /api/notifications?page=1')).toBe(pages + 1));
  await settle();
  return socket;
}

/** The "Unread" marks of the rows (the "Unread" tab has the same text). */
const unreadMarks = () =>
  within(main())
    .queryAllByRole('listitem')
    .filter((row) => within(row).queryByText('Unread'));

beforeEach(() => {
  // Only the date: the groups (Today, This week) are counted from it; timers stay real. Set
  // before signing in, so the session's expiry is counted from it too.
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(NOW);
  signIn('token');
});
afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
  vi.unstubAllGlobals();
  document.title = 'Solaris';
});

test('a signed-out visitor is asked to log in', () => {
  signOutLocally();
  fakeApi({});
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/notifications'] });
  render(<RouterProvider router={router} />);

  expect(screen.getByText('Log in to see your notifications.')).toBeInTheDocument();
});

test('lists the notifications newest first under Today, This week and Earlier', async () => {
  renderAt('/notifications');

  expect(
    await within(main()).findByRole('heading', { level: 1, name: 'Notifications' }),
  ).toBeInTheDocument();
  const today = await within(main()).findByRole('list', { name: 'Today' });
  expect(
    within(today)
      .getAllByRole('listitem')
      .map((row) => row.textContent),
  ).toEqual([
    expect.stringContaining('Match request from mert'),
    expect.stringContaining('3 new messages from deniz'),
  ]);
  expect(
    within(within(main()).getByRole('list', { name: 'This week' })).getByText(
      'Voting closes in 1 hour',
    ),
  ).toBeInTheDocument();
  expect(
    within(within(main()).getByRole('list', { name: 'Earlier' })).getByText(/review was removed/),
  ).toBeInTheDocument();
  expect(within(main()).getByText('2 unread')).toBeInTheDocument();
});

test('the Unread tab lists only unread ones and keeps its place in the address', async () => {
  const { api, router } = renderAt('/notifications', {
    'GET /api/notifications?page=1&unread=true': json(page([matchRequest, messages], 2)),
  });
  const user = userEvent.setup();
  await within(main()).findByRole('list', { name: 'Today' });

  await user.click(within(main()).getByRole('tab', { name: 'Unread' }));

  expect(within(main()).getByRole('tab', { name: 'Unread' })).toHaveAttribute(
    'aria-selected',
    'true',
  );
  expect(router.state.location.search).toBe('?filter=unread');
  await vi.waitFor(() => expect(api.keys()).toContain('GET /api/notifications?page=1&unread=true'));
  await vi.waitFor(() =>
    expect(within(main()).queryByText('Voting closes in 1 hour')).not.toBeInTheDocument(),
  );
  expect(within(main()).getByText('Match request from mert')).toBeInTheDocument();
});

test('"Load more" adds the next page of 20', async () => {
  const first = Array.from({ length: 20 }, (_, i) => ({
    ...voteReminder,
    id: `n-${i}`,
    text: `Reminder ${i}`,
  }));
  const { api } = renderAt('/notifications', {
    'GET /api/notifications?page=1': json(page(first, 0, { has_more: true })),
    'GET /api/notifications?page=2': json(page([removedReview], 0, { page: 2 })),
  });
  const user = userEvent.setup();

  await user.click(await within(main()).findByRole('button', { name: 'Load more' }));

  expect(await within(main()).findByText(/review was removed/)).toBeInTheDocument();
  expect(within(main()).getByText('Reminder 0')).toBeInTheDocument();
  expect(api.keys()).toContain('GET /api/notifications?page=2');
  expect(within(main()).queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
});

test('nothing to show says "You\'re all caught up"', async () => {
  renderAt('/notifications', {
    'GET /api/notifications?page=1': json(page([], 0)),
    'GET /api/notifications/unread': json({ unread: 0 }),
  });

  expect(
    await within(main()).findByRole('heading', { name: "You're all caught up" }),
  ).toBeInTheDocument();
  expect(screen.getByTestId('W-NOTIF-02.all-caught-up')).toBeInTheDocument();
  expect(
    within(main()).getByText(
      'Match requests, Movie Nights, events and release reminders will show up here.',
    ),
  ).toBeInTheDocument();
  expect(within(main()).queryByRole('button', { name: 'Mark all as read' })).toBeNull();
});

test('opening a row marks it read and goes to its target; a row without one only marks it', async () => {
  const { api, router } = renderAt('/notifications', {
    'POST /api/notifications/n-removed/read': noContent(),
    'POST /api/notifications/n-match/read': noContent(),
    'GET /api/notifications?page=1': json(
      page([matchRequest, { ...removedReview, read: false }], 2),
    ),
  });
  const user = userEvent.setup();

  await user.click(await within(main()).findByRole('button', { name: /review was removed/ }));
  await vi.waitFor(() => expect(api.keys()).toContain('POST /api/notifications/n-removed/read'));
  expect(router.state.location.pathname).toBe('/notifications');

  await user.click(within(main()).getByRole('link', { name: /Match request from mert/ }));
  expect(api.keys()).toContain('POST /api/notifications/n-match/read');
  expect(router.state.location.pathname).toBe('/twins');
});

test('a decision on the blue tick application opens the verified account page', async () => {
  const { api, router } = renderAt('/notifications', {
    'POST /api/notifications/n-revoked/read': noContent(),
    'GET /api/notifications?page=1': json(page([blueTickRemoved], 1)),
  });
  const user = userEvent.setup();

  const row = await within(main()).findByRole('link', { name: /blue tick was removed/ });
  expect(row).toHaveAttribute('data-testid', 'W-NOTIF-02.row.verification-revoked');
  await user.click(row);
  expect(api.keys()).toContain('POST /api/notifications/n-revoked/read');
  expect(router.state.location.pathname).toBe('/settings/verified');
});

test('a release reminder opens the film page', async () => {
  const { api, router } = renderAt('/notifications', {
    'POST /api/notifications/n-release/read': noContent(),
    'GET /api/notifications?page=1': json(page([releasedToday], 1)),
  });
  const user = userEvent.setup();

  const row = await within(main()).findByRole('link', { name: /Today in cinemas: Inception/ });
  expect(row).toHaveAttribute('data-testid', 'W-NOTIF-02.row.release-reminder');
  await user.click(row);
  expect(api.keys()).toContain('POST /api/notifications/n-release/read');
  expect(router.state.location.pathname).toBe('/film/27205');
});

test('a reviewed report only marks itself read and never opens the content', async () => {
  const { api, router } = renderAt('/notifications', {
    'POST /api/notifications/n-report/read': noContent(),
    'GET /api/notifications?page=1': json(page([reportReviewed], 1)),
  });
  const user = userEvent.setup();

  const row = await within(main()).findByRole('button', { name: /Your report was reviewed/ });
  expect(row).toHaveAttribute('data-testid', 'W-NOTIF-02.row.report-reviewed');
  await user.click(row);
  await vi.waitFor(() => expect(api.keys()).toContain('POST /api/notifications/n-report/read'));
  expect(router.state.location.pathname).toBe('/notifications');
});

test('"Mark all as read" marks every row read', async () => {
  const { api } = renderAt('/notifications', {
    'POST /api/notifications/read-all': noContent(),
  });
  const user = userEvent.setup();
  await within(main()).findByRole('list', { name: 'Today' });

  const markAll = within(main()).getByRole('button', { name: 'Mark all as read' });
  expect(markAll).toHaveAttribute('data-testid', 'W-NOTIF-02.mark-all-read');
  await user.click(markAll);

  expect(api.keys()).toContain('POST /api/notifications/read-all');
  await vi.waitFor(() => expect(unreadMarks()).toEqual([]));
  expect(screen.getByTestId('W-NOTIF-02.unread')).toHaveTextContent('0 unread');
  expect(screen.queryByTestId('W-NOTIF-02.mark-all-read')).not.toBeInTheDocument();
});

test('a failed load can be tried again', async () => {
  let fail = true;
  renderAt('/notifications', {
    'GET /api/notifications?page=1': () =>
      fail
        ? Response.json({ error: { code: 'internal', message: 'x' } }, { status: 500 })
        : Response.json(page(all, 2)),
  });
  const user = userEvent.setup();

  expect(await within(main()).findByText("Couldn't load your notifications.")).toBeInTheDocument();
  fail = false;
  await user.click(within(main()).getByRole('button', { name: 'Try again' }));

  expect(await within(main()).findByText('Match request from mert')).toBeInTheDocument();
});

test('a live notification goes to the top, a combined one moves there, and reads follow', async () => {
  const { api, sockets } = renderAt('/notifications');
  const today = await within(main()).findByRole('list', { name: 'Today' });
  const socket = await connected(sockets, api);

  const arrived: Schemas['NotificationView'] = {
    ...matchRequest,
    id: 'n-new',
    text: 'Match request from deniz',
  };
  act(() =>
    socket.receive({ type: 'notification.created', data: { notification: arrived, unread: 3 } }),
  );
  const combined = { ...messages, text: '4 new messages from deniz', count: 4 };
  act(() =>
    socket.receive({ type: 'notification.updated', data: { notification: combined, unread: 3 } }),
  );

  const rows = () =>
    within(within(main()).getByRole('list', { name: 'Today' })).getAllByRole('listitem');
  await vi.waitFor(() =>
    expect(rows().map((row) => row.textContent)).toEqual([
      expect.stringContaining('4 new messages from deniz'),
      expect.stringContaining('Match request from deniz'),
      expect.stringContaining('Match request from mert'),
    ]),
  );
  expect(today).toBeInTheDocument();
  expect(unreadMarks()).toHaveLength(3);

  act(() => socket.receive({ type: 'notification.read', data: { id: 'n-new', unread: 2 } }));
  expect(within(rows()[1]).queryByText('Unread')).not.toBeInTheDocument();
  expect(within(main()).getByText('2 unread')).toBeInTheDocument();
});

test('a notification deleted on the server leaves the list', async () => {
  const { api, sockets } = renderAt('/notifications');
  expect(await within(main()).findByText('Voting closes in 1 hour')).toBeInTheDocument();
  const socket = await connected(sockets, api);

  act(() =>
    socket.receive({
      type: 'notification.deleted',
      data: { ids: ['n-vote', 'n-match'], unread: 1 },
    }),
  );

  await vi.waitFor(() =>
    expect(within(main()).queryByText('Voting closes in 1 hour')).not.toBeInTheDocument(),
  );
  expect(within(main()).queryByText('Match request from mert')).not.toBeInTheDocument();
  expect(within(main()).getByText('3 new messages from deniz')).toBeInTheDocument();
  expect(within(main()).getByText('1 unread')).toBeInTheDocument();
});
