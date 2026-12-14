import { expect, test } from 'vitest';
import { linkOf } from './data.ts';
import { blueTickRemoved } from './testing.ts';

// The three decisions on a blue tick application open the verified account page (FR-03.2).
test.each(['verification_approved', 'verification_rejected', 'verification_revoked'] as const)(
  'a %s notice opens the verified account page',
  (kind) => {
    expect(linkOf({ ...blueTickRemoved, kind })).toBe('/settings/verified');
  },
);
