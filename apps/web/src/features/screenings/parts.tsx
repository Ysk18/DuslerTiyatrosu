import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useState } from 'react';
import { Link, useLocation } from 'react-router';
import { paths } from '../../app/paths.ts';
import { loginPath } from '../../auth/next.ts';
import {
  BlueTick,
  ButtonLink,
  cx,
  FilmLink,
  Icon,
  Skeleton,
  SystemPage,
  TextField,
  tmdbImage,
  useReducedMotion,
  UserAvatar,
  UserLink,
  fadeInImage,
} from '../../design/index.ts';
import {
  CANCEL_NOTE_MAX,
  cancellerName,
  type FilmEvent,
  type Night,
  type ScreeningFilm,
  type ScreeningUser,
} from './data.ts';
import { dayTime, fullDayTime, leaderLeft } from './format.ts';
import { countryName } from './rules.ts';

export type PillTone = 'vote' | 'live' | 'going' | 'ticket' | 'changed' | 'quiet' | 'danger';

const PILLS: Record<PillTone, string> = {
  vote: 'bg-warning-text text-surface-0',
  live: 'bg-accent-fill text-accent-on-fill',
  going: 'bg-success-container text-success-text',
  ticket: 'bg-accent-container text-accent-text',
  changed: 'bg-warning-container text-warning-text',
  quiet: 'bg-surface-3 text-text-secondary',
  danger: 'bg-danger-container text-danger-text',
};

/** The state badge of a night or event card ("VOTING OPEN", "YOU'RE GOING"). */
export function StatusPill({
  tone,
  icon,
  children,
  testId,
}: {
  tone: PillTone;
  icon: string;
  children: ReactNode;
  testId?: string;
}) {
  return (
    <span
      data-testid={testId}
      className={cx(
        'inline-flex h-6 shrink-0 items-center gap-1 rounded-xs px-2 type-mono-s font-semibold',
        PILLS[tone],
      )}
    >
      <Icon name={icon} size={14} />
      {children}
    </span>
  );
}

/** The mono line over a card's title: "MOVIE NIGHT · FRI 20 NOV · 21:00". */
export function MonoLine({ children, className }: { children: ReactNode; className?: string }) {
  return <p className={cx('type-mono-s font-semibold text-warning-text', className)}>{children}</p>;
}

/** Up to five round avatars, overlapping: decorative, the text next to them names the count. */
export function AvatarStack({ users, max = 5 }: { users: ScreeningUser[]; max?: number }) {
  if (users.length === 0) return null;
  return (
    <span aria-hidden="true" className="flex shrink-0 items-center">
      {users.slice(0, max).map((user, index) => (
        <UserAvatar
          key={user.id}
          user={user}
          size="xs"
          className={cx('ring-2 ring-surface-1', index > 0 && '-ml-2')}
        />
      ))}
    </span>
  );
}

/**
 * The people of a night or event as chips (FR-13.11, FR-14.7): each one links to their cinema;
 * mine says "(you)", the creator has a star, and on a Movie Night a ballot mark says who voted on
 * every film, never what (`voted`, BG-SCR-03, W-NIGHT-04). Blocked and suspended users are already
 * left out by the API.
 */
export function PeopleChips({
  users,
  me,
  creatorId,
  voted,
  testId,
  label,
}: {
  users: ScreeningUser[];
  me: string | null;
  creatorId?: string | null;
  /** The ids of the people who voted on every film. */
  voted?: ReadonlySet<string>;
  testId: string;
  label: string;
}) {
  return (
    <ul aria-label={label} data-testid={testId} className="flex flex-wrap gap-2">
      {users.map((user) => (
        <li key={user.id} className="min-w-0 max-w-full">
          <UserLink
            username={user.username}
            testId={`${testId}.${user.id}`}
            className="flex h-9 min-w-0 max-w-full items-center gap-2 rounded-full bg-surface-2 py-1 pr-3 pl-1 type-body-m text-text-primary hover:bg-surface-3"
          >
            <UserAvatar user={user} size="xs" />
            <span className="truncate">
              {user.username}
              {user.username === me ? ' (you)' : ''}
            </span>
            {user.verified && <BlueTick size={14} />}
            {creatorId === user.id && <Icon name="star" size={16} className="text-warning-text" />}
            {voted?.has(user.id) && (
              <>
                <Icon name="how_to_vote" size={16} className="text-success-text" />
                <span className="sr-only">, voted on every film</span>
              </>
            )}
          </UserLink>
        </li>
      ))}
    </ul>
  );
}

