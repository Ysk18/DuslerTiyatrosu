import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { failedLoad, type Load } from '../../auth/load.ts';

export { failedLoad, type Load };

const LOADING = { kind: 'loading' } as const;

/**
 * Loads `path` (nothing while it is `null`) and reloads it on request. A `403` or `404` is
 * `not-found`: the page shows the not-found page, as for a role taken away meanwhile.
 */
export function useLoad<T>(path: string | null) {
  const [version, setVersion] = useState({ n: 0, quiet: false });
  const [result, setResult] = useState<{
    path: string;
    n: number;
    at: number;
    load: Load<T>;
  } | null>(null);
  // Local changes (an added word) replace the data without a new request.
  const [edited, setEdited] = useState<{ path: string; n: number; data: T } | null>(null);
  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    const n = version.n;
    api<T>(path, { signal: controller.signal })
      .then((data) => setResult({ path, n, at: Date.now(), load: { kind: 'ready', data } }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) {
          setResult({ path, n, at: Date.now(), load: failedLoad(error) });
        }
      });
    return () => controller.abort();
  }, [path, version]);
  /** Reads it again; `quiet` keeps the shown data until the answer comes. */
  const reload = useCallback((quiet = false) => setVersion((v) => ({ n: v.n + 1, quiet })), []);
  const current: Load<T> =
    result && result.path === path && (result.n === version.n || version.quiet)
      ? result.load
      : LOADING;
  const state = useMemo<Load<T>>(
    () =>
      current.kind === 'ready' && edited && edited.path === path && edited.n === result?.n
        ? { kind: 'ready', data: edited.data }
        : current,
    [current, edited, path, result],
  );
  /** Changes the shown data in place (after an add or a remove the server confirmed). */
  const update = useCallback(
    (change: (data: T) => T) => {
      if (state.kind !== 'ready' || path === null || !result) return;
      setEdited({ path, n: result.n, data: change(state.data) });
    },
    [state, path, result],
  );
  /** When the shown answer came ("Updated just now"). */
  const loadedAt = current.kind === 'loading' ? null : (result?.at ?? null);
  return [state, reload, update, loadedAt] as const;
}

/** The message to show for a failed call: the server's own sentence, or a general one. */
export function messageOf(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.code === 'rate_limited') return 'Too many requests. Try again in a minute.';
    // A role taken away meanwhile: the server's message is only the word "forbidden".
    if (error.status === 403) return "You can't do this. Reload the page to see what changed.";
    return error.message;
  }
  return 'Something went wrong. Try again.';
}

/** The current time, refreshed every minute, for "2 h ago". */
export function useNow(everyMs = 60_000): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), everyMs);
    return () => clearInterval(timer);
  }, [everyMs]);
  return now;
}
