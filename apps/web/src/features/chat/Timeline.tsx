import { useEffect, useRef, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { useLive } from '../../api/live.ts';
import BlockDialog from '../identity/BlockDialog.tsx';
import ReportDialog from '../identity/ReportDialog.tsx';
import Composer from './Composer.tsx';
import Dialog from './Dialog.tsx';
import {
  type ChatUser,
  chatFrame,
  HISTORY_PAGE,
  type Message,
  type RoomRole,
  roomPath,
} from './data.ts';
import { useFilmTitle } from './films.ts';
import { LoadFailed, Loading, UserName } from './parts.tsx';
import { buttonStyles } from './styles.ts';

interface Props {
  roomId: string;
  /** The viewer's role: the owner and room moderators delete any message (FR-11.10). */
  role: RoomRole;
  meId: string;
  /** The line under a report's title ("In Slow Cinema Club"); none in a private conversation. */
  reportContext?: string;
  /** Another member's message arrived live (the room marks itself read). */
  onIncoming?: () => void;
  /** The viewer blocked a message's author here (their messages are already gone). */
  onBlocked?: (username: string) => void;
  /** Called once the room ends for the viewer: removed, left on another device, or closed. */
  onEnded?: () => void;
}

/** The items shown, oldest first, and whether older ones exist. */
interface Shown {
  items: Message[];
  more: boolean;
}

type State = { status: 'loading' } | { status: 'failed' } | ({ status: 'ready' } & Shown);

type Change = (shown: Shown) => Shown;

/** Why the composer is gone: removed (a send answered 404), left elsewhere, or closed. */
type Ended = 'removed' | 'left' | 'closed';

const ENDED_TEXT: Record<Ended, string> = {
  removed: "You were removed from this room. You can't send messages here any more.",
  left: "You're no longer a member of this room.",
  closed: 'This room was closed.',
};

/** The room's timeline, oldest first, and the composer under it (FR-11.8–FR-11.11, FR-11.15). */
export default function Timeline({
  roomId,
  role,
  meId,
  reportContext,
  onIncoming,
  onBlocked,
  onEnded,
}: Props) {
  const [state, setState] = useState<State>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  const [loadingOlder, setLoadingOlder] = useState(false);
  const [deleting, setDeleting] = useState<Message | null>(null);
  const [reporting, setReporting] = useState<Message | null>(null);
  const [blocking, setBlocking] = useState<ChatUser | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [ended, setEnded] = useState<Ended | null>(null);
  // The room pane hides its plans link once the room has ended for the viewer (#209 review).
  useEffect(() => {
    if (ended) onEnded?.();
  }, [ended, onEnded]);
  // Changes that arrive live before the history has loaded wait here, so none is lost.
  const loaded = useRef(false);
  const waiting = useRef<Change[]>([]);
  // Live changes while a catch-up request is out: its answer may be older than they are.
  const sinceCatchUp = useRef<Change[] | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    loaded.current = false;
    api<Message[]>(roomPath(roomId, '/messages'), { signal: controller.signal })
      .then((page) => {
        const first = { items: [...page].reverse(), more: page.length === HISTORY_PAGE };
        const shown = waiting.current.reduce((current, change) => change(current), first);
        waiting.current = [];
        loaded.current = true;
        setState({ status: 'ready', ...shown });
      })
      .catch(() => {
        if (!controller.signal.aborted) setState({ status: 'failed' });
      });
    return () => controller.abort();
  }, [roomId, version]);

  // Applies `change` to the items as they are when it runs, not as they were when the request
  // started: loading older messages, deleting, sending and live frames can come in any order
  // (#106).
  const apply = (change: Change) => {
    if (!loaded.current) {
      waiting.current.push(change);
      return;
    }
    setState((current) =>
      current.status === 'ready' ? { status: 'ready', ...change(current) } : current,
    );
  };
  const update = (change: (items: Message[]) => Message[], nextMore?: boolean) =>
    apply((current) => ({ items: change(current.items), more: nextMore ?? current.more }));

  /** A change a frame brings; replayed after a catch-up answer that may predate it. */
  const live = (change: (items: Message[]) => Message[]) => {
    const asChange: Change = (current) => ({ ...current, items: change(current.items) });
    sinceCatchUp.current?.push(asChange);
    apply(asChange);
  };

  /** Reloads the newest page after the connection (re)opened: frames may have been missed. */
  async function catchUp() {
    sinceCatchUp.current = [];
    try {
      const page = await api<Message[]>(roomPath(roomId, '/messages'));
      const since = sinceCatchUp.current ?? [];
      apply((current) =>
        since.reduce(
          (shown, change) => change(shown),
          withNewest(current, [...page].reverse(), page.length === HISTORY_PAGE),
        ),
      );
    } catch {
      // The next opening tries again; what is shown stays.
    } finally {
      sinceCatchUp.current = null;
    }
  }

  useLive({
    frame: (raw) => {
      const frame = chatFrame(raw);
      if (!frame || frame.data.room !== roomId) return;
      switch (frame.type) {
        case 'chat.message': {
          const message = frame.data;
          live((current) => withMessage(current, message));
          if (message.author?.id !== meId) onIncoming?.();
          break;
        }
        case 'chat.message_deleted': {
          const { id } = frame.data;
          live((current) => current.map((item) => (item.id === id ? asDeleted(item) : item)));
          break;
        }
        case 'chat.message_removed': {
          const { id } = frame.data;
          live((current) => current.filter((item) => item.id !== id));
          break;
        }
        case 'chat.spoiler_mark': {
          const { id, marked } = frame.data;
          live((current) => withMark(current, id, marked));
          break;
        }
        case 'chat.member_left':
          if (frame.data.user === meId) setEnded('left');
          break;
        case 'chat.room_closed':
          setEnded('closed');
          break;
      }
    },
    resync: () => void catchUp(),
  });

  if (state.status === 'loading') return <Loading />;
  if (state.status === 'failed') return <LoadFailed retry={() => setVersion((v) => v + 1)} />;
  const { items, more } = state;

  async function loadOlder() {
    const oldest = items[0];
    if (!oldest) return;
    setLoadingOlder(true);
    try {
      const page = await api<Message[]>(
        roomPath(roomId, `/messages?before=${encodeURIComponent(oldest.id)}`),
      );
      update((current) => [...[...page].reverse(), ...current], page.length === HISTORY_PAGE);
    } catch {
      setProblem("Couldn't load older messages. Try again.");
    } finally {
      setLoadingOlder(false);
    }
  }

  async function confirmDelete(message: Message) {
    setDeleting(null);
    try {
      await api(roomPath(roomId, `/messages/${encodeURIComponent(message.id)}`), {
        method: 'DELETE',
      });
      update((current) => current.map((item) => (item.id === message.id ? asDeleted(item) : item)));
    } catch {
      setProblem("Couldn't delete the message. Try again.");
    }
  }

  /** A room moderator marks a message as a spoiler, or removes the mark (FR-11.17). */
  async function setMark(message: Message, marked: boolean) {
    try {
      await api(roomPath(roomId, `/messages/${encodeURIComponent(message.id)}/spoiler-mark`), {
        method: marked ? 'PUT' : 'DELETE',
      });
      update((current) => withMark(current, message.id, marked));
    } catch {
      setProblem(
        marked
          ? "Couldn't mark the message as a spoiler. Try again."
          : "Couldn't remove the spoiler mark. Try again.",
      );
    }
  }

  /** After a block (here or "Also block" after a report): their messages leave at once. */
  function blocked(author: ChatUser, username: string) {
    setReporting(null);
    setBlocking(null);
    update((current) => current.filter((item) => item.author?.id !== author.id));
    onBlocked?.(username);
  }

  const moderates = role === 'owner' || role === 'moderator';

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex flex-1 flex-col gap-2 overflow-y-auto p-3">
        {more && (
          <button
            type="button"
            className={`${buttonStyles.quiet} self-center`}
            onClick={loadOlder}
            disabled={loadingOlder}
          >
            {loadingOlder ? 'Loading…' : 'Load older messages'}
          </button>
        )}
        {problem && (
          <p role="alert" className="text-sm text-rose-300">
            {problem}
          </p>
        )}
        {items.length === 0 ? (
          <p className="m-auto text-neutral-400">No messages yet. Say hello.</p>
        ) : (
          <ul
            aria-label="Messages"
            className="flex flex-col gap-2"
            data-testid="W-CHAT-07.messages"
          >
            {items.map((message) => {
              const mine = message.author?.id === meId;
              return (
                <Item
                  key={message.id}
                  message={message}
                  mine={mine}
                  canDelete={
                    message.kind !== 'deleted' && message.kind !== 'card' && (mine || moderates)
                  }
                  onDelete={() => setDeleting(message)}
                  canReport={!mine && message.kind === 'text' && message.author != null}
                  onReport={() => setReporting(message)}
                  onBlock={() => message.author && setBlocking(message.author)}
                  mark={markAction(message, mine, moderates)}
                  onMark={(marked) => void setMark(message, marked)}
                />
              );
            })}
          </ul>
        )}
      </div>
      {ended ? (
        <p role="status" className="border-t border-neutral-800 p-3 text-neutral-300">
          {ENDED_TEXT[ended]}
        </p>
      ) : (
        <Composer
          roomId={roomId}
          onSent={(message) => update((current) => withMessage(current, message))}
          onRemoved={() => setEnded('removed')}
        />
      )}
      {reporting?.author && (
        <ReportDialog
          target={{ kind: 'message', id: reporting.id }}
          context={reportContext}
          // A spoiler stays hidden in the dialog too.
          quote={
            reporting.spoiler || !reporting.body
              ? undefined
              : { text: reporting.body, author: reporting.author.username }
          }
          blockable={{ id: reporting.author.id, username: reporting.author.username }}
          onClose={() => setReporting(null)}
          onBlocked={(username) => reporting.author && blocked(reporting.author, username)}
        />
      )}
      {blocking && (
        <BlockDialog
          user={{ id: blocking.id, username: blocking.username }}
          onClose={() => setBlocking(null)}
          onBlocked={(username) => blocked(blocking, username)}
        />
      )}
      {deleting && (
        <Dialog title="Delete this message?" onClose={() => setDeleting(null)}>
          <p>Everyone will see "Message deleted".</p>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              className={buttonStyles.secondary}
              onClick={() => setDeleting(null)}
            >
              Cancel
            </button>
            <button
              type="button"
              className={buttonStyles.danger}
              onClick={() => confirmDelete(deleting)}
            >
              Delete
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}

/**
 * What a room moderator can do with a message's spoiler mark (FR-11.17): mark someone else's text
 * message that its author did not tag, or remove a mark. Never in a private conversation (its
 * members are not room moderators) and never for the author.
 */
function markAction(message: Message, mine: boolean, moderates: boolean): 'mark' | 'unmark' | null {
  if (!moderates || mine || message.kind !== 'text') return null;
  if (message.spoiler_marked) return 'unmark';
  return message.spoiler ? null : 'mark';
}

/** The item `id` with its spoiler mark set or removed: a mark hides it without a film title. */
function withMark(items: Message[], id: string, marked: boolean): Message[] {
  return items.map((item) => {
    if (item.id !== id || item.kind !== 'text') return item;
    if (marked) return { ...item, spoiler: { film: null }, spoiler_marked: true };
    // Only a mark goes: the author's own tag cannot be marked, so there is none to keep.
    return item.spoiler_marked ? { ...item, spoiler: undefined, spoiler_marked: undefined } : item;
  });
}

const asDeleted = (item: Message): Message => ({
  ...item,
  kind: 'deleted',
  body: undefined,
  spoiler: undefined,
  spoiler_marked: undefined,
});

/** `message` added at the end, or replacing the item with its id (the frame and the answer of
 * one's own send both bring it). */
function withMessage(items: Message[], message: Message): Message[] {
  return items.some((item) => item.id === message.id)
    ? items.map((item) => (item.id === message.id ? message : item))
    : [...items, message];
}

/**
 * The newest page (oldest first) merged into what is shown. When it does not reach what is shown
 * and older messages exist, it replaces it: the gap between them is loaded with "older".
 */
function withNewest(shown: Shown, newest: Message[], full: boolean): Shown {
  const known = new Set(shown.items.map((item) => item.id));
  if (full && !newest.some((message) => known.has(message.id))) {
    return { items: newest, more: true };
  }
  const byId = new Map(shown.items.map((item) => [item.id, item]));
  for (const message of newest) byId.set(message.id, message);
  // Message ids are UUIDv7: in text order they are in time order.
  const items = [...byId.values()].sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
  return { items, more: shown.more };
}

function Item({
  message,
  mine,
  canDelete,
  onDelete,
  canReport,
  onReport,
  onBlock,
  mark,
  onMark,
}: {
  message: Message;
  mine: boolean;
  canDelete: boolean;
  onDelete: () => void;
  /** Report and Block, on someone else's message (FR-02.11; not on a card or a deleted one). */
  canReport: boolean;
  onReport: () => void;
  onBlock: () => void;
  /** "Mark as spoiler" or "Remove spoiler mark", for the owner and room moderators (FR-11.17). */
  mark: 'mark' | 'unmark' | null;
  onMark: (marked: boolean) => void;
}) {
  const author = message.author?.username;
  const time = new Date(message.created_at);
  return (
    <li
      data-testid={`W-CHAT-07.message-${message.id}`}
      className={`flex max-w-[85%] flex-col gap-1 rounded-2xl px-3 py-2 ${
        mine ? 'self-end rounded-br-sm bg-rose-950' : 'self-start rounded-bl-sm bg-neutral-900'
      }`}
    >
      <div className="flex items-center gap-2 text-xs text-neutral-400">
        <span className="font-semibold text-neutral-200">
          {mine ? 'You' : message.author ? <UserName user={message.author} /> : 'Deleted account'}
        </span>
        <time dateTime={message.created_at}>
          {time.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
        </time>
        {message.removed && <span className="text-amber-300">Removed by moderation</span>}
        <span className="ml-auto flex gap-3">
          {mark && (
            <button
              type="button"
              data-testid={`W-CHAT-07.${mark === 'mark' ? 'mark-spoiler' : 'unmark-spoiler'}`}
              className="text-neutral-400 hover:text-neutral-100"
              onClick={() => onMark(mark === 'mark')}
            >
              {mark === 'mark' ? 'Mark as spoiler' : 'Remove spoiler mark'}
            </button>
          )}
          {canDelete && (
            <button
              type="button"
              aria-label="Delete message"
              className="text-neutral-400 hover:text-neutral-100"
              onClick={onDelete}
            >
              Delete
            </button>
          )}
          {canReport && (
            <>
              <button
                type="button"
                aria-label={`Report message by ${author}`}
                data-testid="W-CHAT-07.report-message"
                className="text-neutral-400 hover:text-neutral-100"
                onClick={onReport}
              >
                Report
              </button>
              <button
                type="button"
                aria-label={`Block @${author}`}
                data-testid="W-CHAT-07.block-author"
                className="text-rose-300 hover:text-rose-200"
                onClick={onBlock}
              >
                Block
              </button>
            </>
          )}
        </span>
      </div>
      <Content message={message} />
    </li>
  );
}

function Content({ message }: { message: Message }) {
  switch (message.kind) {
    case 'deleted':
      return <p className="text-neutral-400 italic">Message deleted</p>;
    case 'card': {
      // A Movie Night or Film Event card opens its page (FR-11.15, W-NIGHT-01, W-EVENT-03).
      const card = message.card;
      const event = card?.type === 'film_event';
      const label = event ? 'Film Event' : 'Movie Night';
      if (!card) return <p className="font-semibold">{label}</p>;
      const id = encodeURIComponent(card.id);
      return (
        <Link
          to={event ? `/film-events/${id}` : `/movie-nights/${id}`}
          data-testid={event ? `W-EVENT-03.card-${card.id}` : `W-NIGHT-01.card-${card.id}`}
          className="inline-flex items-center gap-2 rounded border border-neutral-700 px-3 py-2 font-semibold hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
        >
          {label}
          <span className="text-sm font-normal text-neutral-400">Open</span>
        </Link>
      );
    }
    case 'text':
      return message.spoiler ? (
        <SpoilerText
          body={message.body ?? ''}
          film={message.spoiler.film}
          testId={`W-CHAT-07.message-${message.id}`}
          marked={message.spoiler_marked === true}
        />
      ) : (
        <p className="break-words whitespace-pre-wrap">{message.body}</p>
      );
  }
}

/**
 * A spoiler stays hidden until the reader asks for it (FR-11.11). A room moderator's mark hides it
 * the same way, without a film title (FR-11.17). Test ids: `<message>.show-spoiler`, then
 * `<message>.text`.
 */
function SpoilerText({
  body,
  film,
  testId,
  marked,
}: {
  body: string;
  film: number | null | undefined;
  testId: string;
  marked: boolean;
}) {
  const [shown, setShown] = useState(false);
  const title = useFilmTitle(film);
  const label = marked ? 'Marked as spoiler' : title ? `Spoiler · ${title}` : 'Spoiler';
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-semibold text-amber-300">{label}</span>
      {shown ? (
        <p className="break-words whitespace-pre-wrap" data-testid={`${testId}.text`}>
          {body}
        </p>
      ) : (
        <button
          type="button"
          className={`${buttonStyles.secondary} self-start`}
          data-testid={`${testId}.show-spoiler`}
          onClick={() => setShown(true)}
        >
          Show spoiler
        </button>
      )}
    </div>
  );
}
