import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { BlueTick } from './BlueTick.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { UserAvatar } from './UserChip.tsx';

/**
 * C-NOTIF-ROW: one notification, a link to its target or a button when there is none to open
 * (a removal). Unread rows have the dot at their left and bold text, and say "Unread" to screen readers.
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
    /** The photo the reader may see (#485); none: the initial. */
    photo_version?: string | null;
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
      <NotifLead poster={poster} actor={actor} icon={icon} size={size} />
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span
          className={cx(
            '[overflow-wrap:anywhere]',
            'type-body-m',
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
          'absolute left-1 size-2 rounded-full',
          size === 's' ? 'top-5' : 'top-6',
          unread ? 'bg-accent-text' : 'bg-transparent',
        )}
      />
      {unread && <span className="sr-only">Unread</span>}
    </>
  );
  const classes = cx(
    'relative flex w-full items-start gap-3 rounded-m py-2.5 pr-3 pl-4.5 text-left hover:bg-surface-2 focus-visible:bg-surface-2 focus-visible:-outline-offset-2',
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

/** The colours of a notice's icon by what it is about (W-NOTIF-02): nights and events amber, a role
 * or the blue tick blue, a reviewed report green; a removal and the rest stay neutral. */
const ICON_TONES: Record<string, string> = {
  how_to_vote: 'bg-warning-container text-warning-text',
  emoji_events: 'bg-warning-container text-warning-text',
  event: 'bg-warning-container text-warning-text',
  play_circle: 'bg-warning-container text-warning-text',
  update: 'bg-warning-container text-warning-text',
  event_busy: 'bg-warning-container text-warning-text',
  confirmation_number: 'bg-warning-container text-warning-text',
  movie: 'bg-warning-container text-warning-text',
  shield_person: 'bg-verified-container text-verified-tick',
  verified: 'bg-verified-container text-verified-tick',
  task_alt: 'bg-success-container text-success-text',
};

/** What a notification leads with: the film's poster, the person's avatar, or the kind's icon. */
export function NotifLead({
  poster,
  actor,
  icon = 'notifications',
  size = 'm',
}: {
  poster?: string | null;
  actor?: { username: string; photo_version?: string | null } | null;
  icon?: string;
  size?: 's' | 'm';
}) {
  if (poster) {
    return (
      <img
        src={poster}
        alt=""
        className={cx(
          'mt-0.5 shrink-0 rounded-poster bg-surface-2 object-cover',
          size === 's' ? 'h-10.5 w-7' : 'h-12 w-8',
        )}
      />
    );
  }
  if (actor) {
    return <UserAvatar user={actor} size={size === 's' ? 'xs' : 'm'} />;
  }
  return (
    <span
      aria-hidden="true"
      className={cx(
        'grid shrink-0 place-items-center rounded-full',
        ICON_TONES[icon] ?? 'bg-surface-2 text-text-secondary',
        size === 's' ? 'size-7' : 'size-avatar-m',
      )}
    >
      <Icon name={icon} size={size === 's' ? 16 : 20} />
    </span>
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
