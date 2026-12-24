import type { Schemas } from '@solaris/api-types';
import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json } from '../../test/api.ts';
import { fakeSockets } from '../../test/fakeSocket.ts';
import { photo, photoIn, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';
import { event as screeningEvent, night as screeningNight } from '../screenings/testing.ts';
import {
  ada,
  chatApi,
  club,
  deniz,
  details,
  kadikoy,
  me,
  selin,
  text,
  withDeniz,
} from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

const CLUB = '/api/rooms/r-club';

describe('W-CHAT-07 rooms list', () => {
  test('Rooms lists the rooms with their unread counters; Messages the conversations', async () => {
    chatApi();
    renderApp('/rooms', { as: me });

    const row = await screen.findByTestId('W-CHAT-07.room-r-club');
    expect(row).toHaveAttribute('href', '/rooms/r-club');
    expect(row).toHaveTextContent('Slow Cinema Club');
    expect(screen.getByTestId('W-CHAT-07.room-r-club.unread')).toHaveTextContent('2');
    expect(screen.getByTestId('W-CHAT-07.room-r-kadikoy')).toBeInTheDocument();
    expect(screen.queryByTestId('W-CHAT-07.room-r-deniz')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.tab-messages')).toHaveTextContent('1');
    expect(screen.getByText('Pick a room')).toBeInTheDocument();

    await userEvent.click(screen.getByTestId('W-CHAT-07.tab-messages'));
    const conversation = await screen.findByTestId('W-CHAT-07.room-r-deniz');
    expect(conversation).toHaveTextContent('deniz');
    expect(conversation).toHaveAttribute('href', '/rooms/r-deniz');
  });

  test('Create, Join code and Discover open their pages', async () => {
    chatApi();
    renderApp('/rooms', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.new-room')).toHaveAttribute('href', '/rooms/new');
    expect(screen.getByTestId('W-CHAT-07.join-code')).toHaveAttribute('href', '/rooms/join');
    expect(screen.getByTestId('W-CHAT-07.discover')).toHaveAttribute('href', '/rooms/discover');
  });

  // RR-057: at 820 px the list is the frame's 320 px and its three buttons fit their labels.
  test('at 820 px the list is 320 px wide and its buttons are compact', async () => {
    chatApi();
    renderApp('/rooms', { as: me, width: 820, touch: true });

    const create = await screen.findByTestId('W-CHAT-07.new-room');
    expect(create.closest('nav, section, aside, div[class*="w-80"]')).toHaveClass('w-80');
    for (const id of ['W-CHAT-07.new-room', 'W-CHAT-07.join-code', 'W-CHAT-07.discover']) {
      expect(screen.getByTestId(id)).toHaveClass('gap-1!', 'px-1!', 'type-label-m');
    }
  });

  // RR-059: on the rooms page the toasts sit above the composer.
  test('the rooms page lifts toasts above the composer', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me, width: 1280 });

    await screen.findByTestId('W-CHAT-07.room-name');
    expect(document.documentElement.style.getPropertyValue('--toast-lift')).not.toBe('');
  });

  test('searching my rooms filters the list by name', async () => {
    chatApi();
    renderApp('/rooms', { as: me });

    await userEvent.type(await screen.findByLabelText('Search your rooms'), 'kadı');
    expect(screen.getByTestId('W-CHAT-07.room-r-kadikoy')).toBeInTheDocument();
    expect(screen.queryByTestId('W-CHAT-07.room-r-club')).not.toBeInTheDocument();
  });

  test('no rooms yet: the empty state offers Discover rooms', async () => {
    chatApi({ rooms: [] });
    renderApp('/rooms', { as: me });

    expect(await screen.findByText('No rooms yet')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Discover rooms' })).toHaveAttribute(
      'href',
      '/rooms/discover',
    );
  });

  test('only conversations: Messages opens first, and its empty Rooms tab says so (UI-148)', async () => {
    chatApi({ rooms: [withDeniz] });
    renderApp('/rooms', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.room-r-deniz')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.tab-messages')).toHaveAttribute('aria-selected', 'true');
  });

  test('no conversations: Find film twins', async () => {
    chatApi({ rooms: [club] });
    renderApp('/rooms', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.tab-messages'));
    expect(screen.getByText('No conversations yet')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Find film twins' })).toHaveAttribute('href', '/twins');
  });

  test('a list that fails to load offers Try again', async () => {
    chatApi({ extra: { 'GET /api/rooms/mine': [failure(500, 'internal'), json([club])] } });
    renderApp('/rooms', { as: me });

    await userEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-CHAT-07.room-r-club')).toBeInTheDocument();
  });

  test('a guest is sent to Log in and back', async () => {
    chatApi();
    const router = renderApp('/rooms/discover');

    expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
    expect(new URLSearchParams(router.state.location.search).get('next')).toBe('/rooms/discover');
  });

  test('a 40-character room name without spaces is cut with an ellipsis, not overflowing', async () => {
    const long = { ...club, name: 'Averyveryverylongroomnamewithoutanyspaces' };
    chatApi({ rooms: [long], room: long });
    renderApp('/rooms/r-club', { as: me });

    const name = await screen.findByTestId('W-CHAT-07.room-name');
    expect(name).toHaveTextContent(long.name);
    expect(name.className).toContain('truncate');
    const row = screen.getByTestId('W-CHAT-07.room-r-club');
    expect(within(row).getByText(long.name).className).toContain('truncate');
  });
});

describe('W-CHAT-07 room', () => {
  const hello = text('m-1', selin, 'Who else watched Perfect Days this week?', 2);
  const link = text(
    'm-2',
    deniz,
    'Trailer: https://www.perfectdays-movie.jp and javascript:alert(1)',
    5,
  );

  test('shows the room, its messages with names, 24-hour times and a day separator; marks it read', async () => {
    const api = chatApi({ messages: [hello, link] });
    renderApp('/rooms/r-club', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slow Cinema Club');
    expect(screen.getByTestId('W-CHAT-07.room-meta')).toHaveTextContent(/Private · 3 \/ 100$/);
    const first = await screen.findByTestId('W-CHAT-07.message-m-1');
    expect(first).toHaveTextContent('Who else watched Perfect Days this week?');
    expect(first).toHaveTextContent('22:02');
    expect(within(first).getByRole('link', { name: 'selin' })).toHaveAttribute('href', '/u/selin');
    expect(screen.getByTestId('W-CHAT-07.messages')).toHaveTextContent(/Sat 14 Nov/i);
    expect(screen.getByTestId('W-CHAT-07.message-m-2')).toHaveTextContent('Room mod');
    await waitFor(() => expect(api.count(`POST ${CLUB}/read`)).toBe(1));
  });

  // RR-012: the sidebar's Rooms badge is read again once the room is marked read.
  test('reading a room clears its share of the Rooms badge', async () => {
    let read = false;
    chatApi({
      rooms: [club],
      messages: [hello],
      extra: {
        'GET /api/rooms/mine': () => Response.json([{ ...club, unread: read ? 0 : 2 }]),
        [`POST ${CLUB}/read`]: async () => {
          await new Promise((done) => setTimeout(done, 50));
          read = true;
          return new Response(null, { status: 204 });
        },
      },
    });
    renderApp('/rooms/r-club', { as: me });

    const nav = await screen.findByRole('navigation', { name: 'Main' });
    await waitFor(() => expect(read).toBe(true));
    await waitFor(() =>
      expect(within(nav).getByRole('link', { name: /^Rooms/ })).toHaveAccessibleName('Rooms'),
    );
  });

  // RR-014: plan cards load after the room opens and grow; the timeline stays at the newest.
  test('the timeline stays at the bottom while its content grows', async () => {
    const observers: ResizeObserverCallback[] = [];
    vi.stubGlobal(
      'ResizeObserver',
      class {
        constructor(callback: ResizeObserverCallback) {
          observers.push(callback);
        }
        observe() {}
        unobserve() {}
        disconnect() {}
      },
    );
    chatApi({ messages: [hello] });
    renderApp('/rooms/r-club', { as: me });

    const list = await screen.findByTestId('W-CHAT-07.messages');
    const scroller = list.closest('.overflow-y-auto') as HTMLElement;
    Object.defineProperty(scroller, 'scrollHeight', { configurable: true, value: 2200 });
    Object.defineProperty(scroller, 'clientHeight', { configurable: true, value: 700 });
    act(() => observers.forEach((callback) => callback([], {} as ResizeObserver)));
    expect(scroller.scrollTop).toBe(2200);
  });

  // RR-013 / RR-057: the page fills the space the shell leaves (under an offline banner too),
  // instead of a full window height of its own.
  test('the rooms page fills the shell instead of the whole window', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me });
    const page = await screen.findByTestId('W-CHAT-07');
    expect(page).toHaveClass('flex-1');
    expect(page.className).not.toMatch(/h-dvh|100dvh/);
    expect(screen.getByTestId('W-SYSTEM-05.content')).toHaveClass('min-h-0');
  });

  test('an https link opens in a new tab; anything else stays text (UI-096)', async () => {
    chatApi({ messages: [link] });
    renderApp('/rooms/r-club', { as: me });

    const message = await screen.findByTestId('W-CHAT-07.message-m-2');
    const anchor = within(message).getByRole('link', { name: /perfectdays-movie/ });
    expect(anchor).toHaveAttribute('href', 'https://www.perfectdays-movie.jp');
    expect(anchor).toHaveAttribute('target', '_blank');
    expect(anchor).toHaveAttribute('rel', 'noopener noreferrer');
    expect(within(message).queryByRole('link', { name: /javascript/ })).not.toBeInTheDocument();
  });

  test('the unread messages start under a New messages rule', async () => {
    chatApi({ messages: [hello, link, text('m-3', selin, 'Anyone?', 9)] });
    renderApp('/rooms/r-club', { as: me });

    const rule = await screen.findByTestId('W-CHAT-07.new-messages');
    expect(rule).toHaveTextContent(/New messages/i);
    // The rule sits at the top of the first unread message's item: the list holds messages only.
    expect(screen.getByTestId('W-CHAT-07.message-m-2')).toContainElement(rule);
    expect(screen.getByTestId('W-CHAT-07.message-m-1')).not.toContainElement(rule);
  });

  test('a spoiler stays veiled until this reader shows it, and names its film as a link', async () => {
    const spoiler = text('m-s', selin, 'The last shot is his face.', 3, {
      spoiler: { film: 27205 },
    });
    chatApi({
      messages: [spoiler],
      extra: { 'GET /api/films/27205': json({ film: { id: 27205, title: 'Perfect Days' } }) },
    });
    renderApp('/rooms/r-club', { as: me });

    const veil = await screen.findByTestId('W-CHAT-07.message-m-s.show-spoiler');
    expect(screen.queryByText('The last shot is his face.')).not.toBeInTheDocument();
    await waitFor(() => expect(veil).toHaveTextContent('Spoiler: Perfect Days'));
    await userEvent.click(veil);
    expect(screen.getByTestId('W-CHAT-07.message-m-s.text')).toHaveTextContent(
      'The last shot is his face.',
    );
    expect(screen.getByRole('link', { name: 'Perfect Days' })).toHaveAttribute(
      'href',
      '/film/27205',
    );
  });

  test('sending posts the text and shows the message; the composer empties', async () => {
    const sent = text('m-new', ada, 'Same. That ending.', 30);
    const api = chatApi({
      messages: [hello],
      extra: { [`POST ${CLUB}/messages`]: json(sent, 201) },
    });
    renderApp('/rooms/r-club', { as: me });

    const composer = await screen.findByTestId('W-CHAT-07.composer');
    expect(composer).toHaveAttribute('placeholder', 'Message Slow Cinema Club');
    await userEvent.type(composer, 'Same. That ending.');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));

    expect(await screen.findByTestId('W-CHAT-07.message-m-new')).toHaveTextContent(
      'Same. That ending.',
    );
    expect(api.bodies(`POST ${CLUB}/messages`)).toEqual([
      { text: 'Same. That ending.', spoiler: null },
    ]);
    expect(composer).toHaveValue('');
  });

  test('a refused message keeps the text and says why in copy.md words', async () => {
    chatApi({
      extra: { [`POST ${CLUB}/messages`]: failure(422, 'validation', 'Links must use https.') },
    });
    renderApp('/rooms/r-club', { as: me });

    const composer = await screen.findByTestId('W-CHAT-07.composer');
    await userEvent.type(composer, 'Full film: http://watchfree.example');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));

    expect(await screen.findByRole('alert')).toHaveTextContent(
      "This message can't be sent: use a secure https:// link. Your text is still here.",
    );
    expect(composer).toHaveValue('Full film: http://watchfree.example');
  });

  test('too many messages: Send counts down and the text stays', async () => {
    chatApi({
      extra: {
        [`POST ${CLUB}/messages`]: failure(429, 'rate_limited', 'slow down', {
          'Retry-After': '42',
        }),
      },
    });
    renderApp('/rooms/r-club', { as: me });

    const composer = await screen.findByTestId('W-CHAT-07.composer');
    await userEvent.type(composer, 'hi');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));

    expect(await screen.findByText(/Try again in 0:4\d/)).toBeInTheDocument();
    expect(composer).toHaveValue('hi');
  });

  test('a message that cannot reach the server says Not sent and Retry sends it again', async () => {
    const sent = text('m-retry', ada, 'Popcorn is on me', 40);
    const api = chatApi({
      extra: {
        [`POST ${CLUB}/messages`]: [
          () => Promise.reject(new TypeError('offline')),
          json(sent, 201),
        ],
      },
    });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.type(await screen.findByTestId('W-CHAT-07.composer'), 'Popcorn is on me');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));
    expect(await screen.findByText('Not sent')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Retry' }));

    expect(await screen.findByTestId('W-CHAT-07.message-m-retry')).toBeInTheDocument();
    expect(api.count(`POST ${CLUB}/messages`)).toBe(2);
    expect(screen.queryByText('Not sent')).not.toBeInTheDocument();
  });

  test('a spoiler tag picks the film and is sent with the message', async () => {
    const sent = text('m-sp', ada, 'He cries.', 31, { spoiler: { film: 27205 } });
    const api = chatApi({
      extra: {
        'GET /api/films?q=perfect': json({
          films: [{ id: 27205, title: 'Perfect Days', release_year: 2023 }],
        }),
        'GET /api/films/27205': json({ film: { id: 27205, title: 'Perfect Days' } }),
        [`POST ${CLUB}/messages`]: json(sent, 201),
      },
    });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.spoiler'));
    await userEvent.click(screen.getByTestId('W-CHAT-07.spoiler-film'));
    const picker = await screen.findByRole('dialog', { name: 'Spoiler about which film?' });
    await userEvent.type(within(picker).getByLabelText('Search films'), 'perfect');
    await userEvent.click(await within(picker).findByRole('radio', { name: /Perfect Days/ }));
    await userEvent.click(within(picker).getByRole('button', { name: 'Tag as spoiler' }));
    expect(screen.getByText('Spoiler · Perfect Days')).toBeInTheDocument();

    await userEvent.type(screen.getByTestId('W-CHAT-07.composer'), 'He cries.');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));
    await screen.findByTestId('W-CHAT-07.message-m-sp');
    expect(api.bodies(`POST ${CLUB}/messages`)).toEqual([
      { text: 'He cries.', spoiler: { film: 27205 } },
    ]);
  });

  test('the eye tags the next message at once, so typing and Send stay in reach', async () => {
    const sent = text('m-sp', ada, 'He cries.', 31, { spoiler: { film: null } });
    const api = chatApi({ extra: { [`POST ${CLUB}/messages`]: json(sent, 201) } });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.spoiler'));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(screen.getByText('Spoiler')).toBeInTheDocument();
    await userEvent.type(screen.getByTestId('W-CHAT-07.composer'), 'He cries.');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));
    await screen.findByTestId('W-CHAT-07.message-m-sp');
    expect(api.bodies(`POST ${CLUB}/messages`)).toEqual([
      { text: 'He cries.', spoiler: { film: null } },
    ]);
  });

  test('a room moderator marks someone else’s message as a spoiler', async () => {
    const api = chatApi({
      messages: [hello],
      extra: { [`PUT ${CLUB}/messages/m-1/spoiler-mark`]: empty(204) },
    });
    renderApp('/rooms/r-club', { as: me });

    const message = await screen.findByTestId('W-CHAT-07.message-m-1');
    fireEvent.focus(message);
    await userEvent.click(within(message).getByTestId('W-CHAT-07.mark-spoiler'));

    expect(await screen.findByTestId('W-CHAT-07.message-m-1.show-spoiler')).toHaveTextContent(
      'Marked as spoiler',
    );
    expect(api.count(`PUT ${CLUB}/messages/m-1/spoiler-mark`)).toBe(1);
  });

  test('without hover: the visible More button opens the same actions (FR-11.17)', async () => {
    const api = chatApi({
      messages: [hello],
      extra: { [`PUT ${CLUB}/messages/m-1/spoiler-mark`]: empty(204) },
    });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-1.more'));
    const menu = screen.getByRole('menu', { name: 'Message actions' });
    await userEvent.click(within(menu).getByTestId('W-CHAT-07.menu.mark-spoiler'));

    expect(await screen.findByTestId('W-CHAT-07.message-m-1.show-spoiler')).toHaveTextContent(
      'Marked as spoiler',
    );
    expect(api.count(`PUT ${CLUB}/messages/m-1/spoiler-mark`)).toBe(1);
  });

  test('the owner sees a blocked member’s message collapsed, with its actions (SR-16)', async () => {
    const api = chatApi({
      messages: [text('m-b', deniz, 'Buy followers here', 1, { from_blocked: true })],
      extra: { [`DELETE ${CLUB}/messages/m-b`]: empty(204) },
    });
    renderApp('/rooms/r-club', { as: me });

    const message = await screen.findByTestId('W-CHAT-07.message-m-b');
    expect(within(message).getByTestId('W-CHAT-07.message-m-b.blocked')).toHaveTextContent(
      'Message from a blocked user',
    );
    expect(message).not.toHaveTextContent('Buy followers here');

    await userEvent.click(within(message).getByRole('button', { name: 'Show' }));
    expect(message).toHaveTextContent('Buy followers here');

    await userEvent.click(within(message).getByTestId('W-CHAT-07.message-m-b.more'));
    const menu = screen.getByRole('menu', { name: 'Message actions' });
    expect(within(menu).getByTestId('W-CHAT-07.menu.delete')).toBeInTheDocument();
    expect(api.count(`DELETE ${CLUB}/messages/m-b`)).toBe(0);
  });

  test('a member sees no Mark as spoiler and no Delete on others’ messages', async () => {
    chatApi({ room: kadikoy, messages: [{ ...hello, room: 'r-kadikoy' }] });
    renderApp('/rooms/r-kadikoy', { as: me });

    const message = await screen.findByTestId('W-CHAT-07.message-m-1');
    expect(within(message).queryByTestId('W-CHAT-07.mark-spoiler')).not.toBeInTheDocument();
    expect(
      within(message).queryByRole('button', { name: 'Delete message' }),
    ).not.toBeInTheDocument();
    expect(within(message).getByRole('button', { name: 'Report message' })).toBeInTheDocument();
  });

  test('deleting my own message asks first, then shows Message deleted', async () => {
    const mine = text('m-mine', ada, 'Winter Sleep is 196 minutes of pure joy.', 20);
    const api = chatApi({
      messages: [mine],
      extra: { [`DELETE ${CLUB}/messages/m-mine`]: empty(204) },
    });
    renderApp('/rooms/r-club', { as: me });

    const message = await screen.findByTestId('W-CHAT-07.message-m-mine');
    await userEvent.click(within(message).getByRole('button', { name: 'Delete message' }));
    const dialog = await screen.findByRole('dialog', { name: 'Delete this message?' });
    expect(dialog).toHaveTextContent('Everyone in the room will see "Message deleted".');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));

    await waitFor(() => expect(message).toHaveTextContent('Message deleted'));
    expect(api.count(`DELETE ${CLUB}/messages/m-mine`)).toBe(1);
  });

  test('a room that is gone or hidden shows Nothing here inside the page, with Back to Rooms', async () => {
    chatApi({ extra: { [`GET ${CLUB}`]: failure(404, 'not_found') } });
    renderApp('/rooms/r-club', { as: me });

    expect(await screen.findByTestId('W-SYSTEM-01')).toHaveTextContent('Nothing here');
    expect(screen.getByRole('link', { name: 'Back to Rooms' })).toHaveAttribute('href', '/rooms');
    expect(screen.queryByTestId('W-CHAT-07.composer')).not.toBeInTheDocument();
  });

  test('a send answered 404 means I was removed: the composer is replaced (removed-while-inside)', async () => {
    chatApi({ extra: { [`POST ${CLUB}/messages`]: failure(404, 'not_found') } });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.type(await screen.findByTestId('W-CHAT-07.composer'), 'hello?');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));

    expect(
      await screen.findByText(
        'You were removed from this room. It will disappear from your list when you leave this page.',
      ),
    ).toBeInTheDocument();
    expect(screen.queryByTestId('W-CHAT-07.composer')).not.toBeInTheDocument();
  });

  test('no messages yet: Say hello, and the owner can invite people', async () => {
    chatApi({ messages: [] });
    renderApp('/rooms/r-club', { as: me });

    expect(await screen.findByText('Say hello')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Invite people' })).toBeInTheDocument();
  });

  test('a Movie Night card in the timeline is the night’s own card (W-NIGHT-01)', async () => {
    const card = text('m-card', deniz, '', 6, {
      kind: 'card',
      body: null,
      card: { type: 'movie_night', id: 'n-1' },
    });
    chatApi({
      messages: [card],
      extra: {
        'GET /api/movie-nights/n-1': json(
          screeningNight({ id: 'n-1', title: 'Sunday double feature?' }),
        ),
      },
    });
    renderApp('/rooms/r-club', { as: me });

    // A plain link first, the night's own card once it is read.
    await screen.findByText('Sunday double feature?');
    const shown = screen.getByTestId('W-NIGHT-01.card-n-1');
    expect(within(shown).getByText('Sunday double feature?')).toBeInTheDocument();
    expect(shown).toHaveTextContent('3 going');
    expect(screen.getByTestId('W-NIGHT-01.card-n-1.details')).toHaveAttribute(
      'href',
      '/movie-nights/n-1',
    );
  });

  test('a live night in its own room does not offer to open the room (RR-062)', async () => {
    const card = text('m-card', deniz, '', 6, {
      kind: 'card',
      body: null,
      card: { type: 'movie_night', id: 'n-1' },
    });
    chatApi({
      messages: [card],
      extra: {
        'GET /api/movie-nights/n-1': json(
          screeningNight({ id: 'n-1', title: 'Sunday double feature?', state: 'live' }),
        ),
      },
    });
    renderApp('/rooms/r-club', { as: me });

    await screen.findByTestId('W-NIGHT-01.card-n-1.details');
    expect(screen.queryByTestId('W-NIGHT-01.card-n-1.room')).toBeNull();
  });

  test('a Film Event card in the timeline is the event’s own card (W-EVENT-03)', async () => {
    const card = text('m-card', deniz, '', 6, {
      kind: 'card',
      body: null,
      card: { type: 'film_event', id: 'e-1' },
    });
    chatApi({
      messages: [card],
      extra: { 'GET /api/film-events/e-1': json(screeningEvent({ id: 'e-1' })) },
    });
    renderApp('/rooms/r-club', { as: me });

    await screen.findByText('Kairo');
    expect(
      within(screen.getByTestId('W-EVENT-03.card-e-1')).getByText('Kairo'),
    ).toBeInTheDocument();
  });

  test('a card whose night is gone still opens it', async () => {
    const card = text('m-card', deniz, '', 6, {
      kind: 'card',
      body: null,
      card: { type: 'movie_night', id: 'n-1' },
    });
    chatApi({
      messages: [card],
      extra: { 'GET /api/movie-nights/n-1': failure(404, 'not_found') },
    });
    renderApp('/rooms/r-club', { as: me });

    expect(await screen.findByTestId('W-NIGHT-01.card-n-1')).toHaveAttribute(
      'href',
      '/movie-nights/n-1',
    );
  });

  test('Nights and events opens the room’s plans', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.plans')).toHaveAttribute(
      'href',
      '/rooms/r-club/plans',
    );
  });
});

