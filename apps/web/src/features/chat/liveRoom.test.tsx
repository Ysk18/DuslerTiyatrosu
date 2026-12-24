import type { Schemas } from '@solaris/api-types';
import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, type Handler, json } from '../../test/api.ts';
import { fakeSockets } from '../../test/fakeSocket.ts';
import { renderApp } from '../../test/render.tsx';
import {
  ada,
  chatApi,
  club,
  deniz,
  details,
  me,
  members,
  selin,
  text,
  withDeniz,
} from './testing.ts';

/** What an open room shows when something changed that no frame tells, or that a block hides. */

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const CLUB = '/api/rooms/r-club';
const DM = '/api/rooms/r-deniz';
const ticket = { 'POST /api/auth/ws-ticket': json({ ticket: 't' }) };

const secret = text('m-1', selin, 'The ending is a dream', 1);
const reply = text('m-2', deniz, 'I did not know that', 2, {
  reply_to: { id: 'm-1', state: 'text', author: selin, preview: 'The ending is a dream' },
});

/** Answers from `now.value`, so a test can change what the server says. */
const from =
  <T,>(now: { value: T }): Handler =>
  () =>
    Response.json(now.value);
const comeBack = () => act(() => void window.dispatchEvent(new Event('focus')));

async function openRoom(path = '/rooms/r-club', width = 1600) {
  const sockets = fakeSockets();
  renderApp(path, { as: me, width });
  await screen.findByTestId('W-CHAT-07.composer');
  await waitFor(() => expect(sockets.all().length).toBe(1));
  return (frame: unknown) => act(() => sockets.last().receive(frame));
}

describe('a message that is quoted', () => {
  test('deleted by somebody else: its words are nowhere (WSO-001)', async () => {
    chatApi({ messages: [secret, reply], extra: ticket });
    const receive = await openRoom();
    await screen.findByTestId('W-CHAT-07.message-m-2.quote');

    receive({ type: 'chat.message_deleted', data: { room: 'r-club', id: 'm-1' } });
    expect(screen.getByTestId('W-CHAT-07.message-m-2.quote')).toHaveTextContent('Message deleted');
    expect(screen.queryByText('The ending is a dream')).not.toBeInTheDocument();
  });

  test('marked as a spoiler: the quote says Spoiler (WSO-002)', async () => {
    chatApi({ messages: [secret, reply], extra: ticket });
    const receive = await openRoom();
    await screen.findByTestId('W-CHAT-07.message-m-2.quote');

    receive({ type: 'chat.spoiler_mark', data: { room: 'r-club', id: 'm-1', marked: true } });
    expect(screen.getByTestId('W-CHAT-07.message-m-2.quote')).toHaveTextContent('Spoiler');
    expect(screen.queryByText('The ending is a dream')).not.toBeInTheDocument();
  });

  test('deleted while I answer it: its words leave the composer too', async () => {
    chatApi({ messages: [secret], extra: ticket });
    const receive = await openRoom();
    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-1.more'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.menu.reply'));
    expect(screen.getByTestId('W-CHAT-07.reply')).toHaveTextContent('The ending is a dream');

    receive({ type: 'chat.message_deleted', data: { room: 'r-club', id: 'm-1' } });
    expect(screen.getByTestId('W-CHAT-07.reply')).toHaveTextContent('Message deleted');
  });
});

