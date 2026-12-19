import type { Schemas } from '@solaris/api-types';
import { empty, fakeApi, type Handler, json, user } from '../../test/api.ts';

/**
 * Fixtures for the chat tests (ADR 0018: fake API answers). Ada (the signed-in user of
 * `user()`) owns Slow Cinema Club, is a member of Kadıköy Thursday Screenings and talks with
 * Deniz in a private conversation.
 */
export const me = user();

export const ada: Schemas['ChatUser'] = { id: me.id, username: 'ada', verified: false };
export const deniz: Schemas['ChatUser'] = { id: 'u-deniz', username: 'deniz', verified: true };
export const selin: Schemas['ChatUser'] = { id: 'u-selin', username: 'selin', verified: false };

export const club: Schemas['MyRoomView'] = {
  id: 'r-club',
  kind: 'private',
  name: 'Slow Cinema Club',
  role: 'owner',
  members: 3,
  unread: 2,
  muted: false,
};

export const kadikoy: Schemas['MyRoomView'] = {
  id: 'r-kadikoy',
  kind: 'public',
  name: 'Kadıköy Thursday Screenings',
  role: 'member',
  members: 64,
  unread: 0,
  muted: false,
};

export const withDeniz: Schemas['MyRoomView'] = {
  id: 'r-deniz',
  kind: 'direct',
  name: null,
  other: deniz,
  role: 'member',
  members: 2,
  unread: 1,
  muted: false,
};

export const details = (
  room: Schemas['MyRoomView'],
  overrides: Partial<Schemas['RoomDetails']> = {},
): Schemas['RoomDetails'] => ({
  id: room.id,
  kind: room.kind,
  name: room.name ?? null,
  description: room.kind === 'direct' ? null : 'Long takes, longer conversations.',
  role: room.role,
  members: room.members,
  muted: room.muted,
  ...overrides,
});

let clock = 0;
/** A text message, `minutes` after 14 Nov 2026 22:00 local time. */
export function text(
  id: string,
  author: Schemas['ChatUser'],
  body: string,
  minutes = clock++,
  overrides: Partial<Schemas['MessageView']> = {},
): Schemas['MessageView'] {
  const at = new Date(2026, 10, 14, 22, minutes);
  return {
    id,
    room: 'r-club',
    author,
    kind: 'text',
    body,
    created_at: at.toISOString(),
    spoiler: null,
    spoiler_marked: false,
    removed: false,
    card: null,
    ...overrides,
  };
}

export const members: Schemas['MemberView'][] = [
  { user: ada, role: 'owner', joined_at: '2026-09-01T10:00:00Z' },
  { user: deniz, role: 'moderator', joined_at: '2026-09-03T10:00:00Z' },
  { user: selin, role: 'member', joined_at: '2026-10-12T10:00:00Z' },
];

/**
 * The answers a room page asks for: my rooms, the room, its newest messages (newest first, as
 * the API answers), its members and the read mark. `extra` adds or replaces routes.
 */
export function chatApi({
  rooms = [club, kadikoy, withDeniz],
  room = club,
  messages = [] as Schemas['MessageView'][],
  roomMembers = members,
  extra = {} as Record<string, Handler | Handler[]>,
} = {}) {
  const base = `/api/rooms/${encodeURIComponent(room.id)}`;
  return fakeApi({
    'GET /api/rooms/mine': json(rooms),
    'GET /api/notifications/unread': json({ unread: 0 }),
    [`GET ${base}`]: json(details(room)),
    [`GET ${base}/messages`]: json([...messages].reverse()),
    [`GET ${base}/members`]: json(roomMembers),
    [`POST ${base}/read`]: empty(204),
    ...extra,
  });
}