describe('W-CHAT-07 live', () => {
  test('a new message arrives live; a message I was shown is never doubled', async () => {
    const sockets = fakeSockets();
    chatApi({ extra: { 'POST /api/auth/ws-ticket': json({ ticket: 't' }) } });
    renderApp('/rooms/r-club', { as: me });
    await screen.findByTestId('W-CHAT-07.composer');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    const arrived = text('m-live', selin, 'Doors at 19:30', 50);
    act(() => {
      sockets.last().open();
      sockets.last().receive({ type: 'chat.message', data: arrived });
      sockets.last().receive({ type: 'chat.message', data: arrived });
    });
    expect(await screen.findAllByTestId('W-CHAT-07.message-m-live')).toHaveLength(1);
  });

  // #383: the room and its first page are still on their way when these frames come.
  describe('while the room loads', () => {
    /** Opens the room with its messages held; `answer(page)` lets them through (newest first). */
    async function opening(later: Schemas['MessageView'][] = [], room = [json(details(club))]) {
      const sockets = fakeSockets();
      let answer: (page: Schemas['MessageView'][]) => void = () => {};
      const held = new Promise<Response>((resolve) => {
        answer = (page) => resolve(Response.json(page));
      });
      const api = chatApi({
        extra: {
          'POST /api/auth/ws-ticket': json({ ticket: 't' }),
          [`GET ${CLUB}`]: room,
          [`GET ${CLUB}/messages`]: [() => held, json(later)],
        },
      });
      renderApp('/rooms/r-club', { as: me });
      await waitFor(() => expect(api.count(`GET ${CLUB}/messages`)).toBe(1));
      await waitFor(() => expect(sockets.all().length).toBe(1));
      return {
        api,
        socket: sockets.last(),
        answer: (page: typeof later) => act(() => answer(page)),
      };
    }

    const first = text('m-1', selin, 'first', 1);
    const arrived = text('m-live', selin, 'Doors at 19:30', 50);

    test('a message that arrives then is shown once the room has loaded', async () => {
      const { socket, answer } = await opening([first]);
      act(() => socket.receive({ type: 'chat.message', data: arrived }));
      answer([first]);

      expect(await screen.findByTestId('W-CHAT-07.message-m-live')).toHaveTextContent(
        'Doors at 19:30',
      );
      expect(screen.getByTestId('W-CHAT-07.message-m-1')).toBeInTheDocument();
    });

    test('a message the page already has keeps what the page says', async () => {
      const { socket, answer } = await opening();
      act(() => socket.receive({ type: 'chat.message', data: arrived }));
      answer([{ ...arrived, kind: 'deleted', body: null }, first]);

      await screen.findByTestId('W-CHAT-07.message-m-1');
      expect(screen.getAllByTestId('W-CHAT-07.message-m-live')).toHaveLength(1);
      expect(screen.queryByText('Doors at 19:30')).not.toBeInTheDocument();
    });

    test('a message deleted then does not come back with the page', async () => {
      const { socket, answer } = await opening();
      act(() =>
        socket.receive({ type: 'chat.message_deleted', data: { room: 'r-club', id: 'm-1' } }),
      );
      answer([first]);

      await screen.findByTestId('W-CHAT-07.message-m-1');
      expect(screen.queryByText('first')).not.toBeInTheDocument();
    });

    test('the connection opening then reads the messages again', async () => {
      const { socket, answer, api } = await opening([arrived, first]);
      act(() => socket.open());
      answer([first]);

      expect(await screen.findByTestId('W-CHAT-07.message-m-live')).toBeInTheDocument();
      expect(api.count(`GET ${CLUB}/messages`)).toBe(2);
      // Nobody was offline: this was the first connection.
      expect(screen.queryByTestId('W-CHAT-07.back-online')).not.toBeInTheDocument();
    });

    test('another member who leaves then is counted out once', async () => {
      const { socket, answer, api } = await opening(
        [first],
        [json(details(club)), json(details(club, { members: 2 }))],
      );
      act(() =>
        socket.receive({ type: 'chat.member_left', data: { room: 'r-club', user: selin.id } }),
      );
      answer([first]);

      await screen.findByTestId('W-CHAT-07.message-m-1');
      await waitFor(() => expect(api.count(`GET ${CLUB}`)).toBeGreaterThan(1));
      await waitFor(() =>
        expect(screen.getByTestId('W-CHAT-07.room-meta')).toHaveTextContent('2 / 100'),
      );
    });
  });

  test('removed while inside: the composer goes and the room says so', async () => {
    const sockets = fakeSockets();
    chatApi({ extra: { 'POST /api/auth/ws-ticket': json({ ticket: 't' }) } });
    renderApp('/rooms/r-club', { as: me });
    await screen.findByTestId('W-CHAT-07.composer');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    act(() => {
      sockets.last().open();
      sockets.last().receive({ type: 'chat.member_left', data: { room: 'r-club', user: me.id } });
    });
    expect(
      await screen.findByText(
        'You were removed from this room. It will disappear from your list when you leave this page.',
      ),
    ).toBeInTheDocument();
    expect(screen.queryByTestId('W-CHAT-07.composer')).not.toBeInTheDocument();
  });

  test('a closed room says so', async () => {
    const sockets = fakeSockets();
    chatApi({ extra: { 'POST /api/auth/ws-ticket': json({ ticket: 't' }) } });
    renderApp('/rooms/r-club', { as: me });
    await screen.findByTestId('W-CHAT-07.composer');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    act(() => {
      sockets.last().open();
      sockets.last().receive({ type: 'chat.room_closed', data: { room: 'r-club' } });
    });
    expect(await screen.findByText('This room was closed.')).toBeInTheDocument();
  });

  test('a dropped connection says Reconnecting… until it is back', async () => {
    const sockets = fakeSockets();
    chatApi({
      messages: [text('m-1', selin, 'first', 1)],
      extra: { 'POST /api/auth/ws-ticket': json({ ticket: 't' }) },
    });
    renderApp('/rooms/r-club', { as: me });
    await screen.findByTestId('W-CHAT-07.message-m-1');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    act(() => sockets.last().open());
    expect(screen.queryByTestId('W-CHAT-07.reconnecting')).not.toBeInTheDocument();
    act(() => sockets.last().serverClose(1006));
    expect(await screen.findByTestId('W-CHAT-07.reconnecting')).toHaveTextContent('Reconnecting…');
  });

  test('back online: missed messages load and the banner counts them (UI-178)', async () => {
    const sockets = fakeSockets();
    const before = text('m-1', selin, 'first', 1);
    const missed = text('m-2', deniz, 'missed one', 2);
    chatApi({
      messages: [before],
      extra: {
        'POST /api/auth/ws-ticket': json({ ticket: 't' }),
        [`GET ${CLUB}/messages`]: [json([before]), json([missed, before])],
      },
    });
    renderApp('/rooms/r-club', { as: me });
    await screen.findByTestId('W-CHAT-07.message-m-1');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    act(() => sockets.last().open());
    expect(await screen.findByTestId('W-CHAT-07.message-m-2')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.back-online')).toHaveTextContent(
      'Back online, 1 new message',
    );
  });
});