/**
 * A film's poster that fills its box and opens the film page (UI-022). Without a poster: a
 * striped block with a film icon, never the title (UI-079: the title is next to it).
 */
export function FilmPoster({
  film,
  className,
  size = 'w154',
  testId,
}: {
  film: ScreeningFilm;
  className?: string;
  size?: 'w92' | 'w154' | 'w342' | 'w500';
  testId?: string;
}) {
  const src = tmdbImage(film.poster_path, size);
  return (
    <FilmLink
      id={film.id}
      testId={testId}
      aria-label={film.release_year ? `${film.title}, ${film.release_year}` : film.title}
      className={cx('block shrink-0 overflow-hidden bg-surface-2', className)}
    >
      <PosterFill src={src} />
    </FilmLink>
  );
}

/** The image of a poster, or the striped placeholder; decorative. */
export function PosterFill({ src }: { src: string | null }) {
  return src ? (
    <img
      ref={fadeInImage}
      src={src}
      alt=""
      loading="lazy"
      decoding="async"
      className="size-full object-cover"
    />
  ) : (
    <span
      aria-hidden="true"
      className="grid size-full place-items-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_8px,var(--color-surface-3)_8px_16px)] text-text-tertiary"
    >
      <Icon name="movie" size={20} />
    </span>
  );
}

/** The dim red light behind the voting stage and the result (W-NIGHT-04, W-NIGHT-05). */
export function StageGlow() {
  return (
    <span
      aria-hidden="true"
      className="pointer-events-none absolute inset-0 bg-radial from-accent-container/60 to-transparent"
    />
  );
}

/** "Back to the room": every night and event page leads back to its room (FR-11.15). */
export function BackToRoom({ roomId, testId }: { roomId: string; testId: string }) {
  return (
    <Link
      to={paths.room(roomId)}
      data-testid={testId}
      className="inline-flex min-h-11 items-center gap-1.5 rounded-m pr-2 type-label-l text-text-secondary hover:text-text-primary"
    >
      <Icon name="arrow_back" size={20} />
      Back to the room
    </Link>
  );
}

/** The mono section heading of a detail page ("7 GOING", "CANDIDATES · 8 / 10"). */
export function SectionLabel({
  children,
  aside,
  id,
}: {
  children: ReactNode;
  aside?: ReactNode;
  id?: string;
}) {
  return (
    <div className="flex items-baseline justify-between gap-3">
      <h2 id={id} className="type-mono-s font-semibold text-text-secondary">
        {children}
      </h2>
      {aside && <span className="type-label-m text-text-secondary">{aside}</span>}
    </div>
  );
}

/**
 * "Where to watch": the streaming platforms of the viewer's country as tiles that open the
 * platform's site on the film in a new tab (FR-13.8, FR-05.8). Solaris never plays a film. A
 * tile shows the platform's TMDB logo when there is one, its monogram otherwise. Takes catalog's
 * `PlatformDto` and the night's own `ScreeningPlatform` (the same fields, BG-SCR-07).
 */
