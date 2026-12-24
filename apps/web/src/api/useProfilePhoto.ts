import { useCallback, useSyncExternalStore } from 'react';
import { api } from './client.ts';

/**
 * Profile photos read with the session, shared by every avatar of the same photo on the page: a
 * room or a list shows one person many times, and one read is enough (#491). The photo is
 * dropped (its read cancelled, its object URL revoked) when no avatar shows it any more, so none
 * stays after leaving the page or logging out. After a failed read (a short network loss) the
 * next avatar of that photo reads it again, for every avatar that shows it.
 */
interface Shared {
  users: number;
  url: string | null;
  failed: boolean;
  controller: AbortController;
  listeners: Set<() => void>;
}

const shared = new Map<string, Shared>();

function read(path: string, photo: Shared) {
  const controller = new AbortController();
  photo.controller = controller;
  photo.failed = false;
  api<Blob>(path, { answer: 'blob', signal: controller.signal })
    .then((blob) => {
      if (controller.signal.aborted) return;
      photo.url = URL.createObjectURL(blob);
      for (const listener of photo.listeners) listener();
    })
    .catch(() => {
      // The default image stays; the next avatar of this photo reads it again.
      if (!controller.signal.aborted) photo.failed = true;
    });
}

function hold(path: string, changed: () => void): () => void {
  let photo = shared.get(path);
  if (!photo) {
    photo = {
      users: 0,
      url: null,
      failed: false,
      controller: new AbortController(),
      listeners: new Set(),
    };
    shared.set(path, photo);
    read(path, photo);
  } else if (photo.failed) {
    read(path, photo);
  }
  const held = photo;
  held.users += 1;
  held.listeners.add(changed);
  return () => {
    held.users -= 1;
    held.listeners.delete(changed);
    if (held.users > 0) return;
    held.controller.abort();
    if (held.url) URL.revokeObjectURL(held.url);
    shared.delete(path);
  };
}

const nothing = () => () => {};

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
  const path = version
    ? `/api/profiles/${encodeURIComponent(username)}/photo?v=${encodeURIComponent(version)}`
    : null;
  const subscribe = useCallback(
    (changed: () => void) => (path ? hold(path, changed) : nothing()),
    [path],
  );
  return useSyncExternalStore(subscribe, () => (path ? (shared.get(path)?.url ?? null) : null));
}