describe('W-CHAT-06 private conversation', () => {
  const twin = {
    user: { id: deniz.id, username: 'deniz', verified: true },
    match_percent: 87,
    relation: 'matched',
    shared_favorites: [
      { id: 27205, title: 'Perfect Days', poster_path: '/p.jpg', release_year: 2023 },
    ],
    loved_unseen: [],
    films_hidden: false,
  };
  const conversation = (extra = {}) =>
    chatApi({
      room: withDeniz,
      messages: [],
      roomMembers: [
        { user: ada, role: 'member', joined_at: '2026-09-01T10:00:00Z' },
        { user: deniz, role: 'member', joined_at: '2026-09-01T10:00:00Z' },
      ],
      extra: {
        'GET /api/rooms/r-deniz': json(details(withDeniz)),
        'GET /api/matches/twins/u-deniz': json(twin),
        'GET /api/matches': json({
          matches: [{ user: twin.user, matched_at: new Date(2026, 10, 3, 12).toISOString() }],
        }),
        ...extra,
      },
    });

  test('the header names the match with the score; the cinema pane links to their cinema', async () => {
    conversation();
    renderApp('/rooms/r-deniz', { as: me, width: 1600 });

    expect(await screen.findByTestId('W-CHAT-07.room-name')).toHaveTextContent('deniz');
    expect(await screen.findByText('87% match · Matched 3 Nov')).toBeInTheDocument();
    // RR-056: the subtitle ends with an ellipsis when it does not fit.
    const subtitle = within(screen.getByTestId('W-CHAT-07.room-meta')).getByText(
      '87% match · Matched 3 Nov',
    );
    expect(subtitle.tagName).toBe('SPAN');
    expect(subtitle).toHaveClass('truncate');
    const pane = await screen.findByTestId('W-CHAT-06.cinema');
    expect(within(pane).getByRole('link', { name: 'Visit cinema' })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
    expect(within(pane).getByRole('link', { name: 'Perfect Days' })).toHaveAttribute(
      'href',
      '/film/27205',
    );
    expect(within(pane).getByRole('button', { name: 'Report @deniz' })).toBeInTheDocument();
    expect(within(pane).getByRole('button', { name: 'Block @deniz' })).toBeInTheDocument();
  });

  // RR-005 / UI-098: Block is in the conversation pane, not on every line of the other person.
  test("the other person's messages offer Copy and Report, not Block", async () => {
    conversation({
      'GET /api/rooms/r-deniz/messages': json([
        text('m-d1', deniz, 'Hello there', 1, { room: 'r-deniz' }),
      ]),
    });
    renderApp('/rooms/r-deniz', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-d1.more'));
    const menu = await screen.findByRole('menu');
    expect(within(menu).getByTestId('W-CHAT-07.menu.report')).toBeInTheDocument();
    expect(within(menu).queryByTestId('W-CHAT-07.menu.block')).toBeNull();
  });

  test('an empty conversation says hello to the match by name (UI-153)', async () => {
    conversation();
    renderApp('/rooms/r-deniz', { as: me });

    expect(await screen.findByText('Say hello to deniz')).toBeInTheDocument();
    expect(screen.getByTestId('W-CHAT-07.composer')).toHaveAttribute(
      'placeholder',
      'Message deniz',
    );
  });

  test('a conversation with someone no longer a twin still opens, without a score', async () => {
    conversation({ 'GET /api/matches/twins/u-deniz': failure(404, 'not_found') });
    renderApp('/rooms/r-deniz', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.room-name')).toHaveTextContent('deniz');
    expect(screen.queryByText(/% match/)).not.toBeInTheDocument();
  });
});

describe('W-CHAT-07 on a phone', () => {
  test('the list has its own header', async () => {
    chatApi();
    renderApp('/rooms', { as: me, width: 360, touch: true });
    expect(await screen.findByRole('heading', { name: 'Rooms' })).toBeInTheDocument();
    expect(await screen.findByTestId('W-CHAT-07.room-r-club')).toBeInTheDocument();
  });

  test('a room opens full screen with a way back', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me, width: 360, touch: true });
    expect(await screen.findByRole('link', { name: 'All rooms' })).toHaveAttribute(
      'href',
      '/rooms',
    );
    expect(screen.queryByTestId('W-CHAT-07.room-r-club')).not.toBeInTheDocument();
  });

  test('a room that fails to load keeps the way back', async () => {
    chatApi({ extra: { [`GET ${CLUB}`]: failure(500, 'internal') } });
    renderApp('/rooms/r-club', { as: me, width: 360, touch: true });
    expect(await screen.findByText("Couldn't load this room.")).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'All rooms' })).toHaveAttribute('href', '/rooms');
  });
});