describe('a block', () => {
  const block = { 'PUT /api/users/me/blocks/u-selin': empty(204) };
  async function blockSelin() {
    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-1.more'));
    const entry = await screen.findByTestId('W-CHAT-07.menu.block');
    expect(entry).toHaveTextContent('Block @selin');
    await userEvent.click(entry);
    await userEvent.click(await screen.findByTestId('W-SAFETY-02.block'));
    expect(await screen.findByText('@selin is blocked.')).toBeInTheDocument();
  }

  test('a member’s own open room loses their messages at once (WSO-044)', async () => {
    const room = { ...club, role: 'member' as const };
    // The server is slow to answer again: the words must not wait for it.
    const page = json([reply, secret]);
    chatApi({
      room,
      rooms: [room],
      extra: {
        ...ticket,
        ...block,
        [`GET ${CLUB}/messages`]: [page, () => new Promise<Response>(() => {})],
      },
    });
    await openRoom();
    await blockSelin();

    expect(screen.queryByTestId('W-CHAT-07.message-m-1')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.message-m-2.quote')).toHaveTextContent(
      'This message is unavailable',
    );
    expect(screen.queryByText('The ending is a dream')).not.toBeInTheDocument();
  });

  test('who runs the room gets them collapsed (SR-16)', async () => {
    const collapsed = { ...secret, from_blocked: true };
    chatApi({
      extra: {
        ...ticket,
        ...block,
        [`GET ${CLUB}/messages`]: [json([secret]), json([collapsed])],
      },
    });
    await openRoom();
    await blockSelin();

    expect(await screen.findByTestId('W-CHAT-07.message-m-1.blocked')).toBeInTheDocument();
  });

  test('the blocked side loses them when they come back to the page (WID-033)', async () => {
    const page = { value: [reply, secret] };
    chatApi({ extra: { ...ticket, [`GET ${CLUB}/messages`]: from(page) } });
    await openRoom();
    await screen.findByTestId('W-CHAT-07.message-m-1');

    page.value = [{ ...reply, reply_to: { id: 'm-1', state: 'unavailable' } }];
    comeBack();
    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-07.message-m-1')).not.toBeInTheDocument(),
    );
    expect(screen.queryByText('The ending is a dream')).not.toBeInTheDocument();
  });

  test('the blocked side loses them as soon as the room changes (SEC-CHAT-16)', async () => {
    const page = { value: [reply, secret] };
    chatApi({ extra: { ...ticket, [`GET ${CLUB}/messages`]: from(page) } });
    const receive = await openRoom();
    await screen.findByTestId('W-CHAT-07.message-m-1');

    // The server sends the frame of a join or a rename; it does not say why.
    page.value = [{ ...reply, reply_to: { id: 'm-1', state: 'unavailable' } }];
    receive({ type: 'chat.room_changed', data: { room: 'r-club' } });
    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-07.message-m-1')).not.toBeInTheDocument(),
    );
    expect(screen.queryByText('The ending is a dream')).not.toBeInTheDocument();
  });

  test('coming back reads every loaded page, and keeps a message that arrives meanwhile', async () => {
    const newer = Array.from({ length: 50 }, (_, i) => text(`m-n${i}`, deniz, `new ${i}`, 10 + i));
    const page = [...newer].reverse();
    const older = { value: [reply, secret] };
    let hold: Promise<void> | null = null;
    chatApi({
      extra: {
        ...ticket,
        [`GET ${CLUB}/messages`]: async () => {
          await hold;
          return Response.json(page);
        },
        [`GET ${CLUB}/messages?before=m-n0`]: from(older),
      },
    });
    const receive = await openRoom();
    const list = await screen.findByTestId('W-CHAT-07.messages');
    fireEvent.scroll(list.closest('.overflow-y-auto')!);
    await screen.findByTestId('W-CHAT-07.message-m-1');

    older.value = [reply];
    let answer = () => {};
    hold = new Promise((done) => (answer = done));
    comeBack();
    await act(() => new Promise((done) => setTimeout(done, 80)));
    receive({ type: 'chat.message', data: text('m-live', deniz, 'just now', 90) });
    act(() => answer());
    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-07.message-m-1')).not.toBeInTheDocument(),
    );
    expect(screen.getByTestId('W-CHAT-07.message-m-n0')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.message-m-live')).toBeInTheDocument();
  });

  describe('in a private conversation (WID-009)', () => {
    const hello = text('m-d', deniz, 'Hello there', 1, { room: 'r-deniz' });
    const conversation = (extra: Record<string, Handler | Handler[]>) =>
      chatApi({
        room: withDeniz,
        messages: [hello],
        roomMembers: [
          { user: ada, role: 'member', joined_at: '2026-09-01T10:00:00Z' },
          { user: deniz, role: 'member', joined_at: '2026-09-01T10:00:00Z' },
        ],
        extra: { ...ticket, ...extra },
      });

    test('takes the blocker back to Rooms', async () => {
      conversation({ 'PUT /api/users/me/blocks/u-deniz': empty(204) });
      const router = await (async () => {
        fakeSockets();
        return renderApp('/rooms/r-deniz', { as: me, width: 1600 });
      })();
      await userEvent.click(await screen.findByRole('button', { name: 'Block @deniz' }));
      await userEvent.click(await screen.findByTestId('W-SAFETY-02.block'));

      expect(await screen.findByText('@deniz is blocked.')).toBeInTheDocument();
      expect(router.state.location.pathname).toBe('/rooms');
      expect(screen.queryByText('Hello there')).not.toBeInTheDocument();
      expect(screen.queryByText(/no longer a member/)).not.toBeInTheDocument();
    });

    test('hides the conversation before it says so', async () => {
      conversation({ 'PUT /api/users/me/blocks/u-deniz': empty(204) });
      await openRoom('/rooms/r-deniz');
      await screen.findByText('Hello there');
      const together: boolean[] = [];
      const watch = new MutationObserver(() => {
        if (screen.queryByText('@deniz is blocked.'))
          together.push(screen.queryByText('Hello there') !== null);
      });
      watch.observe(document.body, { childList: true, subtree: true });

      await userEvent.click(await screen.findByRole('button', { name: 'Block @deniz' }));
      await userEvent.click(await screen.findByTestId('W-SAFETY-02.block'));
      await screen.findByText('@deniz is blocked.');
      await waitFor(() => expect(together.length).toBeGreaterThan(0));
      watch.disconnect();

      expect(together).not.toContain(true);
    });

    test('is Not found for the other side when they write, never why', async () => {
      conversation({ [`POST ${DM}/messages`]: failure(404, 'not_found') });
      await openRoom('/rooms/r-deniz');
      await userEvent.type(screen.getByTestId('W-CHAT-07.composer'), 'Are you there?{Enter}');

      expect(await screen.findByTestId('W-SYSTEM-01')).toHaveTextContent('Nothing here');
      expect(screen.queryByText('Hello there')).not.toBeInTheDocument();
      expect(document.body).not.toHaveTextContent(/removed from this room|block/i);
    });

    test('is Not found for them when they come back to the page', async () => {
      const gone = { now: false };
      const answer =
        (body: unknown): Handler =>
        () =>
          gone.now
            ? Response.json({ error: { code: 'not_found', message: '' } }, { status: 404 })
            : Response.json(body);
      conversation({
        [`GET ${DM}`]: answer(details(withDeniz)),
        [`GET ${DM}/messages`]: answer([hello]),
      });
      await openRoom('/rooms/r-deniz');
      await screen.findByText('Hello there');

      gone.now = true;
      comeBack();
      expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
      expect(screen.queryByText('Hello there')).not.toBeInTheDocument();
    });
  });
});

