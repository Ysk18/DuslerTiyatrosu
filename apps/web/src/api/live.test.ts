import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { fakeSockets } from '../test/fakeSocket.ts';
import { type LiveFrame, listen, liveStatus, onLiveStatus } from './live.ts';
import {
  endingSessionHere,
  endSession,
  getAccessToken,
  getSession,
  signIn,
  signOutLocally,
} from './session.ts';

type Handler = () => Response | Promise<Response>;

/**
 * A fake API: each route ("METHOD /path") answers its handlers in turn, then repeats the last one.
 * `count(route)` says how often it was called.
 */
function fakeServer(routes: Record<string, Handler[]>) {
  const served: Record<string, number> = {};
  const fetch = vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
    const key = `${init.method ?? 'GET'} ${String(input)}`;
    const answers = routes[key];
    if (!answers) return new Response('no such route in the test', { status: 404 });
    const index = served[key] ?? 0;
    served[key] = index + 1;
    return answers[Math.min(index, answers.length - 1)]();
  });
  vi.stubGlobal('fetch', fetch);
  return { count: (route: string) => served[route] ?? 0 };
}

const TICKET = 'POST /api/auth/ws-ticket';
const REFRESH = 'POST /api/auth/refresh';

/** Only the ticket route, answering `answers` in turn. */
function ticketRoute(...answers: Handler[]) {
  const server = fakeServer({ [TICKET]: answers });
  return { count: () => server.count(TICKET) };
}

const ticket = (value: string) => () => Response.json({ ticket: value, expires_in: 30 });
const failure =
  (status: number, code: string, headers: Record<string, string> = {}) =>
  () =>
    Response.json({ error: { code, message: code } }, { status, headers });
const newToken = (value: string) => () =>
  Response.json({ access_token: value, token_type: 'Bearer', expires_in: 900 });

const stops: (() => void)[] = [];
/** Listens like a screen does, and stops at the end of the test. */
function screen() {
  const frames: LiveFrame[] = [];
  const resync = vi.fn();
  const stop = listen({ frame: (frame) => frames.push(frame), resync });
  stops.push(stop);
  return { frames, resync, stop };
}

/** Lets the ticket request and its answer finish. */
const settle = () => vi.advanceTimersByTimeAsync(0);

beforeEach(() => {
  vi.useFakeTimers();
  // The first wait before a reconnect is 1–5 s; with this it is exactly 1 s.
  vi.spyOn(Math, 'random').mockReturnValue(0);
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  signIn('access-token');
});

afterEach(() => {
  for (const stop of stops.splice(0)) stop();
  signOutLocally();
  vi.useRealTimers();
});

describe('opening', () => {
  test('a listening screen opens /ws with a fresh ticket', async () => {
    const server = ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();

    screen();
    await settle();

    expect(server.count()).toBe(1);
    expect(sockets.all()).toHaveLength(1);
    expect(sockets.last().url).toBe(`ws://${location.host}/ws?ticket=t-1`);
  });

  test('nothing opens while signed out or while no screen listens', async () => {
    const server = ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();

    await settle();
    signOutLocally();
    screen();
    await settle();

    expect(server.count()).toBe(0);
    expect(sockets.all()).toHaveLength(0);
  });

  test('two screens share one connection and both get every frame', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    const rooms = screen();
    const bell = screen();
    await settle();

    sockets.last().open();
    sockets.last().receive({ type: 'chat.message', data: { id: 'm1' } });
    sockets.last().receive('not json');
    sockets.last().receive({ data: 'no type' });

    expect(sockets.all()).toHaveLength(1);
    const expected = [{ type: 'chat.message', data: { id: 'm1' } }];
    expect(rooms.frames).toEqual(expected);
    expect(bell.frames).toEqual(expected);
  });

  test('every opening asks the screens to catch up over REST', async () => {
    ticketRoute(ticket('t-1'), ticket('t-2'));
    const sockets = fakeSockets();
    const rooms = screen();
    await settle();

    sockets.last().open();
    expect(rooms.resync).toHaveBeenCalledTimes(1);

    sockets.last().serverClose(1013);
    await vi.advanceTimersByTimeAsync(1000);
    sockets.last().open();
    expect(rooms.resync).toHaveBeenCalledTimes(2);
  });
});

