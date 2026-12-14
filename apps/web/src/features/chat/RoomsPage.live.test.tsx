import type { Schemas } from '@solaris/api-types';
import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { type FakeSocket, fakeSockets } from '../../test/fakeSocket.ts';
import { chatRoutes } from './routes.tsx';
import {
  ada,
  clubDetails,
  deniz,
  fakeApi,
  filmClub,
  type Handler,
  held,
  json,
  kadikoy,
  me,
  noContent,
  withDeniz,
} from './testing.ts';

// Live updates on the Rooms page (FR-11.8, FR-11.10, FR-11.14, WBS-16.6).

type Message = Schemas['MessageView'];

const text = (id: string, author: Schemas['ChatUser'], body: string, room = 'r-club'): Message => ({
  id,
  room,
  author,
  kind: 'text',
  body,
  created_at: '2026-12-02T20:00:00Z',
});

/** The Rooms page with the club open; `routes` add to or replace the fake API's answers. */
function openClub(routes: Record<string, Handler> = {}) {
  const api = fakeApi({
    'POST /api/auth/ws-ticket': json({ ticket: 't-1', expires_in: 30 }),
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([filmClub, kadikoy, withDeniz]),
    'GET /api/rooms/r-club': json(clubDetails),
    'POST /api/rooms/r-club/read': noContent(),
    'GET /api/rooms/r-club/messages': json([text('m1', ada, 'Friday at nine?')]),
    ...routes,
  });
  const sockets = fakeSockets();
  const router = createMemoryRouter(chatRoutes, { initialEntries: ['/rooms/r-club'] });
  render(<RouterProvider router={router} />);
  const count = (key: string) => api.keys().filter((called) => called === key).length;
  return { api, sockets, count };
}

/** Waits for the page's connection and opens it, as the server does. */
async function connected(sockets: ReturnType<typeof fakeSockets>): Promise<FakeSocket> {
  await vi.waitFor(() => expect(sockets.all()).toHaveLength(1));
  const socket = sockets.last();
  act(() => socket.open());
  return socket;
}

const timeline = () => screen.findByRole('list', { name: 'Messages' });

function receive(socket: FakeSocket, type: string, data: unknown) {
  act(() => socket.receive({ type, data }));
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test("another member's message appears as it arrives, with their name, and the room stays read", async () => {
  const { sockets, count } = openClub();
  await timeline();
  const socket = await connected(sockets);
  const reads = count('POST /api/rooms/r-club/read');

  receive(socket, 'chat.message', text('m2', deniz, 'On my way'));

  const item = (await screen.findByText('On my way')).closest('li');
  expect(item).toHaveTextContent('deniz');
  await vi.waitFor(() => expect(count('POST /api/rooms/r-club/read')).toBe(reads + 1));
});

test('my own message is shown once, whether the frame or the answer comes first', async () => {
  const mine = text('m2', ada, 'hello');
  const answer = held(json(mine, 201));
  const { sockets } = openClub({ 'POST /api/rooms/r-club/messages': answer.handler });
  const user = userEvent.setup();
  await timeline();
  const socket = await connected(sockets);

  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'hello{Enter}');
  receive(socket, 'chat.message', mine);
  // While it sends, the text box still holds "hello": look in the timeline only.
  expect(await within(await timeline()).findByText('hello')).toBeInTheDocument();
  await act(async () => answer.release());
  receive(socket, 'chat.message', mine);

  await vi.waitFor(() => expect(screen.getByRole('textbox', { name: 'Message' })).toHaveValue(''));
  expect(within(await timeline()).getAllByText('hello')).toHaveLength(1);
});

test('a deleted message says so and a removed one disappears, also when the catch-up was slower', async () => {
  const { sockets } = openClub({
    'GET /api/rooms/r-club/messages': json([
      text('m2', deniz, 'buy cheap pills'),
      text('m1', ada, 'Friday at nine?'),
    ]),
  });
  await timeline();
  const socket = await connected(sockets);

  receive(socket, 'chat.message_deleted', { room: 'r-club', id: 'm1' });
  receive(socket, 'chat.message_removed', { room: 'r-club', id: 'm2' });

  const items = within(await timeline()).getAllByRole('listitem');
  expect(items).toHaveLength(1);
  expect(items[0]).toHaveTextContent('Message deleted');
  expect(screen.queryByText('buy cheap pills')).not.toBeInTheDocument();
});

