import { useEffect, useState } from 'react';
import { api } from './client.ts';

/**
 * A user's profile photo as an address for `<img src>`, or `null` while it loads, without a
 * `version` (no photo, or their profile is hidden from me) and when it cannot be read. The photo
 * follows the profile's privacy level, so it is read with the session: a plain `<img src>` to the
 * API sends no token and gets `404` for a matches-only or private profile (SEC-PROF-06).
 */
export function useProfilePhoto(
  username: string,
  version: string | null | undefined,
): string | null {
  const [loaded, setLoaded] = useState<{ path: string; url: string } | null>(null);
  const path = version
    ? `/api/profiles/${encodeURIComponent(username)}/photo?v=${encodeURIComponent(version)}`
    : null;

  useEffect(() => {
    if (!path) return;
    const controller = new AbortController();
    let url: string | null = null;
    api<Blob>(path, { answer: 'blob', signal: controller.signal })
      .then((blob) => {
        if (controller.signal.aborted) return;
        url = URL.createObjectURL(blob);
        setLoaded({ path, url });
      })
      .catch(() => {
        // The default image stays.
      });
    return () => {
      controller.abort();
      if (url) URL.revokeObjectURL(url);
    };
  }, [path]);

  return path && loaded?.path === path ? loaded.url : null;
}