describe('closing', () => {
  test('after 1006 or 1013 it waits 1–5 s, doubling up to 60 s, then reconnects', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();

    const waits = [1000, 2000, 4000, 8000, 16000, 32000, 60000, 60000];
    for (const [attempt, wait] of waits.entries()) {
      sockets.last().serverClose(attempt % 2 ? 1013 : 1006);
      await vi.advanceTimersByTimeAsync(wait - 1);
      expect(sockets.all(), `attempt ${attempt + 1}`).toHaveLength(attempt + 1);
      await vi.advanceTimersByTimeAsync(1);
      expect(sockets.all(), `attempt ${attempt + 1}`).toHaveLength(attempt + 2);
    }
  });

  test('an opened connection starts the waits again from 1–5 s', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();

    sockets.last().serverClose(1006);
    await vi.advanceTimersByTimeAsync(1000);
    sockets.last().serverClose(1006);
    await vi.advanceTimersByTimeAsync(2000);
    sockets.last().open();
    sockets.last().serverClose(1013);
    await vi.advanceTimersByTimeAsync(1000);

    expect(sockets.all()).toHaveLength(4);
  });

  test('4001 (the session ended) signs out and does not reconnect', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();

    sockets.last().open();
    sockets.last().serverClose(4001);
    await vi.advanceTimersByTimeAsync(120_000);

    expect(getSession().status).toBe('anonymous');
    expect(sockets.all()).toHaveLength(1);
  });

  test('4001 from outside this tab says why the session ended (WID-001)', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();

    sockets.last().open();
    sockets.last().serverClose(4001);

    expect(getSession()).toEqual({ status: 'anonymous', ended: 'elsewhere' });
  });

  test('4001 for the end this tab asked for leaves it to the caller, without a reason (WID-001)', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();
    sockets.last().open();

    // The server closes the connection before it answers the request that ended the session.
    await endingSessionHere(async () => {
      sockets.last().serverClose(4001);
      expect(getSession().status).toBe('authenticated');
    });
    endSession();

    expect(getSession()).toEqual({ status: 'anonymous' });
    await vi.advanceTimersByTimeAsync(120_000);
    expect(sockets.all()).toHaveLength(1);
  });

  test('4003 shows the suspension and does not reconnect', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();

    sockets.last().serverClose(4003);
    await vi.advanceTimersByTimeAsync(120_000);

    expect(getSession()).toEqual({ status: 'suspended' });
    expect(sockets.all()).toHaveLength(1);
  });

  test('4008 (a newer connection replaced it) reconnects only when the tab is used again', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();

    sockets.last().open();
    sockets.last().serverClose(4008);
    await vi.advanceTimersByTimeAsync(120_000);
    expect(sockets.all()).toHaveLength(1);

    window.dispatchEvent(new Event('focus'));
    await settle();
    expect(sockets.all()).toHaveLength(2);
  });

  test('signing out closes it', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    screen();
    await settle();
    sockets.last().open();

    signOutLocally();

    expect(sockets.last().closedWith).toBe(1000);
  });

  test('it closes a moment after the last screen stops listening, unless another starts', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    const first = screen();
    await settle();
    sockets.last().open();

    first.stop();
    await vi.advanceTimersByTimeAsync(500);
    const second = screen();
    await vi.advanceTimersByTimeAsync(5000);
    expect(sockets.last().closedWith).toBeUndefined();

    second.stop();
    await vi.advanceTimersByTimeAsync(1000);
    expect(sockets.last().closedWith).toBe(1000);
    expect(sockets.all()).toHaveLength(1);
  });
});

