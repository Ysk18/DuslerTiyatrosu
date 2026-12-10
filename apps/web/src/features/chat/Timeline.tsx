import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import Composer from './Composer.tsx';
import Dialog from './Dialog.tsx';
import { HISTORY_PAGE, type Message, type RoomRole, roomPath } from './data.ts';
import { useFilmTitle } from './films.ts';
import { LoadFailed, Loading, UserName } from './parts.tsx';
import { buttonStyles } from './styles.ts';

interface Props {
  roomId: string;
  /** The viewer's role: the owner and room moderators delete any message (FR-11.10). */
  role: RoomRole;
  meId: string;
  /** Called once the viewer turns out to be removed from the room (a send answered 404). */
  onRemoved?: () => void;
}

type State =
  | { status: 'loading' }
  | { status: 'failed' }
  | { status: 'ready'; items: Message[]; more: boolean };

/** The room's timeline, oldest first, and the composer under it (FR-11.8–FR-11.11, FR-11.15). */
export default function Timeline({ roomId, role, meId, onRemoved }: Props) {
  const [state, setState] = useState<State>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  const [loadingOlder, setLoadingOlder] = useState(false);
  const [deleting, setDeleting] = useState<Message | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [removed, setRemoved] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    api<Message[]>(roomPath(roomId, '/messages'), { signal: controller.signal })
      .then((page) =>
        setState({
          status: 'ready',
          items: [...page].reverse(),
          more: page.length === HISTORY_PAGE,
        }),
      )
      .catch(() => {
        if (!controller.signal.aborted) setState({ status: 'failed' });
      });
    return () => controller.abort();
  }, [roomId, version]);

  if (state.status === 'loading') return <Loading />;
  if (state.status === 'failed') return <LoadFailed retry={() => setVersion((v) => v + 1)} />;
  const { items, more } = state;

  // Applies `change` to the items as they are when it runs, not as they were when the request
  // started: loading older messages, deleting and sending can finish in any order (#106).
  const update = (change: (items: Message[]) => Message[], nextMore?: boolean) =>
    setState((current) =>
      current.status === 'ready'
        ? { status: 'ready', items: change(current.items), more: nextMore ?? current.more }
        : current,
    );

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
      update((current) =>
        current.map((item) =>
          item.id === message.id
            ? { ...item, kind: 'deleted', body: undefined, spoiler: undefined }
            : item,
        ),
      );
    } catch {
      setProblem("Couldn't delete the message. Try again.");
    }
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
          <ul aria-label="Messages" className="flex flex-col gap-2">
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
                />
              );
            })}
          </ul>
        )}
      </div>
      {removed ? (
        <p role="status" className="border-t border-neutral-800 p-3 text-neutral-300">
          You were removed from this room. You can't send messages here any more.
        </p>
      ) : (
        <Composer
          roomId={roomId}
          onSent={(message) => update((current) => [...current, message])}
          onRemoved={() => {
            setRemoved(true);
            onRemoved?.();
          }}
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

function Item({
  message,
  mine,
  canDelete,
  onDelete,
}: {
  message: Message;
  mine: boolean;
  canDelete: boolean;
  onDelete: () => void;
}) {
  const time = new Date(message.created_at);
  return (
    <li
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
        {canDelete && (
          <button
            type="button"
            aria-label="Delete message"
            className="ml-auto text-neutral-400 hover:text-neutral-100"
            onClick={onDelete}
          >
            Delete
          </button>
        )}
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
        <SpoilerText body={message.body ?? ''} film={message.spoiler.film} />
      ) : (
        <p className="break-words whitespace-pre-wrap">{message.body}</p>
      );
  }
}

/** A spoiler stays hidden until the reader asks for it (FR-11.11). */
function SpoilerText({ body, film }: { body: string; film: number | null | undefined }) {
  const [shown, setShown] = useState(false);
  const title = useFilmTitle(film);
  const label = title ? `Spoiler · ${title}` : 'Spoiler';
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-semibold text-amber-300">{label}</span>
      {shown ? (
        <p className="break-words whitespace-pre-wrap">{body}</p>
      ) : (
        <button
          type="button"
          className={`${buttonStyles.secondary} self-start`}
          onClick={() => setShown(true)}
        >
          Show spoiler
        </button>
      )}
    </div>
  );
}