// BG-CHAT-01 (UI-095, UI-196): a ChatUser with `photo_version` shows the photo, else initials.
// #482: the photo is read with my session, because a plain `<img>` sends no token and a
// matches-only or private profile answers it with 404 (SEC-PROF-06).
describe('W-CHAT-07 profile photos', () => {
  const PHOTO = (username: string) => `GET /api/profiles/${username}/photo?v=v1`;
  const selinWithPhoto = { ...selin, photo_version: 'v1' };

  test('a bubble shows the author’s photo, read once per author with my token', async () => {
    photoUrls();
    const calls = chatApi({
      messages: [
        text('m-p1', selinWithPhoto, 'With a photo', 1),
        text('m-p2', deniz, 'Without a photo', 2),
        text('m-p3', selinWithPhoto, 'Again', 3),
      ],
      extra: { [PHOTO('selin')]: photo },
    });
    renderApp('/rooms/r-club', { as: me });

    const first = await screen.findByTestId('W-CHAT-07.message-m-p1');
    await waitFor(() => expect(photoIn(first)).toHaveAttribute('src', 'blob:photo'));
    expect(photoIn(screen.getByTestId('W-CHAT-07.message-m-p3'))).toHaveAttribute(
      'src',
      'blob:photo',
    );
    expect(calls.count(PHOTO('selin'))).toBe(1);
    const [{ init }] = calls.calls(PHOTO('selin'));
    expect(new Headers(init.headers).get('Authorization')).toBe('Bearer t');
    const without = screen.getByTestId('W-CHAT-07.message-m-p2');
    expect(photoIn(without)).toBeNull();
  });

  test('a photo that cannot be read leaves the initials', async () => {
    photoUrls();
    const calls = chatApi({
      messages: [text('m-p1', selinWithPhoto, 'With a photo', 1)],
      extra: { [PHOTO('selin')]: failure(404, 'not_found') },
    });
    renderApp('/rooms/r-club', { as: me });

    const bubble = await screen.findByTestId('W-CHAT-07.message-m-p1');
    await waitFor(() => expect(calls.count(PHOTO('selin'))).toBe(1));
    expect(photoIn(bubble)).toBeNull();
    expect(bubble).toHaveTextContent(/^S/);
  });

  test('a conversation row, its header and the cinema pane show the other person’s photo', async () => {
    photoUrls();
    const withPhoto = { ...withDeniz, other: { ...deniz, photo_version: 'v1' } };
    const calls = chatApi({
      rooms: [club, withPhoto],
      room: withPhoto,
      extra: {
        'GET /api/rooms/r-deniz': json(details(withPhoto, { other: withPhoto.other })),
        [PHOTO('deniz')]: photo,
      },
    });
    renderApp('/rooms/r-deniz', { as: me, width: 1600 });

    const row = await screen.findByTestId('W-CHAT-07.room-r-deniz');
    await waitFor(() => expect(photoIn(row)).toHaveAttribute('src', 'blob:photo'));
    const header = (await screen.findByTestId('W-CHAT-07.room-name')).closest('header');
    await waitFor(() => expect(photoIn(header!)).toHaveAttribute('src', 'blob:photo'));
    const pane = await screen.findByTestId('W-CHAT-06.cinema');
    await waitFor(() => expect(photoIn(pane)).toHaveAttribute('src', 'blob:photo'));
    const [{ init }] = calls.calls(PHOTO('deniz'));
    expect(new Headers(init.headers).get('Authorization')).toBe('Bearer t');
  });

  test('without photos the rows keep their initials', async () => {
    chatApi();
    renderApp('/rooms', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.tab-messages'));
    const row = await screen.findByTestId('W-CHAT-07.room-r-deniz');
    expect(row.querySelector('img')).toBeNull();
  });
});

// BG-CHAT-06: the room names the other person of a conversation, so a conversation not in the
// list yet (just opened) is named without the members call.
describe('W-CHAT-06 the other person from the room', () => {
  test('the header names the other person from the room’s `other`', async () => {
    chatApi({
      rooms: [club],
      room: withDeniz,
      extra: {
        'GET /api/rooms/r-deniz': json(details(withDeniz, { other: deniz })),
        'GET /api/rooms/r-deniz/members': failure(500, 'internal'),
      },
    });
    renderApp('/rooms/r-deniz', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.room-name')).toHaveTextContent('deniz');
  });

  test('without `other` the members still name them', async () => {
    chatApi({
      rooms: [club],
      room: withDeniz,
      roomMembers: [
        { user: ada, role: 'member', joined_at: '2026-09-01T10:00:00Z' },
        { user: deniz, role: 'member', joined_at: '2026-09-01T10:00:00Z' },
      ],
    });
    renderApp('/rooms/r-deniz', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.room-name')).toHaveTextContent('deniz');
  });
});

// BG-CHAT-10 (UI-036; frames W-CHAT-07 list, M-CHAT-01): each row shows its last message and
// its time; without `last_message` the row keeps the room's kind and size.
describe('W-CHAT-07 last message in the list', () => {
  const at = (daysAgo: number, hours = 21, minutes = 2) => {
    const date = new Date();
    date.setDate(date.getDate() - daysAgo);
    date.setHours(hours, minutes, 0, 0);
    return date.toISOString();
  };
  const last = (
    author: typeof selin | null,
    overrides: Partial<Schemas['LastMessageView']> = {},
  ): Schemas['LastMessageView'] => ({
    id: 'm-last',
    author,
    created_at: at(0),
    kind: 'text',
    preview: 'Who else watched Perfect Days?',
    ...overrides,
  });

  test('a room row reads "{author}: {preview}" and the time of today', async () => {
    chatApi({ rooms: [{ ...club, last_message: last(selin) }, kadikoy] });
    renderApp('/rooms', { as: me });

    const row = await screen.findByTestId('W-CHAT-07.room-r-club');
    expect(row).toHaveTextContent('selin: Who else watched Perfect Days?');
    expect(row).toHaveTextContent('21:02');
    // Without a last message the row keeps the room's kind and size.
    expect(screen.getByTestId('W-CHAT-07.room-r-kadikoy')).toHaveTextContent('Public · 64 / 100');
  });

  test('my own message reads "You:"; older ones say Yesterday or the day', async () => {
    chatApi({
      rooms: [
        { ...club, last_message: last(ada, { preview: 'See you there', created_at: at(1) }) },
        { ...kadikoy, last_message: last(selin, { created_at: at(9) }) },
      ],
    });
    renderApp('/rooms', { as: me });

    const mine = await screen.findByTestId('W-CHAT-07.room-r-club');
    expect(mine).toHaveTextContent('You: See you there');
    expect(mine).toHaveTextContent('Yesterday');
    const older = new Date(at(9));
    const month = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' ')[older.getMonth()];
    expect(screen.getByTestId('W-CHAT-07.room-r-kadikoy')).toHaveTextContent(
      `${older.getDate()} ${month}`,
    );
  });

  test('a spoiler names its film, a deleted message and a card say what they are', async () => {
    chatApi({
      rooms: [
        {
          ...club,
          last_message: last(selin, { preview: null, spoiler: { film: 27205 } }),
        },
        { ...kadikoy, last_message: last(deniz, { kind: 'deleted', preview: null }) },
        {
          ...withDeniz,
          last_message: last(deniz, {
            kind: 'card',
            preview: null,
            card: { type: 'movie_night', id: 'n-1' },
          }),
        },
      ],
      extra: { 'GET /api/films/27205': json({ film: { id: 27205, title: 'Perfect Days' } }) },
    });
    renderApp('/rooms', { as: me });

    const spoiler = await screen.findByTestId('W-CHAT-07.room-r-club');
    await waitFor(() => expect(spoiler).toHaveTextContent('selin: Spoiler · Perfect Days'));
    expect(spoiler).not.toHaveTextContent('Who else');
    expect(screen.getByTestId('W-CHAT-07.room-r-kadikoy')).toHaveTextContent(
      'deniz: Message deleted',
    );
    await userEvent.click(screen.getByTestId('W-CHAT-07.tab-messages'));
    // In a conversation the other person's message has no name before it.
    const card = await screen.findByTestId('W-CHAT-07.room-r-deniz');
    expect(card).toHaveTextContent('Movie Night');
    expect(card).not.toHaveTextContent('deniz: ');
  });

  describe('live, with a room open (#404)', () => {
    /** Opens Slow Cinema Club; the server's list can change while it is open. */
    async function open(rooms: Schemas['MyRoomView'][]) {
      const sockets = fakeSockets();
      const server = { rooms };
      chatApi({
        extra: {
          'POST /api/auth/ws-ticket': json({ ticket: 't' }),
          'GET /api/rooms/mine': () => Response.json(server.rooms),
          'GET /api/rooms/r-kadikoy': json(details(kadikoy)),
          'GET /api/rooms/r-kadikoy/messages': json([]),
          'GET /api/rooms/r-kadikoy/members': json([]),
          'POST /api/rooms/r-kadikoy/read': empty(204),
        },
      });
      renderApp('/rooms/r-club', { as: me });
      await screen.findByTestId('W-CHAT-07.composer');
      await waitFor(() => expect(sockets.all().length).toBe(1));
      // Opened after the first list, so the frame below is all that changes the row.
      await screen.findByTestId('W-CHAT-07.room-r-club');
      return { server, socket: sockets.last() };
    }

    const names = () =>
      screen
        .getAllByTestId(/^W-CHAT-07\.room-r-[a-z]+$/)
        .map((row) => row.getAttribute('data-testid'));

    test('a message in the open room changes its row and moves it, without an unread count', async () => {
      const newer = { ...kadikoy, last_message: last(deniz, { preview: 'Tickets are out' }) };
      const { server, socket } = await open([newer, { ...club, unread: 0 }]);
      expect(names()).toEqual(['W-CHAT-07.room-r-kadikoy', 'W-CHAT-07.room-r-club']);

      // The server may count the message before this page has marked it read.
      server.rooms = [
        { ...club, unread: 1, last_message: last(selin, { preview: 'Doors at 19:30' }) },
        newer,
      ];
      act(() =>
        socket.receive({ type: 'chat.message', data: text('m-live', selin, 'Doors at 19:30') }),
      );

      const row = screen.getByTestId('W-CHAT-07.room-r-club');
      await waitFor(() => expect(row).toHaveTextContent('selin: Doors at 19:30'));
      expect(row).toHaveTextContent('21:02');
      expect(names()).toEqual(['W-CHAT-07.room-r-club', 'W-CHAT-07.room-r-kadikoy']);
      expect(screen.queryByTestId('W-CHAT-07.room-r-club.unread')).not.toBeInTheDocument();
    });

    test('a busy open room does not keep the list waiting', async () => {
      const { server, socket } = await open([{ ...club, unread: 0 }, kadikoy]);
      server.rooms = [club, { ...kadikoy, unread: 1 }];
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'Date'] });

      // A message every 300 ms, so the room is never quiet for the usual 400 ms.
      for (let i = 0; i < 8; i++) {
        await act(async () => {
          socket.receive({ type: 'chat.message', data: text(`m-${i}`, selin, 'and then', 40 + i) });
          await vi.advanceTimersByTimeAsync(300);
        });
      }

      expect(screen.getByTestId('W-CHAT-07.room-r-kadikoy.unread')).toHaveTextContent('1');
    });

    test('a message in the open room does not hide the count of another room', async () => {
      const { server, socket } = await open([{ ...club, unread: 0 }, kadikoy]);
      // Kadıköy was read here a moment ago: the new message must count again.
      const name = () => screen.findByTestId('W-CHAT-07.room-name');
      await userEvent.click(screen.getByTestId('W-CHAT-07.room-r-kadikoy'));
      await waitFor(async () => expect(await name()).toHaveTextContent('Kadıköy'));
      await userEvent.click(screen.getByTestId('W-CHAT-07.room-r-club'));
      await waitFor(async () => expect(await name()).toHaveTextContent('Slow Cinema Club'));

      server.rooms = [club, { ...kadikoy, unread: 1 }];
      act(() => {
        const other = text('m-other', deniz, 'Tickets are out', 40, { room: 'r-kadikoy' });
        socket.receive({ type: 'chat.message', data: other });
        socket.receive({ type: 'chat.message', data: text('m-live', selin, 'Doors at 19:30') });
      });

      expect(await screen.findByTestId('W-CHAT-07.room-r-kadikoy.unread')).toHaveTextContent('1');
      expect(screen.queryByTestId('W-CHAT-07.room-r-club.unread')).not.toBeInTheDocument();
    });
  });
});

