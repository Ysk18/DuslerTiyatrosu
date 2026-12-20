import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { BlueTick } from './BlueTick.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { Avatar } from './UserChip.tsx';

/**
 * C-NOTIF-ROW: one notification, a link to its target or a button when there is none to open
 * (a removal). Unread rows have the dot and bold text, and say "Unread" to screen readers.
 * `strong` is the key part of the text (the person, the film; UI-103), drawn bold in text.primary
 * while the rest stays regular; `parts` gives the text as runs instead, the `strong` ones bold
 * (BG-SOC-07). A film notice leads with its `poster` (BG-SOC-08), a person's with their avatar,
 * others with the kind's icon. Rows carry `data-row` for the arrow keys of the list around them.
 */
export function NotifRow({
  text,
  strong,
  parts,
  poster,
  actor,
  icon = 'notifications',
  time,
  read,
  href,
  onOpen,
  testId,
  size = 'm',
}: {
  text: string;
  /** The part of `text` to draw bold (its first occurrence). */
  strong?: string | null;
  /** `text` in runs, `strong` ones bold; when given, `strong` is not used. */
  parts?: { text: string; strong: boolean }[];
  /** The address of the film's poster, for a notice about a film. */
  poster?: string | null;
  actor?: {
    username: string;
    verified?: boolean;
    account_type?: Schemas['AccountType'] | null;
    avatar_url?: string | null;
  } | null;
  /** The kind's icon when no person did it. */
  icon?: string;
  time: { label: string; iso: string };
  read: boolean;
  href: string | null;
  onOpen?: () => void;
  testId?: string;
  /** `s` in the bell dropdown, `m` on the notifications page. */
  size?: 's' | 'm';
}) {
  const unread = !read;
  const runs = parts ?? runsOf(text, strong);
  const emphasised = runs.some((run) => run.strong);
  const words = emphasised
    ? runs.map((run, index) =>
        run.strong ? (
          <strong key={index} className="font-bold text-text-primary [overflow-wrap:anywhere]">
            {run.text}
          </strong>
        ) : (
          run.text
        ),
      )
    : text;
  const body = (
    <>
      {poster ? (
        <img
          src={poster}
          alt=""
          className={cx(
            'mt-0.5 shrink-0 rounded-poster bg-surface-2 object-cover',
            size === 's' ? 'h-10.5 w-7' : 'h-12 w-8',
          )}
        />
      ) : actor ? (
        <Avatar
          name={actor.username}
          src={actor.avatar_url}
          size={size === 's' ? 'xs' : 's'}
          className="mt-0.5"
        />
      ) : (
        <span
          className={cx(
            'mt-0.5 grid shrink-0 place-items-center rounded-full bg-surface-2 text-text-secondary',
            size === 's' ? 'size-7' : 'size-avatar-s',
          )}
        >
          <Icon name={icon} size={size === 's' ? 16 : 18} />
        </span>
      )}
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span
          className={cx(
            '[overflow-wrap:anywhere]',
            size === 's' ? 'type-body-m' : 'type-body-l',
            emphasised
              ? unread
                ? 'text-text-primary'
                : 'text-text-secondary'
              : unread
                ? 'font-semibold text-text-primary'
                : 'text-text-secondary',
          )}
        >
          {words}
          {actor?.verified && (
            <>
              {' '}
              <BlueTick size={14} accountType={actor.account_type} />
            </>
          )}
        </span>
        <time dateTime={time.iso} className="type-label-m font-regular text-text-tertiary">
          {time.label}
        </time>
      </span>
      <span
        aria-hidden="true"
        className={cx(
          'mt-2 size-2 shrink-0 rounded-full',
          unread ? 'bg-accent-text' : 'bg-transparent',
        )}
      />
      {unread && <span className="sr-only">Unread</span>}
    </>
  );
  const classes = cx(
    'flex w-full items-start gap-3 rounded-m px-3 py-2.5 text-left hover:bg-surface-2 focus-visible:bg-surface-2 focus-visible:-outline-offset-2',
    unread && 'bg-surface-2/50',
  );
  return (
    <li>
      {href ? (
        <Link to={href} data-row data-testid={testId} onClick={onOpen} className={classes}>
          {body}
        </Link>
      ) : (
        <button type="button" data-row data-testid={testId} onClick={onOpen} className={classes}>
          {body}
        </button>
      )}
    </li>
  );
}

/** `text` with its first `strong` occurrence as the bold run. */
function runsOf(text: string, strong?: string | null) {
  const at = strong ? text.indexOf(strong) : -1;
  if (!strong || at === -1) return [{ text, strong: false }];
  return [
    { text: text.slice(0, at), strong: false },
    { text: strong, strong: true },
    { text: text.slice(at + strong.length), strong: false },
  ];
}
