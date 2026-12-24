import { type MouseEvent, type ReactNode, useState } from 'react';
import { useProfilePhoto } from '../../api/useProfilePhoto.ts';
import { Button, ChatBubble, cx, Icon, LinkedText } from '../../design/index.ts';
import { useFilmTitle } from './films.ts';
import { clockTime, type Message, type Reply, type RoomRole } from './data.ts';
import { barEntries, type MessageActions, menuEntries, type Pending } from './actions.ts';
import { RoleTag } from './parts.tsx';
import { RoomPlanCard } from '../screenings/RoomPlanCard.tsx';

/**
 * One timeline item (C-CHAT-BUBBLE): mine on the right, theirs on the left with the avatar,
 * name, room role and time on the first of a run; a spoiler, a card or "Message deleted". The
 * item takes the keyboard focus (↑ from the composer); right-click or Shift+F10 opens its menu,
 * and so does its ⋯ More button. A blocked member's message, which only the people who run the
 * room get (`from_blocked`, SR-16), is collapsed to one line until Show; its actions stay.
 */
export function MessageItem({
  message,
  mine,
  role,
  showHeader,
  actions,
  onContextMenu,
  testId,
  before,
}: {
  message: Message;
  mine: boolean;
  role: RoomRole | null;
  showHeader: boolean;
  actions: MessageActions;
  onContextMenu: (event: MouseEvent<HTMLElement>) => void;
  testId: string;
  /** A day separator or the New messages rule above this message, inside its list item. */
  before?: ReactNode;
}) {
  const author = message.author;
  // Only the first bubble of a run shows the avatar; one read per author (#482).
  const authorPhoto = useProfilePhoto(
    author?.username ?? '',
    showHeader ? author?.photo_version : null,
  );
  const filmTitle = useFilmTitle(message.spoiler?.film ?? null);
  const [shown, setShown] = useState(false);
  if (message.kind === 'card' && message.card) {
    return (
      <li data-testid={testId} data-message={message.id} className="px-1 py-2">
        {before}
        <RoomPlanCard card={message.card} />
      </li>
    );
  }
  const deleted = message.kind === 'deleted';
  const entries = menuEntries(actions);
  const hasActions = entries.length > 0;
  const spoiler =
    message.spoiler || message.spoiler_marked
      ? {
          title: message.spoiler ? (filmTitle ?? null) : null,
          filmId: message.spoiler?.film ?? null,
          marked: Boolean(message.spoiler_marked),
        }
      : null;
  return (
    <li data-testid={testId} data-message={message.id} className={showHeader ? 'mt-3' : 'mt-1'}>
      {before}
      <div
        tabIndex={hasActions ? 0 : undefined}
        aria-label={
          hasActions ? `Message from ${mine ? 'you' : (author?.username ?? 'someone')}` : undefined
        }
        onContextMenu={hasActions ? onContextMenu : undefined}
        onKeyDown={(event) => {
          if (hasActions && event.shiftKey && event.key === 'F10') {
            event.preventDefault();
            onContextMenu(event as unknown as MouseEvent<HTMLElement>);
          }
        }}
        className="rounded-m focus-visible:bg-surface-1"
      >
        {message.from_blocked && !shown && !deleted ? (
          <div
            data-testid={`${testId}.blocked`}
            className="flex items-center gap-2 px-2 py-1 type-body-m text-text-tertiary italic"
          >
            <Icon name="block" size={16} />
            <span className="min-w-0 flex-1">Message from a blocked user</span>
            <Button
              variant="ghost"
              size="s"
              onClick={() => setShown(true)}
              className="h-9 px-2 text-accent-text not-italic"
            >
              Show
            </Button>
            {hasActions && (
              <button
                type="button"
                data-testid={`${testId}.more`}
                aria-label="More actions"
                title="More actions"
                aria-haspopup="menu"
                onClick={(event) => onContextMenu(event)}
                className="grid size-8 shrink-0 place-items-center rounded-full text-text-tertiary hover:bg-surface-2 hover:text-text-primary pointer-coarse:size-11"
              >
                <Icon name="more_horiz" size={20} />
              </button>
            )}
          </div>
        ) : (
          <ChatBubble
            kind={deleted ? 'deleted' : mine ? 'mine' : 'theirs'}
            mine={mine}
            author={author && { ...author, avatarUrl: authorPhoto }}
            showHeader={showHeader}
            badge={role && <RoleTag role={role} />}
            text={message.body ?? ''}
            time={{ label: clockTime(message.created_at), iso: message.created_at }}
            spoiler={spoiler}
            quote={
              message.reply_to && <ReplyQuote reply={message.reply_to} testId={`${testId}.quote`} />
            }
            actions={hasActions ? barEntries(actions) : undefined}
            onMore={hasActions ? (event) => onContextMenu(event) : undefined}
            partsTestId={testId}
          />
        )}
      </div>
    </li>
  );
}

/** My message on its way or failed (Sending · Not sent · Retry / Delete). */
export function PendingItem({
  pending,
  onRetry,
  onDiscard,
}: {
  pending: Pending;
  onRetry: () => void;
  onDiscard: () => void;
}) {
  return (
    <li
      className="mt-1 flex flex-col items-end gap-1 px-2"
      data-testid={`W-CHAT-07.pending-${pending.key}`}
    >
      <div
        className={cx(
          'max-w-[min(85%,var(--spacing)*140)] rounded-l rounded-br-xs px-3.5 py-2.5',
          pending.state === 'sending' ? 'bg-accent-container opacity-70' : 'bg-danger-container',
        )}
      >
        {pending.spoiler && (
          <span className="mb-1 block type-mono-s text-spoiler-text uppercase">
            Spoiler{pending.spoilerTitle ? ` · ${pending.spoilerTitle}` : ''}
          </span>
        )}
        <LinkedText text={pending.text} />
      </div>
      {pending.state === 'sending' ? (
        <span className="inline-flex items-center gap-1 type-label-m font-regular text-text-tertiary">
          <Icon name="progress_activity" size={14} /> Sending…
        </span>
      ) : (
        <span className="inline-flex items-center gap-1 type-label-m text-danger-text">
          <Icon name="error" size={16} /> Not sent
          <Button variant="ghost" size="s" onClick={onRetry} className="h-9 px-2 text-accent-text">
            Retry
          </Button>
          <Button
            variant="ghost"
            size="s"
            onClick={onDiscard}
            className="h-9 px-2 text-text-secondary"
          >
            Delete
          </Button>
        </span>
      )}
    </li>
  );
}

/**
 * The message a reply answers, as this reader may see it now (BG-CHAT-11): its author and the
 * start of its text, "Spoiler", "Message deleted" or "This message is unavailable".
 */
function ReplyQuote({ reply, testId }: { reply: Reply; testId: string }) {
  return (
    <div
      data-testid={testId}
      className="flex max-w-90 min-w-0 flex-col rounded-m border-l-3 border-outline-strong bg-surface-1 px-3 py-1.5"
    >
      {reply.state === 'text' ? (
        <>
          {reply.author && (
            <span className="truncate type-label-m text-text-secondary">
              {reply.author.username}
            </span>
          )}
          {reply.spoiler ? (
            <span className="type-body-m text-spoiler-text">Spoiler</span>
          ) : (
            <span className="line-clamp-2 type-body-m text-text-tertiary [overflow-wrap:anywhere]">
              {reply.preview ?? ''}
            </span>
          )}
        </>
      ) : (
        <span className="type-body-m text-text-tertiary italic">
          {reply.state === 'deleted' ? 'Message deleted' : 'This message is unavailable'}
        </span>
      )}
    </div>
  );
}