export function PlatformTiles({
  platforms,
  country,
  testId,
}: {
  platforms: (Schemas['PlatformDto'] | Schemas['ScreeningPlatform'])[];
  country: string;
  testId: string;
}) {
  return (
    <section
      aria-labelledby={`${testId}-title`}
      data-testid={testId}
      className="flex flex-col gap-3"
    >
      <h2 id={`${testId}-title`} className="type-mono-s font-semibold text-text-secondary">
        Where to watch · {countryName(country)}
      </h2>
      {platforms.length === 0 && (
        <p className="type-body-m text-text-secondary">
          Not on a streaming platform in {countryName(country)} right now.
        </p>
      )}
      <ul className={cx('flex flex-wrap gap-4', platforms.length === 0 && 'hidden')}>
        {platforms.map((platform) => (
          <li key={platform.key}>
            <a
              href={platform.search_url}
              target="_blank"
              rel="noopener noreferrer"
              aria-label={`${platform.name}, opens in a new tab`}
              data-testid={`${testId}.${platform.key}`}
              className="group flex w-20 flex-col items-center gap-1.5 rounded-m text-center"
            >
              <span className="relative grid size-12 place-items-center rounded-m border border-outline-subtle bg-surface-2 type-label-l text-text-primary group-hover:border-accent-text">
                {platform.logo_path ? (
                  <img
                    src={tmdbImage(platform.logo_path, 'w92') ?? undefined}
                    alt=""
                    loading="lazy"
                    className="size-full rounded-m object-cover"
                  />
                ) : (
                  monogram(platform.name)
                )}
                <Icon
                  name="open_in_new"
                  size={14}
                  className="absolute -top-1.5 -right-1.5 rounded-full bg-surface-1 text-text-secondary"
                />
              </span>
              <span className="type-body-m text-text-secondary">{platform.name}</span>
            </a>
          </li>
        ))}
      </ul>
    </section>
  );
}

function monogram(name: string): string {
  const words = name.split(/[\s+]+/).filter(Boolean);
  return (words.length > 1 ? words[0][0] + words[1][0] : name.slice(0, 2)).toUpperCase();
}

/**
 * What a guest sees on a night or event link: nights and events live in rooms, so the page asks
 * them to log in (W-SYSTEM-05.guest-*); Log in comes back here.
 */
export function GuestScreen({
  what,
  testId,
}: {
  what: 'Movie Night' | 'Film Event';
  testId: string;
}) {
  const location = useLocation();
  return (
    <SystemPage
      testId={testId}
      icon={what === 'Movie Night' ? 'live_tv' : 'local_activity'}
      iconClassName="text-accent-text"
      eyebrow={what.toUpperCase()}
      title={`Log in to see this ${what}`}
      actions={
        <>
          <ButtonLink
            to={loginPath(`${location.pathname}${location.search}`)}
            variant="primary"
            fullWidth
            testId={`${testId}.log-in`}
          >
            Log in
          </ButtonLink>
          <ButtonLink to={paths.register()} variant="secondary" fullWidth>
            Create account
          </ButtonLink>
        </>
      }
    >
      <p>
        {what === 'Movie Night' ? 'Movie Nights' : 'Film Events'} are planned in rooms. Log in to
        see this one and take part.
      </p>
    </SystemPage>
  );
}

/** The detail page while it loads: the card and two sections as skeletons. */
export function DetailSkeleton({ testId }: { testId: string }) {
  return (
    <div
      data-testid={testId}
      aria-busy="true"
      className="mx-auto flex w-full max-w-180 flex-col gap-6 py-6"
    >
      <p role="status" className="sr-only">
        Loading…
      </p>
      <Skeleton className="h-56 w-full rounded-ticket" />
      <Skeleton className="h-4 w-40" />
      <Skeleton shape="row" />
      <Skeleton shape="row" />
    </div>
  );
}

/** A form error tied to nothing in particular, under the form (`role="alert"`). */
export function FormError({ message, testId }: { message: string | null; testId?: string }) {
  if (!message) return null;
  return (
    <p
      role="alert"
      data-testid={testId}
      className="flex items-start gap-2 type-body-m text-danger-text"
    >
      <Icon name="error" size={18} className="mt-0.5" />
      {message}
    </p>
  );
}

/**
 * C-COUNTDOWN as the result frame draws it (W-NIGHT-05): a film-leader dial with the largest
 * unit, the full time left in mono next to it and the start under it. `role="timer"` reads the
 * words; seconds tick only in the last minute, once a minute under reduced motion.
 */
