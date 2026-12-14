import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { chatRoutes } from './routes.tsx';
import {
  ada,
  cem,
  clubDetails,
  deniz,
  fakeApi,
  filmClub,
  type Handler,
  json,
  me,
  noContent,
  withDeniz,
} from './testing.ts';

// Report and Block in chat (FR-02.11): the dialogs are the identity area's (W-SAFETY-02,
// W-SAFETY-03); these tests check where the chat pages offer them and what they leave.

type Message = Schemas['MessageView'];

const REPORT = 'POST /api/reports';

const text = (id: string, author: Schemas['ChatUser'], body: string): Message => ({
  id,
  room: 'r-club',
  author,
  kind: 'text',
  body,
  created_at: '2026-11-28T20:00:00Z',
});

// Newest first, as the API answers.
const history: Message[] = [
  text('m5', deniz, 'Another one from deniz'),
  { ...text('m4', cem, 'He dies at the end'), spoiler: { film: 976893 } },
  { id: 'm3', room: 'r-club', author: deniz, kind: 'deleted', created_at: '2026-11-28T19:58:00Z' },
  {
    id: 'm2',
    room: 'r-club',
    author: deniz,
    kind: 'card',
    card: { type: 'movie_night', id: 'n1' },
    created_at: '2026-11-28T19:57:00Z',
  },
  text('m1', ada, 'Friday at nine?'),
];

const asMember: Schemas['RoomDetails'] = { ...clubDetails, role: 'member' };

