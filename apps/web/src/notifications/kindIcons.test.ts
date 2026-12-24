import { describe, expect, test } from 'vitest';
import { KIND_ICONS } from './data.ts';

// RR-048: one kind-to-icon map for the bell's dropdown and the notifications page.
describe('notification kind icons', () => {
  test('night, event and room kinds have their own icon', () => {
    expect(KIND_ICONS.night_live).toBe('play_circle');
    expect(KIND_ICONS.event_reminder).toBe('confirmation_number');
    expect(KIND_ICONS.room_owner).toBe('shield_person');
    expect(KIND_ICONS.room_moderator).toBe('shield_person');
  });
});