describe('a room that changed', () => {
  function changing() {
    const room = { value: details(club) };
    const people = { value: members };
    const rooms = { value: [club] };
    chatApi({
      extra: {
        ...ticket,
        'GET /api/rooms/mine': from(rooms),
        [`GET ${CLUB}`]: from(room),
        [`GET ${CLUB}/members`]: from(people),
      },
    });
    return { room, people, rooms };
  }
  const newcomer: Schemas['ChatUser'] = { id: 'u-new', username: 'newcomer', verified: false };

  test('the newcomer’s first message brings the right member count (WSO-004)', async () => {
    const { room, people } = changing();
    const receive = await openRoom();
    expect(screen.getByTestId('W-CHAT-07.room-meta')).toHaveTextContent('3 / 100');

    room.value = details(club, { members: 4 });
    people.value = [
      ...members,
      { user: newcomer, role: 'member', joined_at: '2026-11-14T10:00:00Z' },
    ];
    receive({ type: 'chat.message', data: text('m-new', newcomer, 'Hi all', 50) });
    await waitFor(() =>
      expect(screen.getByTestId('W-CHAT-07.room-meta')).toHaveTextContent('4 / 100'),
    );
  });

  test('somebody who leaves is counted by the server, not from the old number (WSO-004)', async () => {
    const { room } = changing();
    const receive = await openRoom();

    // One joined unseen, another one left: still three.
    receive({ type: 'chat.member_left', data: { room: 'r-club', user: selin.id } });
    room.value = details(club, { members: 3 });
    await act(() => new Promise((done) => setTimeout(done, 200)));
    expect(screen.getByTestId('W-CHAT-07.room-meta')).toHaveTextContent('3 / 100');
  });

  test('opening Members reads the count with the list (WSO-004)', async () => {
    const { room, people } = changing();
    await openRoom();
    room.value = details(club, { members: 4 });
    people.value = [
      ...members,
      { user: newcomer, role: 'member', joined_at: '2026-11-14T10:00:00Z' },
    ];
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.info-members'));

    expect(await screen.findByTestId('W-CHAT-05.member-u-new')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-05')).toHaveTextContent('4 / 100');
  });

  test('a new role and a new name show after coming back (WSO-005, WSO-006)', async () => {
    const { room } = changing();
    room.value = details(club, { role: 'member' });
    await openRoom();
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    expect(screen.queryByTestId('W-CHAT-07.info-invites')).not.toBeInTheDocument();

    room.value = details(club, { role: 'moderator', name: 'Slower Cinema Club' });
    comeBack();
    expect(await screen.findByTestId('W-CHAT-07.info-invites')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slower Cinema Club');
  });

  test('the list hears of a new name with the next message, and the room follows (WSO-006)', async () => {
    const { room, rooms } = changing();
    const receive = await openRoom();
    room.value = details(club, { name: 'Slower Cinema Club' });
    rooms.value = [{ ...club, name: 'Slower Cinema Club' }];
    receive({ type: 'chat.message', data: text('m-9', selin, 'New name!', 50) });

    await waitFor(() =>
      expect(screen.getByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slower Cinema Club'),
    );
  });

  test('a room I was removed from stays in the list while it is open (WSO-007)', async () => {
    const { rooms } = changing();
    const sockets = fakeSockets();
    const router = renderApp('/rooms/r-club', { as: me, width: 1600 });
    await screen.findByTestId('W-CHAT-07.composer');
    await waitFor(() => expect(sockets.all().length).toBe(1));
    rooms.value = [];
    act(() =>
      sockets.last().receive({ type: 'chat.member_left', data: { room: 'r-club', user: me.id } }),
    );
    await screen.findByText(/You were removed from this room/);
    await act(() => new Promise((done) => setTimeout(done, 500)));

    expect(screen.getByTestId('W-CHAT-07.room-r-club')).toBeInTheDocument();
    await act(() => router.navigate('/rooms'));
    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-07.room-r-club')).not.toBeInTheDocument(),
    );
  });

  // #466: the server tells the open room with `chat.room_changed`, which carries only the room.
  const changed = (room = 'r-club') => ({ type: 'chat.room_changed', data: { room } });

  test('somebody who joins is counted when the room tells it changed (WSO-004)', async () => {
    const { room, people } = changing();
    const receive = await openRoom();
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.info-members'));
    expect(await screen.findByTestId('W-CHAT-05')).toHaveTextContent('3 / 100');

    room.value = details(club, { members: 4 });
    people.value = [
      ...members,
      { user: newcomer, role: 'member', joined_at: '2026-11-14T10:00:00Z' },
    ];
    receive(changed());
    expect(await screen.findByTestId('W-CHAT-05.member-u-new')).toBeInTheDocument();
    await waitFor(() => expect(screen.getByTestId('W-CHAT-05')).toHaveTextContent('4 / 100'));
  });

  test('a new role and a new name show when the room tells it changed (WSO-005, WSO-006)', async () => {
    const { room, rooms } = changing();
    room.value = details(club, { role: 'member' });
    const receive = await openRoom();
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    expect(screen.queryByTestId('W-CHAT-07.info-invites')).not.toBeInTheDocument();

    room.value = details(club, { role: 'moderator', name: 'Slower Cinema Club' });
    rooms.value = [{ ...club, name: 'Slower Cinema Club' }];
    receive(changed());
    expect(await screen.findByTestId('W-CHAT-07.info-invites')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slower Cinema Club');
    await waitFor(() =>
      expect(screen.getByTestId('W-CHAT-07.room-r-club')).toHaveTextContent('Slower Cinema Club'),
    );
  });

  test('another room that changed leaves this one as it is', async () => {
    const { room } = changing();
    const receive = await openRoom();
    room.value = details(club, { name: 'Slower Cinema Club' });
    receive(changed('r-other'));
    await act(() => new Promise((done) => setTimeout(done, 200)));
    expect(screen.getByTestId('W-CHAT-07.room-name')).not.toHaveTextContent('Slower Cinema Club');
  });
});

describe('back after the connection was lost', () => {
  const missed = text('m-9', deniz, 'missed one', 9);
  const READ = `POST ${CLUB}/read`;

  async function openLive() {
    // The shortest wait before a reconnect: 1 s.
    vi.spyOn(Math, 'random').mockReturnValue(0);
    const page = { value: [secret], hold: null as Promise<void> | null };
    const api = chatApi({
      extra: {
        ...ticket,
        [`GET ${CLUB}/messages`]: async () => {
          await page.hold;
          return Response.json(page.value);
        },
      },
    });
    const sockets = fakeSockets();
    renderApp('/rooms/r-club', { as: me, width: 1600 });
    await screen.findByTestId('W-CHAT-07.message-m-1');
    await waitFor(() => expect(sockets.all().length).toBe(1));
    act(() => sockets.last().open());
    await waitFor(() => expect(api.count(`GET ${CLUB}/messages`)).toBe(2));
    await settle();
    return { api, page, sockets };
  }
  const settle = () => act(() => new Promise((done) => setTimeout(done, 80)));
  const shown = (state: DocumentVisibilityState) =>
    vi.spyOn(document, 'visibilityState', 'get').mockReturnValue(state);
  const reconnected = (sockets: ReturnType<typeof fakeSockets>) =>
    waitFor(() => expect(sockets.all().length).toBe(2), { timeout: 3000 });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  test('the banner counts what the return to the page already read', async () => {
    const { page, sockets } = await openLive();
    act(() => sockets.last().serverClose(1006));
    page.value = [missed, secret];
    comeBack();
    await screen.findByTestId('W-CHAT-07.message-m-9');
    expect(screen.queryByTestId('W-CHAT-07.back-online')).not.toBeInTheDocument();

    await reconnected(sockets);
    act(() => sockets.last().open());
    expect(await screen.findByTestId('W-CHAT-07.back-online')).toHaveTextContent(
      'Back online, 1 new message',
    );
  });

  test('the banner shows when the return to the page overtakes the read of the reconnect', async () => {
    const { api, page, sockets } = await openLive();
    act(() => sockets.last().serverClose(1006));
    page.value = [missed, secret];
    await reconnected(sockets);
    const before = api.count(`GET ${CLUB}/messages`);
    let answer = () => {};
    page.hold = new Promise((done) => (answer = done));
    act(() => sockets.last().open());
    // Another read starts before the first has answered.
    comeBack();
    await waitFor(() => expect(api.count(`GET ${CLUB}/messages`)).toBe(before + 2));
    act(() => answer());
    expect(await screen.findByTestId('W-CHAT-07.back-online')).toHaveTextContent(
      'Back online, 1 new message',
    );
  });

  test('without a lost connection there is no banner', async () => {
    const { page } = await openLive();
    page.value = [missed, secret];
    comeBack();
    await screen.findByTestId('W-CHAT-07.message-m-9');
    await settle();
    expect(screen.queryByTestId('W-CHAT-07.back-online')).not.toBeInTheDocument();
  });

  test('a message that came live while the tab was hidden is read on return', async () => {
    const { api, page, sockets } = await openLive();
    const before = api.count(READ);
    shown('hidden');
    page.value = [missed, secret];
    act(() => sockets.last().receive({ type: 'chat.message', data: missed }));
    await screen.findByTestId('W-CHAT-07.message-m-9');
    await settle();
    expect(api.count(READ)).toBe(before);

    shown('visible');
    comeBack();
    await waitFor(() => expect(api.count(READ)).toBe(before + 1));
    await settle();
    comeBack();
    await settle();
    expect(api.count(READ)).toBe(before + 1);
  });

  test('messages a hidden tab reads after a reconnect stay unread until the return', async () => {
    const { api, page, sockets } = await openLive();
    const before = api.count(READ);
    shown('hidden');
    act(() => sockets.last().serverClose(1006));
    page.value = [missed, secret];
    await reconnected(sockets);
    act(() => sockets.last().open());
    await screen.findByTestId('W-CHAT-07.message-m-9');
    await settle();
    expect(api.count(READ)).toBe(before);

    shown('visible');
    comeBack();
    await waitFor(() => expect(api.count(READ)).toBe(before + 1));
  });
});

describe('scrolled up', () => {
  async function scrolledUp(extra = {}) {
    chatApi({ messages: [secret], extra: { ...ticket, ...extra } });
    const receive = await openRoom();
    const list = await screen.findByTestId('W-CHAT-07.messages');
    const box = list.closest('.overflow-y-auto') as HTMLElement;
    Object.defineProperty(box, 'scrollHeight', { configurable: true, value: 5000 });
    Object.defineProperty(box, 'clientHeight', { configurable: true, value: 700 });
    box.scrollTop = 1000;
    fireEvent.scroll(box);
    return { receive, box };
  }

  test('sending goes to my new message (WSO-008)', async () => {
    const { box } = await scrolledUp({
      [`POST ${CLUB}/messages`]: () => new Promise<Response>(() => {}),
    });
    await userEvent.type(screen.getByTestId('W-CHAT-07.composer'), 'Me too{Enter}');

    expect(box.scrollTop).toBe(5000);
  });

  test('others’ new messages are counted on a button that goes there (WSO-009)', async () => {
    const { receive, box } = await scrolledUp();
    expect(screen.queryByTestId('W-CHAT-07.jump')).not.toBeInTheDocument();
    receive({ type: 'chat.message', data: text('m-8', deniz, 'one', 50) });
    receive({ type: 'chat.message', data: text('m-9', deniz, 'two', 51) });
    expect(box.scrollTop).toBe(1000);

    const jump = screen.getByTestId('W-CHAT-07.jump');
    expect(jump).toHaveTextContent('2 new');
    await userEvent.click(jump);
    expect(box.scrollTop).toBe(5000);
    expect(screen.queryByTestId('W-CHAT-07.jump')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.composer')).toHaveFocus();
  });
});

describe('dialogs over a room', () => {
  test.each([
    ['Create', 'W-CHAT-07.new-room', 'W-CHAT-01'],
    ['Join code', 'W-CHAT-07.join-code', 'W-CHAT-03'],
  ])('%s keeps the room and what I typed (WSO-017)', async (_, button, dialog) => {
    chatApi({ messages: [secret], extra: ticket });
    await openRoom();
    await userEvent.type(screen.getByTestId('W-CHAT-07.composer'), 'half a mess');
    await userEvent.click(screen.getByTestId(button));

    const box = await screen.findByTestId(dialog);
    expect(screen.getByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slow Cinema Club');
    await userEvent.click(within(box).getByRole('button', { name: 'Cancel' }));
    expect(screen.queryByTestId(dialog)).not.toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.composer')).toHaveValue('half a mess');
  });
});

describe('a refused description (WSO-003)', () => {
  const refuse = (message: string) => failure(422, 'validation', message);
  const word = 'This text contains a word that is not allowed.';

  async function create(message: string, name: string, description: string) {
    chatApi({ extra: { 'POST /api/rooms': refuse(message) } });
    renderApp('/rooms/new', { as: me });
    await userEvent.type(await screen.findByTestId('W-CHAT-01.name'), name);
    await userEvent.type(screen.getByTestId('W-CHAT-01.description'), description);
    await userEvent.click(screen.getByTestId('W-CHAT-01.create'));
  }

  test('a word: the name alone is not blamed', async () => {
    await create(word, 'Good name', 'some words');
    expect(await screen.findByTestId('W-CHAT-01.error')).toHaveTextContent(
      "This name or description can't be used: it contains a word that is not allowed.",
    );
    expect(screen.getByTestId('W-CHAT-01.name')).not.toHaveAttribute('aria-invalid', 'true');
  });

  test('a link in it: the description is wrong', async () => {
    await create('Links must use https.', 'Good name', 'see http://a.example');
    expect(await screen.findByText(/This description can't be used/)).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-01.description')).toHaveFocus();
  });

  test('Edit room says the same', async () => {
    chatApi({ extra: { ...ticket, [`PATCH ${CLUB}`]: refuse(word) } });
    await openRoom();
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    await userEvent.click(await screen.findByRole('button', { name: 'Edit room' }));
    await userEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('This name or description');
  });
});

describe('the keyboard focus (WSO-033)', () => {
  test('deleting a message moves it to the next one', async () => {
    chatApi({
      messages: [secret, reply],
      extra: { ...ticket, [`DELETE ${CLUB}/messages/m-1`]: empty(204) },
    });
    await openRoom();
    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-1.more'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.menu.delete'));
    await userEvent.click(await screen.findByRole('button', { name: 'Delete' }));

    const next = screen.getByTestId('W-CHAT-07.message-m-2');
    await waitFor(() => expect(next.querySelector('[tabindex="0"]')).toHaveFocus());
  });

  test('a revoked code moves to Earlier codes and the focus to Back; Back returns to the row (WSO-022)', async () => {
    const invite = { code: 'K7QM2X9P', expires_at: '2027-01-01T10:00:00Z', created_by: null };
    const ended = { code: 'K7QM2X9P', ended: 'revoked', ended_at: '2026-12-23T10:00:00Z' };
    chatApi({
      extra: {
        ...ticket,
        [`GET ${CLUB}/invites`]: json([invite]),
        [`GET ${CLUB}/earlier-invites`]: [json([]), json([ended])],
        [`DELETE ${CLUB}/invites/K7QM2X9P`]: empty(204),
      },
    });
    await openRoom();
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.info-invites'));
    await userEvent.click(await screen.findByRole('button', { name: 'Revoke' }));
    await userEvent.click(
      within(await screen.findByRole('dialog')).getByRole('button', { name: 'Revoke' }),
    );

    expect(await screen.findByTestId('W-CHAT-04.earlier-K7QM2X9P')).toHaveTextContent('Revoked');
    const back = screen.getByTestId('W-CHAT-07.pane-back');
    await waitFor(() => expect(back).toHaveFocus());
    await userEvent.click(back);
    await waitFor(() => expect(screen.getByTestId('W-CHAT-07.info-invites')).toHaveFocus());
  });
});

describe('around the room', () => {
  test('New says what each kind is and opens its form over the room (WSO-041)', async () => {
    chatApi({ extra: ticket });
    const router = renderApp('/rooms/r-club', { as: me });
    await userEvent.type(await screen.findByTestId('W-CHAT-07.composer'), 'half written');

    await userEvent.click(screen.getByTestId('W-CHAT-07.new'));
    const dialog = await screen.findByRole('dialog', { name: 'New' });
    expect(dialog).toHaveTextContent(
      'Movie Night: everyone watches online. Film Event: a real screening.',
    );
    await userEvent.click(within(dialog).getByTestId('W-CHAT-07.new-night'));
    expect(await screen.findByRole('dialog', { name: 'New Movie Night' })).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/rooms/r-club/movie-nights/new');
    await userEvent.click(screen.getByTestId('W-NIGHT-03.cancel'));
    expect(screen.getByTestId('W-CHAT-07.composer')).toHaveValue('half written');
  });

  test('a private conversation offers only a Movie Night', async () => {
    chatApi({ room: withDeniz, extra: ticket });
    renderApp('/rooms/r-deniz', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.new'));
    const dialog = await screen.findByRole('dialog', { name: 'New' });
    expect(within(dialog).getByTestId('W-CHAT-07.new-night')).toBeInTheDocument();
    expect(within(dialog).queryByTestId('W-CHAT-07.new-event')).toBeNull();
  });

  test('the Messages tab without conversations does not speak of rooms (WSO-024)', async () => {
    chatApi({ rooms: [club], extra: ticket });
    renderApp('/rooms', { as: me });

    expect(await screen.findByText('Pick a room')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-CHAT-07.tab-messages'));
    expect(screen.getByText('Conversations with your matches show up here.')).toBeInTheDocument();
    expect(screen.queryByText('Pick a room')).toBeNull();
  });

  test('the phone list has one bar, with the bell (WSO-028)', async () => {
    chatApi({ extra: ticket });
    renderApp('/rooms', { as: me, width: 360 });

    expect(await screen.findByRole('heading', { name: 'Rooms' })).toBeInTheDocument();
    expect(screen.getAllByTestId('W-NOTIF-01.bell')).toHaveLength(1);
    expect(screen.queryByText('Solaris')).toBeNull();
  });

  test('Mute counters is a row that says OFF or ON (WSO-026)', async () => {
    chatApi({ extra: { ...ticket, [`PUT ${CLUB}/mute`]: empty(204) } });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.info'));
    const mute = await screen.findByRole('switch', { name: 'Mute counters' });
    expect(mute).toHaveTextContent('Off');
    await userEvent.click(mute);
    await waitFor(() => expect(mute).toHaveTextContent('On'));
  });
});