describe('the ticket', () => {
  test('a suspended account shows the suspension', async () => {
    ticketRoute(failure(403, 'account_suspended'));
    const sockets = fakeSockets();

    screen();
    await settle();

    expect(getSession()).toEqual({ status: 'suspended' });
    expect(sockets.all()).toHaveLength(0);
  });

  test('a failed request is tried again after the same waits', async () => {
    const server = ticketRoute(() => Promise.reject(new TypeError('offline')), ticket('t-2'));
    const sockets = fakeSockets();

    screen();
    await settle();
    expect(sockets.all()).toHaveLength(0);

    await vi.advanceTimersByTimeAsync(1000);
    expect(server.count()).toBe(2);
    expect(sockets.last().url).toContain('ticket=t-2');
  });

  test('an expired access token is refreshed once, then the ticket is asked again', async () => {
    const server = fakeServer({
      [TICKET]: [failure(401, 'unauthorized'), ticket('t-fresh')],
      [REFRESH]: [newToken('access-token-2')],
    });
    const sockets = fakeSockets();

    screen();
    await settle();

    expect(server.count(REFRESH)).toBe(1);
    expect(server.count(TICKET)).toBe(2);
    expect(getAccessToken()).toBe('access-token-2');
    expect(sockets.all()).toHaveLength(1);
    expect(sockets.last().url).toContain('ticket=t-fresh');
  });

  test('when the refresh fails the user is signed out and nothing tries again', async () => {
    const server = fakeServer({
      [TICKET]: [failure(401, 'unauthorized')],
      [REFRESH]: [failure(401, 'unauthorized')],
    });
    const sockets = fakeSockets();

    screen();
    await settle();
    await vi.advanceTimersByTimeAsync(120_000);

    expect(getSession().status).toBe('anonymous');
    expect(server.count(TICKET)).toBe(1);
    expect(server.count(REFRESH)).toBe(1);
    expect(sockets.all()).toHaveLength(0);
  });

  test('a refresh that is only rate limited keeps the session and tries again later', async () => {
    const server = fakeServer({
      [TICKET]: [failure(401, 'unauthorized'), failure(401, 'unauthorized'), ticket('t-3')],
      [REFRESH]: [failure(429, 'rate_limited', { 'Retry-After': '1' }), newToken('access-token-2')],
    });
    const sockets = fakeSockets();

    screen();
    await settle();
    expect(getSession().status).toBe('authenticated');
    expect(sockets.all()).toHaveLength(0);

    await vi.advanceTimersByTimeAsync(1000);
    expect(server.count(REFRESH)).toBe(2);
    expect(sockets.last().url).toContain('ticket=t-3');
  });

  test('a 429 waits as long as Retry-After says, not only the usual 1 s', async () => {
    const server = ticketRoute(
      failure(429, 'rate_limited', { 'Retry-After': '30' }),
      ticket('t-2'),
    );
    const sockets = fakeSockets();

    screen();
    await settle();
    await vi.advanceTimersByTimeAsync(29_000);
    expect(server.count()).toBe(1);

    await vi.advanceTimersByTimeAsync(1000);
    expect(server.count()).toBe(2);
    expect(sockets.last().url).toContain('ticket=t-2');
  });
});

describe('listeners', () => {
  test('a screen that throws does not keep the frame or the catch-up from the others', async () => {
    ticketRoute(ticket('t-1'));
    const sockets = fakeSockets();
    const shown = vi.spyOn(console, 'error').mockImplementation(() => {});
    stops.push(
      listen({
        frame: () => {
          throw new Error('broken screen');
        },
        resync: () => {
          throw new Error('broken screen');
        },
      }),
    );
    const other = screen();
    await settle();

    sockets.last().open();
    sockets.last().receive({ type: 'chat.message', data: { id: 'm-1' } });

    expect(other.resync).toHaveBeenCalledTimes(1);
    expect(other.frames).toEqual([{ type: 'chat.message', data: { id: 'm-1' } }]);
    expect(shown).toHaveBeenCalledTimes(2);
    shown.mockRestore();
  });
});

describe('status', () => {
  test('connecting, open, reconnecting after a drop, open again; idle when nobody listens', async () => {
    ticketRoute(ticket('t-1'), ticket('t-2'));
    const sockets = fakeSockets();
    const seen: string[] = [];
    const stopWatching = onLiveStatus(() => seen.push(liveStatus()));
    expect(liveStatus()).toBe('idle');

    const rooms = screen();
    expect(liveStatus()).toBe('connecting');
    await settle();
    sockets.last().open();
    expect(liveStatus()).toBe('open');

    sockets.last().serverClose(1006);
    expect(liveStatus()).toBe('reconnecting');
    await vi.advanceTimersByTimeAsync(1000);
    expect(liveStatus()).toBe('reconnecting');
    sockets.last().open();
    expect(liveStatus()).toBe('open');

    rooms.stop();
    await vi.advanceTimersByTimeAsync(1000);
    expect(liveStatus()).toBe('idle');
    stopWatching();
    expect(seen).toEqual(['connecting', 'open', 'reconnecting', 'open', 'idle']);
  });
});