export function LeaderCountdown({
  to,
  caption,
  testId,
}: {
  to: string;
  caption: string;
  testId: string;
}) {
  const reduced = useReducedMotion();
  const target = new Date(to).getTime();
  const [now, setNow] = useState(() => Date.now());
  const left = target - now;
  useEffect(() => {
    if (left <= 0) return;
    const every = reduced ? 60_000 : left < 61_000 ? 1000 : 15_000;
    const timer = setInterval(() => setNow(Date.now()), every);
    return () => clearInterval(timer);
  }, [left, reduced]);
  const words = leaderLeft(to, now);
  const big =
    left >= 86_400_000
      ? Math.floor(left / 86_400_000)
      : left >= 3_600_000
        ? Math.floor(left / 3_600_000)
        : left >= 60_000
          ? Math.floor(left / 60_000)
          : Math.max(0, Math.ceil(left / 1000));
  // How far the dial's sweep is round its current unit.
  const unit = left >= 86_400_000 ? 86_400_000 : left >= 3_600_000 ? 3_600_000 : 60_000;
  const sweep = Math.round(((left % unit) / unit) * 360);
  return (
    <div className="flex items-center gap-4">
      <span
        aria-hidden="true"
        className="relative grid size-24 shrink-0 place-items-center rounded-full border-4 border-surface-3 bg-surface-1"
      >
        <span
          className="absolute -inset-1 rounded-full"
          style={{
            background: `conic-gradient(var(--color-text-secondary) ${sweep}deg, transparent ${sweep}deg)`,
            mask: 'radial-gradient(circle, transparent 58%, black 59%)',
          }}
        />
        <span className="absolute inset-x-3 top-1/2 h-px bg-outline-strong" />
        <span className="absolute inset-y-3 left-1/2 w-px bg-outline-strong" />
        <span className="relative type-display-l text-text-primary">{big}</span>
      </span>
      <div className="flex flex-col gap-0.5">
        <span
          role="timer"
          aria-label={words ? `Starts in ${words}` : 'Starting now'}
          data-testid={testId}
          className="type-title-l font-bold text-text-primary font-mono"
        >
          {words ?? 'Starting now'}
        </span>
        <span className="type-body-m text-text-secondary">{caption}</span>
      </div>
    </div>
  );
}

/**
 * The canceller's note, quoted with their name ("Half of us are sick, next week!" · Deniz,
 * M-NIGHT-08, W-EVENT-02; BG-SCR-06). Nothing without a note: the server leaves it out when the
 * canceller is hidden from me.
 */
export function CancelNote({ item, testId }: { item: Night | FilmEvent; testId: string }) {
  if (!item.cancel_note) return null;
  const name = cancellerName(item);
  return (
    <blockquote
      data-testid={testId}
      className="border-l-2 border-outline-strong pl-3 type-body-m text-text-secondary [overflow-wrap:anywhere]"
    >
      {`"${item.cancel_note}"`}
      {name && <span className="text-text-tertiary"> · {name}</span>}
    </blockquote>
  );
}

/**
 * When a moved night or event started before (BG-SCR-05): "Now Sat 21 Nov, 21:00 (was Fri 20
 * Nov, 21:00)" on a night card (W-NIGHT-01), "Was Fri 20 Nov 2026, 21:00" under an event's date
 * (W-EVENT-03). Nothing while the server does not know the previous start.
 */
export function PreviousStart({
  item,
  kind,
  testId,
  className,
}: {
  item: Night | FilmEvent;
  kind: 'night' | 'event';
  testId: string;
  className?: string;
}) {
  const was = item.previous_starts_at;
  if (!was) return null;
  return (
    <p data-testid={testId} className={cx('type-body-m text-text-secondary', className)}>
      {kind === 'night'
        ? `Now ${dayTime(item.starts_at)} (was ${dayTime(was)})`
        : `Was ${fullDayTime(was)}`}
    </p>
  );
}

/**
 * The optional note of a cancel (BG-SCR-06), offered only to the creator: the server refuses a
 * room moderator's note on someone else's night or event. At most 200 characters; it passes the
 * content filter on the server, whose refusal shows under the dialog.
 */
export function CancelNoteField({
  value,
  onChange,
  testId,
}: {
  value: string;
  onChange: (value: string) => void;
  testId: string;
}) {
  return (
    <TextField
      label="Note · optional"
      multiline
      rows={2}
      value={value}
      onChange={onChange}
      counterLimit={CANCEL_NOTE_MAX}
      testId={testId}
    />
  );
}
