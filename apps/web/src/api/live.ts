import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { callWithFreshToken } from '../auth/bearer.ts';
import { ApiError } from './errors.ts';
import { getSession, markSuspended, onSessionChange, sessionRevoked } from './session.ts';

/**
 * The app's one live connection (`/ws`, WBS-16.6): every screen that wants live updates listens
 * here, never opens its own WebSocket. The rules come from `crates/realtime/CLAUDE.md`.
 *
 * - It is open while the user is signed in and at least one screen listens. It asks for a
 *   ticket (`POST /api/auth/ws-ticket`) and connects with `/ws?ticket=…`. The ticket route is
 *   under `/api/auth/`, which `api()` never refreshes, so it goes through `callWithFreshToken()`:
 *   an expired access token (a tab left idle, a reconnect after a deploy) is refreshed once and
 *   the ticket asked again. A refresh that fails for good signs the user out (or shows the
 *   suspension); a temporary one (offline, `429`) waits as below.
 * - Delivery is best effort: every time it opens, the screens are asked to `resync` (reload
 *   over REST what they show), since frames may have been missed while it was closed.
 * - Close codes: `4001` the session ended (sign out, and Log in says why,
 *   unless this tab ended it itself), `4003` suspended (the suspended screen),
 *   `4008` a sixth connection replaced it (reconnect only when the tab is used again); anything
 *   else, also a failed ticket request, retries after a random 1–5 s, doubling up to 60 s,
 *   and never sooner than a `429`'s `Retry-After`.
 * - A screen whose `frame` or `resync` throws is reported in the console; the other screens
 *   still get theirs.
 * - `useLiveStatus()` says how it is: `idle` (nobody listens, signed out, or replaced by a newer
 *   tab), `connecting` (the first time), `open`, `reconnecting` (it was open and dropped, or a
 *   try failed). A room shows "Reconnecting…" from it (W-CHAT-07.reconnecting).
 */

/** How the live connection is doing (see the comment above). */
export type LiveStatus = 'idle' | 'connecting' | 'open' | 'reconnecting';

/** A frame from the server: `type` names it (`chat.message`), `data` is its body. */
export interface LiveFrame {
  type: string;
  data: unknown;
}

export interface LiveListener {
  frame?: (frame: LiveFrame) => void;
  /** The connection (re)opened: reload what the screen shows. */
  resync?: () => void;
}

const FIRST_WAIT_MS = [1000, 5000] as const;
const LONGEST_WAIT_MS = 60_000;
/** How long the connection stays after the last screen stops, so moving between pages keeps it. */
const LINGER_MS = 1000;

const listeners = new Set<LiveListener>();
let socket: WebSocket | null = null;
let phase: 'idle' | 'connecting' | 'open' | 'waiting' | 'replaced' = 'idle';
/** Failed attempts in a row: the next wait doubles with each. */
let failures = 0;
/** Bumped on every stop, so an answer of an older attempt is ignored. */
let generation = 0;
let retryTimer: ReturnType<typeof setTimeout> | undefined;
let lingerTimer: ReturnType<typeof setTimeout> | undefined;
let status: LiveStatus = 'idle';
/** It opened since the last stop: a new attempt is a reconnect. */
let wasOpen = false;
const statusListeners = new Set<() => void>();

function setStatus(next: LiveStatus) {
  if (next === status) return;
  status = next;
  for (const listener of [...statusListeners]) listener();
}

/** The connection's status now. */
export function liveStatus(): LiveStatus {
  return status;
}

/** Calls `listener` each time the status changes; returns the function that stops it. */
export function onLiveStatus(listener: () => void): () => void {
  statusListeners.add(listener);
  return () => statusListeners.delete(listener);
}

/** The connection's status for a component, updated as it changes. */
export function useLiveStatus(): LiveStatus {
  return useSyncExternalStore(onLiveStatus, liveStatus, () => 'idle');
}

/** Listens to the live connection; returns the function that stops listening. */
export function listen(listener: LiveListener): () => void {
  listeners.add(listener);
  clearTimeout(lingerTimer);
  wake();
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) {
      clearTimeout(lingerTimer);
      lingerTimer = setTimeout(() => {
        if (listeners.size === 0) stop();
      }, LINGER_MS);
    }
  };
}

