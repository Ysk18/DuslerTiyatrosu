import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';

export type MyRoom = Schemas['MyRoomView'];
export type RoomDetails = Schemas['RoomDetails'];
export type RoomKind = Schemas['RoomKind'];
export type RoomRole = Schemas['RoomRole'];
export type ChatUser = Schemas['ChatUser'];
export type Message = Schemas['MessageView'];
export type PublicRoom = Schemas['PublicRoomView'];

/** Limits of the chat backend (`crates/chat/src/domain.rs`), so forms stop where the API does. */
export const MESSAGE_MAX = 2000;
export const ROOM_NAME_MIN = 3;
export const ROOM_NAME_MAX = 50;
export const ROOM_DESCRIPTION_MAX = 300;
export const SEARCH_MAX = 100;
export const PUBLIC_ROOMS_PAGE = 20;
export const HISTORY_PAGE = 50;

export type Loaded<T> =
  { status: 'loading' } | { status: 'ready'; data: T } | { status: 'failed'; error: ApiError };

/**
 * GETs `path` (nothing while it is `null`), and again after `reload()`. A reload keeps the
 * current data on screen until the new answer arrives; a cancelled request is ignored.
 */
export function useApiData<T>(path: string | null): [Loaded<T>, () => void] {
  const [state, setState] = useState<{ path: string | null; loaded: Loaded<T> }>({
    path,
    loaded: { status: 'loading' },
  });
  const [version, setVersion] = useState(0);

  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ path, loaded: { status: 'ready', data } }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        const failure = error instanceof ApiError ? error : new ApiError(0, 'unknown', '');
        setState({ path, loaded: { status: 'failed', error: failure } });
      });
    return () => controller.abort();
  }, [path, version]);

  const reload = useCallback(() => setVersion((current) => current + 1), []);
  // An answer for another path is never shown for this one.
  const loaded: Loaded<T> = state.path === path ? state.loaded : { status: 'loading' };
  return [loaded, reload];
}

/** What a room is, as the list and the info pane say it. */
/**
 * The API path of a room. The id comes from the address, and React Router decodes `%2F`, so it
 * is encoded to stay one path segment (`/rooms/..%2Fauth%2Fme` must not reach `/api/auth/me`).
 */
export function roomPath(roomId: string, rest = ''): string {
  return `/api/rooms/${encodeURIComponent(roomId)}${rest}`;
}

export function kindLabel(kind: RoomKind): string {
  switch (kind) {
    case 'public':
      return 'Public room';
    case 'private':
      return 'Private room';
    case 'direct':
      return 'Private conversation';
  }
}

/** A room's name, or the other user's for a private conversation. */
export function roomName(room: { name?: string | null; other?: ChatUser | null }): string {
  return room.name ?? room.other?.username ?? 'Private conversation';
}

/** The text for an `ApiError` in a form: the server's message, or how long to wait. */
export function errorText(error: unknown): string {
  if (!(error instanceof ApiError)) return "Couldn't save. Try again.";
  if (error.status === 429) {
    const seconds = error.retryAfterSeconds ?? 60;
    const m = Math.floor(seconds / 60);
    const s = String(seconds % 60).padStart(2, '0');
    return `Too many tries. Try again in ${m}:${s}.`;
  }
  return error.message;
}

/** The text when joining a room fails with `409` (full room, 100-room limit) or else. */
export function joinErrorText(error: ApiError): string {
  if (error.status === 409 && error.message === 'room is full') {
    return 'This room is full (100 / 100).';
  }
  return errorText(error);
}
