import { expect, test } from 'vitest';
import { keyPart, linkOf, relativeTime, textRuns } from './data.ts';
import { blueTickRemoved, matchRequest } from './testing.ts';

// The three decisions on a blue tick application open the verified account page (FR-03.2).
test.each(['verification_approved', 'verification_rejected', 'verification_revoked'] as const)(
  'a %s notice opens the verified account page',
  (kind) => {
    expect(linkOf({ ...blueTickRemoved, kind })).toBe('/settings/verified');
  },
);

// C-NOTIF-ROW's bold key part (UI-103): the person's name wherever it is in the text, else the
// first sentence; nothing when the text is one sentence (RR-011: a whole bold text read louder
// than an unread row).
test.each([
  ['mert sent you a match request', 'mert', 'mert'],
  ['Match request from cem', 'cem', 'cem'],
  ['Your review was removed. It broke the rules.', null, 'Your review was removed.'],
  ['Voting closes in 1 hour', null, null],
])('the key part of "%s" (by %s)', (text, actor, key) => {
  expect(keyPart(text, actor)).toBe(key);
});

test('times read as the bell and the notifications page show them', () => {
  const now = new Date(2026, 10, 14, 22, 0);
  const at = (minutes: number) => new Date(now.getTime() - minutes * 60_000).toISOString();
  expect(relativeTime(at(0), now)).toBe('now');
  expect(relativeTime(at(5), now)).toBe('5 min');
  expect(relativeTime(at(120), now)).toBe('2 h');
  expect(relativeTime(at(24 * 60), now)).toBe('Yesterday');
});

// BG-SOC-07: the server's runs when they mark a key part and join to the text; else the guess.
test('the runs of a notice: the server marks the key part, or the row guesses it', () => {
  const runs = [
    { text: 'Cancelled:', strong: true },
    { text: ' Sunday double feature?', strong: false },
  ];
  expect(
    textRuns({ ...blueTickRemoved, text: 'Cancelled: Sunday double feature?', parts: runs }),
  ).toEqual(runs);
  // The contract's placeholder (one plain run): the actor's name is guessed.
  expect(textRuns(matchRequest)).toEqual([
    { text: 'Match request from ', strong: false },
    { text: 'mert', strong: true },
  ]);
  // Runs that do not join to the text are not trusted.
  expect(
    textRuns({
      ...matchRequest,
      text: 'Voting closes in 1 hour',
      parts: [{ text: 'x', strong: true }],
    }),
  ).toEqual([{ text: 'Voting closes in 1 hour', strong: false }]);
});