// BG-CHAT-12 (frames M-CHAT-07 "Mute counters · Off", M-CHAT-10.room-header "Mute room"):
// a muted room keeps its own counter but stays out of every total.
describe('W-CHAT-07 muted rooms', () => {
  test('a muted room’s unread stays out of the tab and the Rooms badge', async () => {
    chatApi({
      rooms: [
        { ...club, muted: true },
        { ...kadikoy, unread: 1 },
      ],
    });
    renderApp('/rooms', { as: me });

    const nav = await screen.findByRole('navigation', { name: 'Main' });
    expect(await screen.findByTestId('W-CHAT-07.room-r-club.unread')).toHaveTextContent('2');
    await waitFor(() =>
      expect(within(nav).getByRole('link', { name: /^Rooms/ })).toHaveAccessibleName(/1/),
    );
    expect(screen.getByTestId('W-CHAT-07.tab-rooms')).toHaveTextContent('1');
    expect(screen.getByTestId('W-CHAT-07.tab-rooms')).not.toHaveTextContent('3');
  });

  test('Room info mutes and unmutes the room', async () => {
    const api = chatApi({
      extra: { [`PUT ${CLUB}/mute`]: empty(204), [`DELETE ${CLUB}/mute`]: empty(204) },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.info'));
    const mute = await screen.findByTestId('W-CHAT-07.mute');
    expect(mute).toHaveAttribute('aria-checked', 'false');
    await userEvent.click(mute);
    await waitFor(() => expect(mute).toHaveAttribute('aria-checked', 'true'));
    expect(api.count(`PUT ${CLUB}/mute`)).toBe(1);
    await userEvent.click(mute);
    await waitFor(() => expect(mute).toHaveAttribute('aria-checked', 'false'));
    expect(api.count(`DELETE ${CLUB}/mute`)).toBe(1);
  });

  test('a private conversation is muted from its cinema pane', async () => {
    const api = chatApi({
      room: withDeniz,
      extra: {
        'GET /api/rooms/r-deniz': json(details(withDeniz, { other: deniz, muted: true })),
        'DELETE /api/rooms/r-deniz/mute': empty(204),
      },
    });
    renderApp('/rooms/r-deniz', { as: me, width: 1600 });

    const mute = await screen.findByTestId('W-CHAT-06.mute');
    expect(mute).toHaveAttribute('aria-checked', 'true');
    await userEvent.click(mute);
    await waitFor(() => expect(mute).toHaveAttribute('aria-checked', 'false'));
    expect(api.count('DELETE /api/rooms/r-deniz/mute')).toBe(1);
  });
});

// BG-CHAT-11 (frames M-CHAT-10.chat-message-long-press "Reply", W-CHAT-07 hover bar): Reply
// puts the message over the composer; the sent message carries `reply_to`; a reply shows its
// quote as the reader may see it. No frame draws a jump to the original, so the quote is text.
describe('W-CHAT-07 replies', () => {
  const quoted = text('m-q', selin, 'Who else watched Perfect Days this week?', 2);

  test('Reply quotes the message over the composer and sends `reply_to`', async () => {
    const sent = text('m-r', ada, 'Me!', 30, {
      reply_to: {
        id: 'm-q',
        state: 'text',
        author: selin,
        preview: 'Who else watched Perfect Days this week?',
      },
    });
    const api = chatApi({
      messages: [quoted],
      extra: { [`POST ${CLUB}/messages`]: json(sent, 201) },
    });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-q.more'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.menu.reply'));
    const quote = await screen.findByTestId('W-CHAT-07.reply');
    expect(quote).toHaveTextContent('Replying to selin');
    expect(quote).toHaveTextContent('Who else watched Perfect Days this week?');
    const composer = screen.getByTestId('W-CHAT-07.composer');
    expect(composer).toHaveFocus();

    await userEvent.type(composer, 'Me!');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));

    expect(await screen.findByTestId('W-CHAT-07.message-m-r')).toBeInTheDocument();
    expect(api.bodies(`POST ${CLUB}/messages`)).toEqual([
      { text: 'Me!', spoiler: null, reply_to: 'm-q' },
    ]);
    expect(screen.queryByTestId('W-CHAT-07.reply')).not.toBeInTheDocument();
  });

  test('the quote can be dropped before sending', async () => {
    const api = chatApi({
      messages: [quoted],
      extra: { [`POST ${CLUB}/messages`]: json(text('m-n', ada, 'Plain', 31), 201) },
    });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-q.more'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.menu.reply'));
    await userEvent.click(
      within(await screen.findByTestId('W-CHAT-07.reply')).getByRole('button', {
        name: 'Cancel reply',
      }),
    );
    expect(screen.queryByTestId('W-CHAT-07.reply')).not.toBeInTheDocument();
    await userEvent.type(screen.getByTestId('W-CHAT-07.composer'), 'Plain');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));
    await waitFor(() =>
      expect(api.bodies(`POST ${CLUB}/messages`)).toEqual([{ text: 'Plain', spoiler: null }]),
    );
  });

  test('a reply shows its quote: text, spoiler, deleted or unavailable', async () => {
    chatApi({
      messages: [
        text('m-1', deniz, 'Me!', 3, {
          reply_to: { id: 'm-q', state: 'text', author: selin, preview: 'Who else watched?' },
        }),
        text('m-2', deniz, 'No spoilers please', 4, {
          reply_to: { id: 'm-s', state: 'text', author: selin, spoiler: true },
        }),
        text('m-3', deniz, 'What did it say?', 5, {
          reply_to: { id: 'm-d', state: 'deleted', author: null },
        }),
        text('m-4', deniz, 'Hm.', 6, { reply_to: { id: 'm-u', state: 'unavailable' } }),
        text('m-5', deniz, 'Plain message', 7),
      ],
    });
    renderApp('/rooms/r-club', { as: me });

    expect(await screen.findByTestId('W-CHAT-07.message-m-1.quote')).toHaveTextContent(
      'selinWho else watched?',
    );
    const spoiler = screen.getByTestId('W-CHAT-07.message-m-2.quote');
    expect(spoiler).toHaveTextContent('Spoiler');
    expect(screen.getByTestId('W-CHAT-07.message-m-3.quote')).toHaveTextContent('Message deleted');
    expect(screen.getByTestId('W-CHAT-07.message-m-4.quote')).toHaveTextContent(
      'This message is unavailable',
    );
    expect(screen.queryByTestId('W-CHAT-07.message-m-5.quote')).not.toBeInTheDocument();
  });

  test('a reply that cannot be sent keeps the text and drops the quote', async () => {
    chatApi({
      messages: [quoted],
      extra: {
        [`POST ${CLUB}/messages`]: failure(422, 'validation', "You can't reply to this message."),
      },
    });
    renderApp('/rooms/r-club', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-07.message-m-q.more'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.menu.reply'));
    const composer = screen.getByTestId('W-CHAT-07.composer');
    await userEvent.type(composer, 'Me!');
    await userEvent.click(screen.getByTestId('W-CHAT-07.send'));

    expect(await screen.findByRole('alert')).toHaveTextContent("You can't reply to this message.");
    expect(composer).toHaveValue('Me!');
    expect(screen.queryByTestId('W-CHAT-07.reply')).not.toBeInTheDocument();
  });
});

