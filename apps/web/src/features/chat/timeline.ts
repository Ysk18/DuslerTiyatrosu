import type { ChatFrame, Message } from './data.ts';
import { mergeMessages, quoteText } from './data.ts';

/*
 * What a live frame, or something this reader just did, changes in the loaded messages. A reply
 * carries a copy of the message it quotes, so every rule here changes the message and its quotes:
 * the server does the same when it reads the history (`ReplyView::new`).
 */

type Quote = NonNullable<Message['reply_to']>;

const emptyQuote = (quote: Quote, state: Quote['state']): Quote => ({
  id: quote.id,
  state,
  author: null,
  preview: null,
  spoiler: false,
});

function changeMessage(
  messages: Message[],
  id: string,
  message: (message: Message) => Message,
  quote: (quote: Quote) => Quote,
): Message[] {
  return messages.map((item) => {
    const changed = item.id === id ? message(item) : item;
    return changed.reply_to?.id === id
      ? { ...changed, reply_to: quote(changed.reply_to) }
      : changed;
  });
}

/** A message was deleted by its author or a room moderator, or `removed` by moderation. */
function withoutMessage(messages: Message[], id: string, removed: boolean): Message[] {
  return changeMessage(
    messages,
    id,
    (message) => ({
      ...message,
      kind: 'deleted',
      body: null,
      spoiler: null,
      spoiler_marked: false,
      removed,
    }),
    (quote) => emptyQuote(quote, removed ? 'unavailable' : 'deleted'),
  );
}

/** A room moderator put a spoiler mark on a message, or took it off (FR-11.17). */
function withSpoilerMark(messages: Message[], id: string, marked: boolean): Message[] {
  const original = messages.find((message) => message.id === id);
  // The words for the quotes once the mark is off. Without the original they stay hidden.
  const words = original?.kind === 'text' ? original.body : null;
  return changeMessage(
    messages,
    id,
    (message) => ({
      ...message,
      // A mark is never on a message its author tagged, so the tag of a marked one is the mark's.
      spoiler: !marked && message.spoiler_marked ? null : message.spoiler,
      spoiler_marked: marked,
    }),
    (quote) => {
      if (quote.state !== 'text') return quote;
      if (marked) return { ...quote, spoiler: true, preview: null };
      if (!original || !words) return quote;
      return {
        ...quote,
        spoiler: false,
        preview: quoteText({ ...original, spoiler: null, spoiler_marked: false }),
      };
    },
  );
}

/** `messages` after `frame`; frames about members and the room change nothing here. */
export function applyFrame(messages: Message[], frame: ChatFrame): Message[] {
  switch (frame.type) {
    case 'chat.message':
      return mergeMessages(messages, [frame.data]);
    case 'chat.message_deleted':
      return withoutMessage(messages, frame.data.id, false);
    case 'chat.message_removed':
      return withoutMessage(messages, frame.data.id, true);
    case 'chat.spoiler_mark':
      return withSpoilerMark(messages, frame.data.id, frame.data.marked);
    default:
      return messages;
  }
}

/**
 * I just blocked `user`: their messages go, and so do their words in the replies (FR-02.6). Who
 * runs the room (`staff`) keeps the messages, collapsed (SR-16), but not their words in replies:
 * the server hides a quote of a blocked author from everybody.
 */
export function withoutBlocked(messages: Message[], user: string, staff: boolean): Message[] {
  const theirIds = new Set(
    messages.filter((message) => message.author?.id === user).map((message) => message.id),
  );
  return messages
    .filter((message) => staff || message.author?.id !== user)
    .map((message) => {
      const quote = message.reply_to;
      const quotes = quote && (quote.author?.id === user || theirIds.has(quote.id));
      const theirs = message.author?.id === user;
      if (!quotes && !theirs) return message;
      return {
        ...message,
        ...(theirs ? { from_blocked: true } : {}),
        ...(quotes ? { reply_to: emptyQuote(quote, 'unavailable') } : {}),
      };
    });
}
