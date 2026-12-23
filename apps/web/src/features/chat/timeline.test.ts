import { describe, expect, test } from 'vitest';
import type { Message } from './data.ts';
import { ada, deniz, selin, text } from './testing.ts';
import { applyFrame, withoutBlocked } from './timeline.ts';

const original = text('m-1', selin, 'The ending is a dream', 1);
const reply = text('m-2', deniz, 'I did not know that', 2, {
  reply_to: { id: 'm-1', state: 'text', author: selin, preview: 'The ending is a dream' },
});
const other = text('m-3', ada, 'Hello', 3);
const timeline = [original, reply, other];
const quoteOf = (messages: Message[]) => messages.find((message) => message.id === 'm-2')?.reply_to;
const gone = { room: 'r-club', id: 'm-1' };

describe('a deleted message', () => {
  test('is deleted in the replies that quote it too (WSO-001)', () => {
    const after = applyFrame(timeline, { type: 'chat.message_deleted', data: gone });

    expect(after[0]).toMatchObject({ kind: 'deleted', body: null });
    expect(quoteOf(after)).toMatchObject({ state: 'deleted', author: null, preview: null });
    expect(JSON.stringify(after)).not.toContain('dream');
    expect(after[2]).toBe(other);
  });

  test('is unavailable in them when moderation removed it', () => {
    const after = applyFrame(timeline, { type: 'chat.message_removed', data: gone });

    expect(quoteOf(after)).toMatchObject({ state: 'unavailable', preview: null });
  });

  test('changes a reply whose original is not loaded', () => {
    const after = applyFrame([reply], { type: 'chat.message_deleted', data: gone });

    expect(quoteOf(after)).toMatchObject({ state: 'deleted', preview: null });
  });
});

describe('a spoiler mark', () => {
  const mark = (marked: boolean) =>
    ({ type: 'chat.spoiler_mark', data: { ...gone, marked } }) as const;

  test('hides the words in the replies that quote it (WSO-002)', () => {
    const after = applyFrame(timeline, mark(true));

    expect(after[0].spoiler_marked).toBe(true);
    expect(quoteOf(after)).toMatchObject({ state: 'text', spoiler: true, preview: null });
  });

  test('taken off shows the message and the quote again', () => {
    // As the server sends a marked message: `spoiler` without a film.
    const marked = [
      { ...original, spoiler: { film: null }, spoiler_marked: true },
      {
        ...reply,
        reply_to: {
          id: 'm-1',
          state: 'text' as const,
          author: selin,
          preview: null,
          spoiler: true,
        },
      },
    ];
    const after = applyFrame(marked, mark(false));

    expect(after[0]).toMatchObject({ spoiler: null, spoiler_marked: false });
    expect(quoteOf(after)).toMatchObject({ spoiler: false, preview: 'The ending is a dream' });
  });

  test('taken off a message that is not loaded keeps the quote hidden', () => {
    const hidden = applyFrame([reply], mark(true));

    expect(quoteOf(applyFrame(hidden, mark(false)))).toMatchObject({ spoiler: true });
  });
});

describe('a block (WSO-044)', () => {
  test('takes away their messages and their words in replies', () => {
    const after = withoutBlocked(timeline, selin.id, false);

    expect(after.map((message) => message.id)).toEqual(['m-2', 'm-3']);
    expect(quoteOf(after)).toMatchObject({ state: 'unavailable', author: null, preview: null });
  });

  test('collapses them for who runs the room (SR-16)', () => {
    const after = withoutBlocked(timeline, selin.id, true);

    expect(after.map((message) => Boolean(message.from_blocked))).toEqual([true, false, false]);
    // The server hides the quote from them too: only the message itself stays.
    expect(quoteOf(after)).toMatchObject({ state: 'unavailable', author: null, preview: null });
  });
});