function renderAt(path: string) {
  const router = createMemoryRouter(chatRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

function room(routes: Record<string, Handler>, details = asMember) {
  return fakeApi({
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([filmClub]),
    'GET /api/rooms/r-club': json(details),
    'POST /api/rooms/r-club/read': noContent(),
    'GET /api/rooms/r-club/messages': json(history),
    'GET /api/rooms/r-club/members': json([
      { user: ada, role: 'member' },
      { user: deniz, role: 'owner' },
      { user: cem, role: 'member' },
    ]),
    'GET /api/films/976893': json({
      film: {
        id: 976893,
        title: 'Perfect Days',
        original_title: 'Perfect Days',
        genres: [],
        directors: [],
      },
    }),
    ...routes,
  });
}

async function items() {
  const list = await screen.findByRole('list', { name: 'Messages' });
  return within(list).getAllByRole('listitem');
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test("Report and Block are on other members' messages only", async () => {
  room({});
  renderAt('/rooms/r-club');

  const [mine, card, deleted, spoiler, other] = await items();

  for (const item of [mine, card, deleted]) {
    expect(within(item).queryByRole('button', { name: /^Report/ })).not.toBeInTheDocument();
    expect(within(item).queryByRole('button', { name: /^Block/ })).not.toBeInTheDocument();
  }
  expect(within(spoiler).getByRole('button', { name: 'Block @cem' })).toBeInTheDocument();
  expect(
    within(other).getByRole('button', { name: 'Report message by deniz' }),
  ).toBeInTheDocument();
});

test('a message is reported with its text and the room it is in', async () => {
  const api = room({ [REPORT]: noContent() });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const other = (await items())[4];

  await user.click(within(other).getByRole('button', { name: 'Report message by deniz' }));
  const dialog = screen.getByRole('dialog', { name: 'Report message' });
  expect(dialog).toHaveTextContent('In Slow Cinema Club');
  expect(dialog).toHaveTextContent('Another one from deniz');
  await user.click(within(dialog).getByRole('radio', { name: 'Harassment' }));
  await user.click(within(dialog).getByTestId('W-SAFETY-03.send'));

  expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
  expect(api.bodyOf(REPORT)).toEqual({
    target: { kind: 'message', id: 'm5' },
    reason: 'harassment',
    comment: null,
  });
  expect(screen.getByTestId('W-SAFETY-03.also-block')).toHaveTextContent('Also block @deniz');
});

test('reporting a spoiler does not show its text', async () => {
  room({});
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const spoiler = (await items())[3];

  await user.click(within(spoiler).getByRole('button', { name: 'Report message by cem' }));

  const dialog = screen.getByRole('dialog', { name: 'Report message' });
  expect(dialog).not.toHaveTextContent('He dies at the end');
});

test('blocking an author drops their messages and says so', async () => {
  const api = room({ [`PUT /api/users/me/blocks/${deniz.id}`]: noContent() });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const other = (await items())[4];

  await user.click(within(other).getByRole('button', { name: 'Block @deniz' }));
  const dialog = screen.getByRole('dialog', { name: 'Block @deniz?' });
  await user.click(within(dialog).getByTestId('W-SAFETY-02.block'));

  expect(await screen.findByTestId('W-CHAT-07.toast')).toHaveTextContent('@deniz is blocked.');
  expect(api.keys()).toContain(`PUT /api/users/me/blocks/${deniz.id}`);
  const left = await items();
  // The card and the deleted message were deniz's too.
  expect(left).toHaveLength(2);
  expect(left[0]).toHaveTextContent('Friday at nine?');
  expect(left[1]).toHaveTextContent('Spoiler');
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('"Also block" after a report drops the author\'s messages too', async () => {
  room({ [REPORT]: noContent(), [`PUT /api/users/me/blocks/${cem.id}`]: noContent() });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const spoiler = (await items())[3];

  await user.click(within(spoiler).getByRole('button', { name: 'Report message by cem' }));
  await user.click(screen.getByRole('radio', { name: 'Spoiler' }));
  await user.click(screen.getByTestId('W-SAFETY-03.send'));
  await user.click(await screen.findByTestId('W-SAFETY-03.also-block'));
  await user.click(screen.getByTestId('W-SAFETY-02.block'));

  expect(await screen.findByTestId('W-CHAT-07.toast')).toHaveTextContent('@cem is blocked.');
  const left = await items();
  expect(left.some((item) => item.textContent?.includes('Spoiler'))).toBe(false);
});

test('a member reports the room from its info; its owner cannot', async () => {
  const api = room({ [REPORT]: noContent() });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const info = await screen.findByRole('complementary', { name: 'Room info' });

  await user.click(await within(info).findByRole('button', { name: 'Report room' }));
  const dialog = screen.getByRole('dialog', { name: 'Report room' });
  expect(dialog).toHaveTextContent('Slow Cinema Club');
  expect(within(dialog).queryByText(/Block/)).not.toBeInTheDocument();
  await user.click(within(dialog).getByRole('radio', { name: 'Spam' }));
  await user.click(within(dialog).getByTestId('W-SAFETY-03.send'));

  await screen.findByRole('dialog', { name: 'Thanks for reporting' });
  expect(api.bodyOf(REPORT)).toEqual({
    target: { kind: 'room', id: 'r-club' },
    reason: 'spam',
    comment: null,
  });
  expect(screen.queryByTestId('W-SAFETY-03.also-block')).not.toBeInTheDocument();
});

test('the owner is not offered to report their own room', async () => {
  room({}, clubDetails);
  renderAt('/rooms/r-club');
  const info = await screen.findByRole('complementary', { name: 'Room info' });

  await within(info).findByRole('button', { name: 'Leave room' });
  expect(within(info).queryByRole('button', { name: 'Report room' })).not.toBeInTheDocument();
});

// A private conversation (M-CHAT-09's web twin)

function conversation(routes: Record<string, Handler>) {
  return fakeApi({
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([withDeniz]),
    'GET /api/rooms/r-deniz': json({
      id: 'r-deniz',
      kind: 'direct',
      name: null,
      role: 'member',
      members: 2,
    }),
    'POST /api/rooms/r-deniz/read': noContent(),
    'GET /api/rooms/r-deniz/messages': json([{ ...text('d1', deniz, 'Hi'), room: 'r-deniz' }]),
    ...routes,
  });
}

test('in a conversation the other user is reported as a user', async () => {
  const api = conversation({ [REPORT]: noContent() });
  const user = userEvent.setup();
  renderAt('/rooms/r-deniz');
  const info = await screen.findByRole('complementary', { name: 'Room info' });

  expect(within(info).queryByRole('button', { name: 'Report room' })).not.toBeInTheDocument();
  await user.click(await within(info).findByRole('button', { name: 'Report @deniz' }));
  await user.click(screen.getByRole('radio', { name: 'Spam' }));
  await user.click(screen.getByTestId('W-SAFETY-03.send'));

  await screen.findByRole('dialog', { name: 'Thanks for reporting' });
  expect(api.bodyOf(REPORT)).toEqual({
    target: { kind: 'user', id: deniz.id },
    reason: 'spam',
    comment: null,
  });
});

test('blocking the other user closes the conversation', async () => {
  conversation({ [`PUT /api/users/me/blocks/${deniz.id}`]: noContent() });
  const user = userEvent.setup();
  const router = renderAt('/rooms/r-deniz');
  const info = await screen.findByRole('complementary', { name: 'Room info' });

  await user.click(await within(info).findByRole('button', { name: 'Block @deniz' }));
  await user.click(screen.getByTestId('W-SAFETY-02.block'));

  expect(await screen.findByTestId('W-CHAT-07.toast')).toHaveTextContent('@deniz is blocked.');
  expect(router.state.location.pathname).toBe('/rooms');
});
