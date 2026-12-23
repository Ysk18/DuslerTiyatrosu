import { type MouseEvent, type ReactNode, useState } from 'react';
import { BlueTick } from './BlueTick.tsx';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { linkParts } from './linkParts.ts';
import { FilmLink, UserLink } from './links.tsx';
import type { MenuEntry } from './Menu.tsx';
import { Avatar } from './UserChip.tsx';
import { useFocusOnReveal, useMediaQuery } from './hooks.ts';

export type BubbleState = 'sent' | 'sending' | 'failed' | 'refused';

export interface BubbleAuthor {
  username: string;
  verified?: boolean;
  avatarUrl?: string | null;
}

/** A spoiler: tagged by the author (with its film) or marked by a room moderator. */
export interface BubbleSpoiler {
  /** The film's title, or `null` when no film was chosen. */
  title: string | null;
  /** The film, so the revealed line links to it. */
  filmId?: number | null;
  /** Marked by a room moderator (FR-11.17): "Marked as spoiler" when it names no film. */
  marked?: boolean;
}

/** Message text with its `https://` links opening in a new tab (UI-096). */
export function LinkedText({ text, testId }: { text: string; testId?: string }) {
  return (
    <p
      data-testid={testId}
      className="type-body-l whitespace-pre-line text-text-primary [overflow-wrap:anywhere]"
    >
      {linkParts(text.trimEnd()).map((part, index) =>
        part.href ? (
          <a
            key={index}
            href={part.href}
            target="_blank"
            rel="noopener noreferrer"
            className="font-semibold text-accent-text underline underline-offset-2"
          >
            {part.text}
            <Icon name="open_in_new" size={16} className="ml-0.5 align-[-2px]" />
          </a>
        ) : (
          <span key={index}>{part.text}</span>
        ),
      )}
    </p>
  );
}

/**
 * C-SPOILER-VEIL for a message (FR-11.11, FR-11.17): "Spoiler: {film}" (or "Marked as spoiler"
 * when a room moderator marked it) until this reader shows it; the text is not in the page
 * before that. Shown, it keeps a "SPOILER · {film}" line with the film as a link.
 */
function MessageSpoiler({
  spoiler,
  text,
  testId,
}: {
  spoiler: BubbleSpoiler;
  text: string;
  testId?: string;
}) {
  const [shown, setShown] = useState(false);
  const [content, takeFocus] = useFocusOnReveal<HTMLDivElement>(shown);
  const markedOnly = Boolean(spoiler.marked) && !spoiler.title;
  const label = markedOnly ? 'Marked as spoiler' : `Spoiler: ${spoiler.title ?? 'a film'}`;
  if (!shown) {
    return (
      <button
        type="button"
        data-testid={testId && `${testId}.show-spoiler`}
        aria-label={`${label}. Show`}
        onClick={() => {
          takeFocus();
          setShown(true);
        }}
        className="flex min-h-14 w-full max-w-90 items-center gap-3 rounded-l bg-spoiler-veil px-4 py-2.5 text-left text-spoiler-text hover:brightness-110"
      >
        <Icon name="visibility_off" size={22} />
        <span className="flex min-w-0 flex-col">
          <span className="truncate type-label-l">{label}</span>
          <span className="type-body-m opacity-80">Click or press Enter to reveal</span>
        </span>
      </button>
    );
  }
  return (
    <div
      ref={content}
      tabIndex={-1}
      className="flex flex-col gap-1 rounded-l bg-spoiler-veil px-3.5 py-2.5 focus:outline-none"
    >
      <span className="type-mono-s text-spoiler-text uppercase">
        {markedOnly ? (
          'Marked as spoiler'
        ) : (
          <>
            Spoiler ·{' '}
            {spoiler.filmId != null && spoiler.title ? (
              <FilmLink id={spoiler.filmId} className="normal-case underline">
                {spoiler.title}
              </FilmLink>
            ) : (
              (spoiler.title ?? 'a film')
            )}
          </>
        )}
      </span>
      <LinkedText text={text} testId={testId && `${testId}.text`} />
    </div>
  );
}

