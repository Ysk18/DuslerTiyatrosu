import { expect, test } from 'vitest';
import { linkOf } from '../../notifications/data.ts';
import { blueTickRemoved } from '../../notifications/testing.ts';

// BG-CHAT-13 (UI-163): the notice to the new owner (`room_owner`) opens its room.
test('a room_owner notice opens the room', () => {
  expect(
    linkOf({ ...blueTickRemoved, kind: 'room_owner', target_kind: 'room', target_id: 'r-club' }),
  ).toBe('/rooms/r-club');
});
