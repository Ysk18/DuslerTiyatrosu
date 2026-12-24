import { useCallback, useSyncExternalStore } from 'react';
import { api } from '../../api/client.ts';

/**
 * Chat users' profile photos, read with the session (#482): a plain `<img src>` to the API sends
 * no token, so a matches-only or private profile answers `404` even to somebody who may see it
 * (SEC-PROF-06). A room shows the same author many times, so every avatar of one photo shares one
 * read; the photo is dropped when no avatar shows it any more.
 */
interface Shared {
  users: number;
  url: string | null;
  controller: AbortController;
  listeners: Set<() => void>;
}

const shared = new Map<string, Shared>();

function hold(path: string, changed: () => void): () => void {
  let photo = shared.get(path);
  if (!photo) {
    const controller = new AbortController();
    const created: Shared = { users: 0, url: null, controller, listeners: new Set() };
    shared.set(path, created);
    api<Blob>(path, { answer: 'blob', signal: controller.signal })
      .then((blob) => {
        if (controller.signal.aborted) return;
        created.url = URL.createObjectURL(blob);
        for (const listener of created.listeners) listener();
      })
      .catch(() => {
        // The initials stay.
      });
    photo = created;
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
 * A chat user's photo as an address for `<img src>`, or `null` to show initials: while it loads,
 * when it cannot be read, and without `photo_version` (BG-CHAT-01: the server leaves it out when
 * there is no photo or the viewer may not see it).
 */
export function useChatPhoto(
  user: { username: string; photo_version?: string | null } | null | undefined,
): string | null {
  const path = user?.photo_version
    ? `/api/profiles/${encodeURIComponent(user.username)}/photo?v=${encodeURIComponent(user.photo_version)}`
    : null;
  const subscribe = useCallback(
    (changed: () => void) => (path ? hold(path, changed) : nothing()),
    [path],
  );
  return useSyncExternalStore(subscribe, () => (path ? (shared.get(path)?.url ?? null) : null));
}
