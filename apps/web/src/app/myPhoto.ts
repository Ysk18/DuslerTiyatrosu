import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../api/client.ts';

type Listener = (version: string | null) => void;
const listeners = new Set<Listener>();

/**
 * Tells the shell that my profile photo changed here (uploaded, or removed: `null`), so the
 * account menu shows it at once.
 */
export function myPhotoChanged(version: string | null) {
  listeners.forEach((listener) => listener(version));
}

/**
 * The version of the signed-in user's profile photo for the account menu (#431), or `null`
 * without one, while unknown and for guests. `Me` does not carry it (the photo is profile's, not
 * identity's), so it is read from my own lobby when the shell opens; then `myPhotoChanged`
 * keeps it.
 */
export function useMyPhoto(username: string | null): string | null {
  const [photo, setPhoto] = useState<{ username: string; version: string | null } | null>(null);

  useEffect(() => {
    if (!username) return;
    const controller = new AbortController();
    api<Schemas['LobbyDto']>(`/api/profiles/${encodeURIComponent(username)}`, {
      signal: controller.signal,
    })
      .then((lobby) => {
        if (!controller.signal.aborted) {
          setPhoto({ username, version: lobby.photo_version ?? null });
        }
      })
      .catch(() => {
        // The initial stays.
      });
    const changed: Listener = (version) => {
      // An answer still on its way is older than this change.
      controller.abort();
      setPhoto({ username, version });
    };
    listeners.add(changed);
    return () => {
      controller.abort();
      listeners.delete(changed);
    };
  }, [username]);

  return photo && photo.username === username ? photo.version : null;
}