// BG-CHAT-13 (UI-163; frames W-CHAT-05, M-CHAT-07): when the owner leaves, `chat.member_left`
// names the new owner, and open pages switch the owner badge without a reload.
describe('W-CHAT-07 a new owner', () => {
  /** The room and its members, as the server answers before and after deniz left. */
  const asMember = (after: Schemas['MemberView'][] = []) => {
    const sockets = fakeSockets();
    const left = { now: false };
    chatApi({
      room: { ...club, role: 'member' },
      roomMembers: [
        { user: deniz, role: 'owner', joined_at: '2026-09-01T10:00:00Z' },
        { user: selin, role: 'moderator', joined_at: '2026-09-02T10:00:00Z' },
        { user: ada, role: 'member', joined_at: '2026-09-03T10:00:00Z' },
      ],
      extra: { 'POST /api/auth/ws-ticket': json({ ticket: 't' }) },
    });
    const answer = globalThis.fetch;
    const mine = after.find((member) => member.user.id === me.id)?.role ?? 'member';
    vi.stubGlobal('fetch', (input: RequestInfo | URL, init?: RequestInit) => {
      if (left.now && input === CLUB)
        return Promise.resolve(Response.json(details(club, { role: mine, members: 2 })));
      if (left.now && input === `${CLUB}/members`) return Promise.resolve(Response.json(after));
      return answer(input, init);
    });
    return { ...sockets, left };
  };
  // The socket opens and the page's catch-up reads are answered before a frame comes.
  const connected = async (sockets: ReturnType<typeof asMember>) => {
    act(() => sockets.last().open());
    await act(() => new Promise((done) => setTimeout(done, 20)));
  };

  test('another member becomes the owner: their badge says Owner', async () => {
    const sockets = asMember([
      { user: selin, role: 'owner', joined_at: '2026-09-02T10:00:00Z' },
      { user: ada, role: 'member', joined_at: '2026-09-03T10:00:00Z' },
    ]);
    renderApp('/rooms/r-club', { as: me, width: 1600 });
    await screen.findByTestId('W-CHAT-07.composer');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    await connected(sockets);
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    await userEvent.click(await screen.findByTestId('W-CHAT-07.info-members'));
    expect(await screen.findByTestId('W-CHAT-05.member-u-selin')).toHaveTextContent('Room mod');
    sockets.left.now = true;
    act(() =>
      sockets.last().receive({
        type: 'chat.member_left',
        data: { room: 'r-club', user: 'u-deniz', owner: 'u-selin' },
      }),
    );
    await waitFor(() =>
      expect(screen.getByTestId('W-CHAT-05.member-u-selin')).toHaveTextContent('Owner'),
    );
    expect(screen.queryByTestId('W-CHAT-05.member-u-deniz')).not.toBeInTheDocument();
  });

  test('I become the owner: Room info offers the owner’s tools', async () => {
    const sockets = asMember([
      { user: ada, role: 'owner', joined_at: '2026-09-03T10:00:00Z' },
      { user: selin, role: 'moderator', joined_at: '2026-09-02T10:00:00Z' },
    ]);
    renderApp('/rooms/r-club', { as: me, width: 1600 });
    await screen.findByTestId('W-CHAT-07.composer');
    await waitFor(() => expect(sockets.all().length).toBe(1));

    await connected(sockets);
    sockets.left.now = true;
    act(() =>
      sockets.last().receive({
        type: 'chat.member_left',
        data: { room: 'r-club', user: 'u-deniz', owner: me.id },
      }),
    );
    await userEvent.click(screen.getByTestId('W-CHAT-07.info'));
    const pane = await screen.findByTestId('W-CHAT-07.room-info');
    expect(await within(pane).findByRole('button', { name: 'Edit room' })).toBeInTheDocument();
  });
});