test('a spoiler mark hides the message live, and its removal shows it again', async () => {
  const { sockets } = openClub({
    'GET /api/rooms/r-club/messages': json([text('m2', deniz, 'Rosebud is the sled')]),
  });
  await timeline();
  const socket = await connected(sockets);

  receive(socket, 'chat.spoiler_mark', { room: 'r-club', id: 'm2', marked: true });

  expect(await screen.findByText('Marked as spoiler')).toBeInTheDocument();
  expect(screen.queryByText('Rosebud is the sled')).not.toBeInTheDocument();

  receive(socket, 'chat.spoiler_mark', { room: 'r-club', id: 'm2', marked: false });

  expect(await screen.findByText('Rosebud is the sled')).toBeInTheDocument();
  expect(screen.queryByText('Marked as spoiler')).not.toBeInTheDocument();
});

test('frames of another room do not touch the open timeline', async () => {
  const { sockets } = openClub();
  await timeline();
  const socket = await connected(sockets);

  receive(socket, 'chat.message', text('k1', deniz, 'Kadıköy tonight', 'r-kadikoy'));
  receive(socket, 'chat.message_deleted', { room: 'r-kadikoy', id: 'm1' });

  expect(screen.queryByText('Kadıköy tonight')).not.toBeInTheDocument();
  expect(screen.getByText('Friday at nine?')).toBeInTheDocument();
});

test('leaving on another device, or being removed, ends the room here', async () => {
  const { sockets, count } = openClub();
  await timeline();
  const socket = await connected(sockets);
  await vi.waitFor(() => expect(count('GET /api/rooms/mine')).toBeGreaterThanOrEqual(2));
  const lists = count('GET /api/rooms/mine');

  receive(socket, 'chat.member_left', { room: 'r-club', user: 'u-cem' });
  expect(screen.getByRole('textbox', { name: 'Message' })).toBeInTheDocument();

  receive(socket, 'chat.member_left', { room: 'r-club', user: ada.id });

  expect(await screen.findByText("You're no longer a member of this room.")).toBeInTheDocument();
  expect(screen.queryByRole('textbox', { name: 'Message' })).not.toBeInTheDocument();
  await vi.waitFor(() => expect(count('GET /api/rooms/mine')).toBeGreaterThan(lists));
});

test('a closed room says so and takes no more messages', async () => {
  const { sockets } = openClub();
  await timeline();
  const socket = await connected(sockets);

  receive(socket, 'chat.room_closed', { room: 'r-club' });

  expect(await screen.findByText('This room was closed.')).toBeInTheDocument();
  expect(screen.queryByRole('textbox', { name: 'Message' })).not.toBeInTheDocument();
});

test("a message in another room updates that room's unread counter", async () => {
  let rooms = [filmClub, kadikoy, withDeniz];
  const { sockets, count } = openClub({ 'GET /api/rooms/mine': () => Response.json(rooms) });
  await timeline();
  const socket = await connected(sockets);
  // The opening's own catch-up reload has finished.
  await vi.waitFor(() => expect(count('GET /api/rooms/mine')).toBeGreaterThanOrEqual(2));
  const lists = count('GET /api/rooms/mine');

  rooms = [filmClub, { ...kadikoy, unread: 1 }, withDeniz];
  receive(socket, 'chat.message', text('k1', deniz, 'Kadıköy tonight', 'r-kadikoy'));

  const list = screen.getByRole('list', { name: 'Your rooms' });
  const row = within(list).getByRole('link', { name: /Kadıköy/ });
  expect(await within(row).findByLabelText('1 unread')).toBeInTheDocument();
  expect(count('GET /api/rooms/mine')).toBe(lists + 1);
});

test('when the connection opens, messages sent before it are caught up', async () => {
  let history = [text('m1', ada, 'Friday at nine?')];
  const { sockets } = openClub({
    'GET /api/rooms/r-club/messages': () => Response.json(history),
  });
  await timeline();

  history = [text('m2', deniz, 'Sent while you were away'), ...history];
  await connected(sockets);

  expect(await screen.findByText('Sent while you were away')).toBeInTheDocument();
  expect(screen.getByText('Friday at nine?')).toBeInTheDocument();
});

test('a room that ends for the viewer drops its link to the plans (#209 review)', async () => {
  const { sockets } = openClub();
  await timeline();
  const socket = await connected(sockets);
  expect(screen.getByRole('link', { name: 'Nights and events' })).toBeInTheDocument();

  receive(socket, 'chat.member_left', { room: 'r-club', user: ada.id });

  expect(await screen.findByText("You're no longer a member of this room.")).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'Nights and events' })).not.toBeInTheDocument();
});

test('a closed room drops its link to the plans', async () => {
  const { sockets } = openClub();
  await timeline();
  const socket = await connected(sockets);

  receive(socket, 'chat.room_closed', { room: 'r-club' });

  expect(await screen.findByText('This room was closed.')).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'Nights and events' })).not.toBeInTheDocument();
});