/** `listen()` for a component, while it is mounted. The latest callbacks are always used. */
export function useLive(listener: LiveListener) {
  const latest = useRef(listener);
  useEffect(() => {
    latest.current = listener;
  });
  useEffect(
    () =>
      listen({
        frame: (frame) => latest.current.frame?.(frame),
        resync: () => latest.current.resync?.(),
      }),
    [],
  );
}

const wanted = () => listeners.size > 0 && getSession().status === 'authenticated';

/** Connects when it should and is not connected: a new screen, a session, a used tab. */
function wake() {
  if (wanted() && (phase === 'idle' || phase === 'replaced')) void connect();
}

function stop() {
  generation += 1;
  clearTimeout(retryTimer);
  phase = 'idle';
  failures = 0;
  wasOpen = false;
  setStatus('idle');
  const open = socket;
  socket = null;
  open?.close(1000);
}

async function connect() {
  const run = ++generation;
  clearTimeout(retryTimer);
  phase = 'connecting';
  setStatus(wasOpen ? 'reconnecting' : 'connecting');
  let ticket: string;
  try {
    ticket = (
      await callWithFreshToken<Schemas['WsTicket']>('/api/auth/ws-ticket', { method: 'POST' })
    ).ticket;
  } catch (error) {
    if (run !== generation) return;
    if (error instanceof ApiError && error.code === 'account_suspended') {
      markSuspended();
    } else if (wanted()) {
      retryLater(error);
    } else {
      stop();
    }
    return;
  }
  if (run !== generation) return;

  const scheme = location.protocol === 'https:' ? 'wss:' : 'ws:';
  const opened = new WebSocket(
    `${scheme}//${location.host}/ws?ticket=${encodeURIComponent(ticket)}`,
  );
  socket = opened;
  opened.onopen = () => {
    if (socket !== opened) return;
    phase = 'open';
    failures = 0;
    wasOpen = true;
    setStatus('open');
    tell((listener) => listener.resync?.());
  };
  opened.onmessage = (event: MessageEvent) => {
    if (socket !== opened) return;
    const frame = parse(event.data);
    if (frame) tell((listener) => listener.frame?.(frame));
  };
  opened.onclose = (event: CloseEvent) => {
    if (socket !== opened) return;
    socket = null;
    closed(event.code);
  };
}

/** Calls every listening screen; one that throws is reported and does not stop the others. */
function tell(call: (listener: LiveListener) => void) {
  for (const listener of [...listeners]) {
    try {
      call(listener);
    } catch (error) {
      console.error('A live update listener failed', error);
    }
  }
}

function closed(code: number) {
  switch (code) {
    case 4001:
      stop();
      sessionRevoked();
      return;
    case 4003:
      stop();
      markSuspended();
      return;
    case 4008:
      phase = 'replaced';
      setStatus('idle');
      return;
    default:
      retryLater();
  }
}

/**
 * Waits a random 1–5 s, doubled for each failure in a row, at most 60 s, then connects. A `429`
 * waits at least its `Retry-After`.
 */
function retryLater(error?: unknown) {
  phase = 'waiting';
  setStatus(wasOpen ? 'reconnecting' : 'connecting');
  const [shortest, longest] = FIRST_WAIT_MS;
  const first = shortest + Math.random() * (longest - shortest);
  const told = error instanceof ApiError ? (error.retryAfterSeconds ?? 0) * 1000 : 0;
  const wait = Math.max(told, Math.min(LONGEST_WAIT_MS, first * 2 ** failures));
  failures += 1;
  retryTimer = setTimeout(() => {
    if (wanted()) void connect();
    else stop();
  }, wait);
}

function parse(text: unknown): LiveFrame | null {
  if (typeof text !== 'string') return null;
  try {
    const value: unknown = JSON.parse(text);
    if (typeof value === 'object' && value !== null && 'type' in value) {
      const { type, data } = value as { type: unknown; data?: unknown };
      if (typeof type === 'string') return { type, data };
    }
  } catch {
    // Not JSON: not a frame.
  }
  return null;
}

// Signing out or a suspension closes the connection; signing in opens it if a screen listens.
onSessionChange(() => {
  if (getSession().status === 'authenticated') wake();
  else stop();
});

// "Used again" after a newer connection replaced this one (4008).
if (typeof window !== 'undefined') {
  window.addEventListener('focus', wake);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') wake();
  });
}
