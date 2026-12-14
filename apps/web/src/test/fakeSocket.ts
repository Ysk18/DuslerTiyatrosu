import { vi } from 'vitest';

/**
 * A stand-in for the browser's `WebSocket` in unit tests (ADR 0018: no real server). The test
 * plays the server: `open()`, `receive(frame)` and `serverClose(code)`.
 */
export class FakeSocket {
  static all: FakeSocket[] = [];
  readonly url: string;
  onopen: ((event: Event) => void) | null = null;
  onmessage: ((event: MessageEvent) => void) | null = null;
  onclose: ((event: CloseEvent) => void) | null = null;
  /** The code the client closed it with, if it did. */
  closedWith: number | undefined;

  constructor(url: string) {
    this.url = url;
    FakeSocket.all.push(this);
  }

  open() {
    this.onopen?.(new Event('open'));
  }

  /** The server sends `frame` (JSON unless it is already text). */
  receive(frame: unknown) {
    const data = typeof frame === 'string' ? frame : JSON.stringify(frame);
    this.onmessage?.(new MessageEvent('message', { data }));
  }

  /** The server or the network closes it with `code`. */
  serverClose(code: number) {
    this.onclose?.({ code } as CloseEvent);
  }

  close(code = 1000) {
    this.closedWith = code;
  }

  send() {}
}

/** Replaces `WebSocket` with `FakeSocket` for one test; `last()` is the newest socket. */
export function fakeSockets() {
  FakeSocket.all = [];
  vi.stubGlobal('WebSocket', FakeSocket);
  return {
    all: () => FakeSocket.all,
    last: () => {
      const socket = FakeSocket.all.at(-1);
      if (!socket) throw new Error('no socket was opened');
      return socket;
    },
  };
}
