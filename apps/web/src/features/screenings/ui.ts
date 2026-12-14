import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useLive } from '../../api/live.ts';

/** Tailwind classes shared by the screenings screens, until the design tokens are generated. */
const button =
  'inline-flex items-center justify-center gap-1 rounded px-3 py-1.5 text-sm disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-rose-400';

export const buttonStyles = {
  primary: `${button} bg-rose-600 font-semibold text-white hover:bg-rose-500`,
  secondary: `${button} border border-neutral-600 hover:bg-neutral-800`,
  danger: `${button} bg-red-700 font-semibold text-white hover:bg-red-600`,
};

export const fieldStyle =
  'w-full rounded border border-neutral-700 bg-neutral-950 px-2 py-1.5 text-neutral-100 focus-visible:outline-2 focus-visible:outline-rose-400';

/** What a page shows while it loads its data. */
export type Load<T> =
  | { kind: 'loading' }
  | { kind: 'ready'; data: T }
  | { kind: 'missing' }
  | { kind: 'failed'; message: string };

/**
 * Loads `path` and reloads it on request. A `404` is `missing` (a hidden night or event is "not
 * found", FR-02.5); other failures keep their message.
 */
export function useLoad<T>(path: string | null) {
  const [state, setState] = useState<Load<T>>({ kind: 'loading' });
  const [version, setVersion] = useState(0);
  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ kind: 'ready', data }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        if (error instanceof ApiError && error.status === 404) setState({ kind: 'missing' });
        else setState({ kind: 'failed', message: messageOf(error) });
      });
    return () => controller.abort();
  }, [path, version]);
  const reload = useCallback(() => setVersion((v) => v + 1), []);
  return [state, reload, setState] as const;
}

/** The message to show for a failed call: the server's own sentence, or a general one. */
export function messageOf(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.code === 'rate_limited') return 'Too many changes. Try again in a minute.';
    return error.message;
  }
  return 'Something went wrong. Try again.';
}

/** The current time, refreshed every `everyMs`; countdowns and "has started" read it. */
export function useNow(everyMs = 30_000): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), everyMs);
    return () => clearInterval(timer);
  }, [everyMs]);
  return now;
}

/**
 * J3: reloads the night or event `id` when its room says it changed (`type` with `{ id }`), and
 * when the live connection (re)opens, since a frame may have been missed while it was closed.
 */
export function useLiveReload(
  type: 'screenings.night_updated' | 'screenings.event_updated',
  id: string,
  reload: () => void,
) {
  useLive({
    frame: (frame) => {
      if (frame.type === type && idOf(frame.data) === id) reload();
    },
    resync: reload,
  });
}

function idOf(data: unknown): unknown {
  return typeof data === 'object' && data !== null && 'id' in data ? data.id : undefined;
}