/**
 * C-CHAT-BUBBLE: one message (W-CHAT-07, M-CHAT-10). Theirs on the left with the avatar column;
 * the first of a run (`showHeader`) shows the avatar, the name (a link to the cinema), the blue
 * tick, a room role `badge` and the time. Mine on the right in the accent container. The text's
 * `https://` links open in a new tab; a `spoiler` is veiled per reader; `children` is a Movie
 * Night / Film Event card; a reply's `quote` sits above its text; a deleted message says
 * `deletedText`. Sending dims it, failed offers
 * Retry, refused shows the reason (the text went back to the composer).
 *
 * Actions (`actions`, the button entries of the message's menu) appear in a bar over the
 * message on hover and while it has the keyboard focus. Screens without hover
 * (`(hover: none)`) get no bar: there the ⋯ More button in the bubble's row (and a long press,
 * the context menu) opens them. Every message with `onMore` has that visible ⋯ More button,
 * which opens the same actions as a menu (W-CHAT-07.hover-bar-and-right-click-menu).
 *
 * Test ids: `testId` on the root; `partsTestId` (default `testId`) prefixes `.text`,
 * `.show-spoiler` and `.more`.
 */
export function ChatBubble({
  kind,
  mine: mineSide,
  author,
  showHeader = true,
  badge,
  text,
  time,
  spoiler,
  quote,
  deletedText = 'Message deleted',
  state = 'sent',
  refusal,
  onRetry,
  actions,
  onMore,
  children,
  testId,
  partsTestId,
  className,
}: {
  kind: 'mine' | 'theirs' | 'system' | 'deleted';
  /** For a deleted message: it was mine (right side). */
  mine?: boolean;
  author?: BubbleAuthor | null;
  showHeader?: boolean;
  /** The author's room role ("ROOM MOD"), after the name. */
  badge?: ReactNode;
  text?: string;
  time?: { label: string; iso: string };
  spoiler?: BubbleSpoiler | null;
  /** The message this one answers, drawn above its text (a reply). */
  quote?: ReactNode;
  deletedText?: string;
  state?: BubbleState;
  refusal?: string | null;
  onRetry?: () => void;
  actions?: MenuEntry[];
  onMore?: (event: MouseEvent<HTMLButtonElement>) => void;
  children?: ReactNode;
  testId?: string;
  partsTestId?: string;
  className?: string;
}) {
  const ids = partsTestId ?? testId;
  const touch = useMediaQuery('(hover: none)');
  if (kind === 'system') {
    return (
      <p
        data-testid={testId}
        className="mx-auto max-w-120 px-4 py-1 text-center type-body-m text-text-tertiary"
      >
        {text}
      </p>
    );
  }
  const deleted = kind === 'deleted';
  const mine = kind === 'mine' || (deleted && Boolean(mineSide));
  const buttons = (actions ?? []).filter(
    (entry): entry is Extract<MenuEntry, { kind: 'button' }> => entry.kind === 'button',
  );

  let body: ReactNode;
  if (deleted) {
    body = (
      <p className="inline-flex items-center gap-2 rounded-l border border-dashed border-outline-strong px-3.5 py-2 type-body-m text-text-tertiary italic">
        <Icon name="block" size={18} />
        {deletedText}
      </p>
    );
  } else if (children) {
    body = children;
  } else if (spoiler) {
    body = <MessageSpoiler spoiler={spoiler} text={text ?? ''} testId={ids} />;
  } else {
    body = (
      <div
        className={cx(
          'rounded-l px-3.5 py-2.5',
          state === 'failed' || state === 'refused'
            ? 'border border-danger-text bg-danger-container'
            : mine
              ? 'rounded-br-xs bg-accent-container'
              : 'rounded-bl-xs bg-surface-2',
          state === 'sending' && 'opacity-70',
        )}
      >
        <LinkedText text={text ?? ''} testId={ids && `${ids}.text`} />
      </div>
    );
  }

  // A touch screen has no hover: the bar would sit under every message for good, so there
  // only the ⋯ More button (and a long press) open the actions (RR-005).
  const bar =
    buttons.length > 0 && !deleted && !touch ? (
      <div
        className={cx(
          'z-10 flex',
          // Mouse: over the message's top edge, on hover or keyboard focus only.
          'pointer-events-none absolute -top-4 opacity-0 transition-opacity group-focus-within:pointer-events-auto group-focus-within:opacity-100 group-hover:pointer-events-auto group-hover:opacity-100',
          // A focused message item around the bubble (↑ from the composer) shows it too.
          'in-focus-visible:pointer-events-auto in-focus-visible:opacity-100',
          mine ? 'left-2' : 'right-2',
        )}
      >
        <div className="flex w-fit items-center gap-0.5 rounded-m border border-outline-subtle bg-surface-3 p-0.5 shadow-2">
          {buttons.map((entry) => (
            <Button
              key={entry.label}
              variant="ghost"
              size="s"
              icon={entry.icon ?? 'more_horiz'}
              label={entry.label}
              testId={entry.testId}
              onClick={entry.onSelect}
              className={cx('size-10', entry.danger && 'text-danger-text')}
            />
          ))}
        </div>
      </div>
    ) : null;

  return (
    <div
      data-testid={testId}
      className={cx(
        'group relative flex gap-x-3 rounded-m px-2 py-0.5 hover:bg-surface-1/60',
        mine ? 'flex-row-reverse' : 'flex-row',
        className,
      )}
    >
      {!mine && (
        <span className="w-9 shrink-0">
          {showHeader && author && (
            <UserLink username={author.username} tabIndex={-1} aria-hidden="true">
              <Avatar name={author.username} src={author.avatarUrl} size="s" className="size-9" />
            </UserLink>
          )}
        </span>
      )}
      <div
        className={cx(
          'flex max-w-[min(85%,var(--spacing)*140)] min-w-0 flex-col gap-1',
          mine ? 'items-end' : 'items-start',
        )}
      >
        {showHeader && !mine && author && (
          <div className="flex max-w-full min-w-0 items-center gap-1.5 type-label-m">
            <UserLink
              username={author.username}
              className="min-w-0 truncate text-text-secondary hover:underline"
            >
              {author.username}
            </UserLink>
            {author.verified && <BlueTick size={14} />}
            {badge}
            {time && (
              <time
                dateTime={time.iso}
                className="shrink-0 type-mono-s text-text-tertiary normal-case"
              >
                {time.label}
              </time>
            )}
          </div>
        )}
        {quote && !deleted && quote}
        {body}
        {(mine || !showHeader) && time && state === 'sent' && (
          <time dateTime={time.iso} className="sr-only">
            {time.label}
          </time>
        )}
        {state === 'sending' && (
          <span className="inline-flex items-center gap-1 type-mono-s text-text-tertiary normal-case">
            <Icon name="progress_activity" size={14} /> Sending…
          </span>
        )}
        {state === 'failed' && (
          <span className="inline-flex items-center gap-1 type-label-m text-danger-text">
            <Icon name="error" size={16} /> Not sent
            {onRetry && (
              <Button
                variant="ghost"
                size="s"
                onClick={onRetry}
                className="h-9 px-2 text-accent-text"
              >
                Retry
              </Button>
            )}
          </span>
        )}
        {state === 'refused' && refusal && (
          <span className="type-label-m text-danger-text">{refusal}</span>
        )}
      </div>
      {onMore && !deleted && (
        <button
          type="button"
          data-testid={ids && `${ids}.more`}
          aria-label="More actions"
          title="More actions"
          aria-haspopup="menu"
          onClick={onMore}
          className="grid size-8 shrink-0 place-items-center self-center rounded-full text-text-tertiary hover:bg-surface-2 hover:text-text-primary pointer-coarse:size-11"
        >
          <Icon name="more_horiz" size={20} />
        </button>
      )}
      {bar}
    </div>
  );
}
