import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';

export type Loaded<T> = { status: 'loading' } | { status: 'ready'; data: T } | { status: 'failed' };

/**
 * GETs `path` while `enabled`, and again after `reload()`. A newer answer replaces the older
 * one; a cancelled request is ignored.
 */
export function useApiData<T>(path: string, enabled: boolean): [Loaded<T>, () => void] {
  const [state, setState] = useState<Loaded<T>>({ status: 'loading' });
  const [version, setVersion] = useState(0);

  useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ status: 'ready', data }))
      .catch(() => {
        if (!controller.signal.aborted) setState({ status: 'failed' });
      });
    return () => controller.abort();
  }, [path, enabled, version]);

  const reload = useCallback(() => setVersion((current) => current + 1), []);
  return [state, reload];
}
