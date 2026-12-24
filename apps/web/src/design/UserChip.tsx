import type { Schemas } from '@solaris/api-types';
import { useProfilePhoto } from '../api/useProfilePhoto.ts';
import { avatarColour, initials } from './labels.ts';
import { BlueTick } from './BlueTick.tsx';
import { cx } from './cx.ts';
import { MatchBadge } from './MatchBadge.tsx';
import { UserLink } from './links.tsx';
import { StatusBadge } from './StatusBadge.tsx';

export interface ChipUser {
  username: string;
  /** The display name, shown instead of "@username" when set (BG-PROF-18). */
  shownName?: string | null;
  /** The profile photo's version, when the user has one I may see (`UserAvatar`). */
  photo_version?: string | null;
  verified?: boolean;
  /** The tick's account type, for its tooltip (BG-SOC-01). */
  account_type?: Schemas['AccountType'] | null;
  role?: 'user' | 'moderator' | 'admin';
}

const AVATAR_SIZES = {
  xs: 'size-7 type-label-m',
  s: 'size-avatar-s type-label-m',
  m: 'size-avatar-m type-label-l',
  l: 'size-avatar-l type-display-m',
} as const;

/**
 * A round avatar: the photo, or the initial on the person's own colour. Decorative: the name next to it
 * is what is read.
 */
export function Avatar({
  name,
  src,
  size = 'm',
  className,
}: {
  name: string;
  src?: string | null;
  size?: keyof typeof AVATAR_SIZES;
  className?: string;
}) {
  return (
    <span
      aria-hidden="true"
      className={cx(
        'grid shrink-0 place-items-center overflow-hidden rounded-full font-body text-accent-on-fill',
        AVATAR_SIZES[size],
        className,
      )}
      style={{ backgroundColor: avatarColour(name) }}
    >
      {src ? <img src={src} alt="" className="size-full object-cover" /> : initials(name)}
    </span>
  );
}

/** The avatar of a user by their `photo_version`: the photo once it is read, else the initial. */
export function UserAvatar({
  user,
  ...avatar
}: {
  user: Pick<ChipUser, 'username' | 'shownName' | 'photo_version'>;
  size?: keyof typeof AVATAR_SIZES;
  className?: string;
}) {
  const src = useProfilePhoto(user.username, user.photo_version);
  return <Avatar name={user.shownName?.trim() || user.username} src={src} {...avatar} />;
}

/**
 * C-USER-CHIP: avatar and name, a link to the cinema. S in lists, M in rows, L in headers; with
 * the blue tick (read "Verified"), a role badge or a match percent.
 */
export function UserChip({
  user,
  size = 'm',
  showRole = false,
  match,
  subtitle,
  link = true,
  testId,
}: {
  user: ChipUser;
  size?: 's' | 'm' | 'l';
  showRole?: boolean;
  match?: number | null;
  subtitle?: string;
  link?: boolean;
  testId?: string;
}) {
  const name = (
    <span className="flex min-w-0 flex-col">
      <span className="flex min-w-0 items-center gap-1">
        <span
          className={cx(
            'truncate text-text-primary',
            size === 'l' ? 'type-display-s' : size === 'm' ? 'type-label-l' : 'type-label-m',
          )}
        >
          {user.shownName?.trim() || `@${user.username}`}
        </span>
        {user.verified && (
          <BlueTick size={size === 'l' ? 22 : 16} accountType={user.account_type} />
        )}
      </span>
      {subtitle && <span className="truncate type-body-m text-text-tertiary">{subtitle}</span>}
    </span>
  );
  const body = (
    <>
      <UserAvatar user={user} size={size} />
      {name}
    </>
  );
  return (
    <span data-testid={testId} className="inline-flex min-w-0 max-w-full items-center gap-3">
      {link ? (
        <UserLink
          username={user.username}
          className="flex min-h-11 min-w-0 items-center gap-3 rounded-s hover:[&_span.truncate]:underline"
        >
          {body}
        </UserLink>
      ) : (
        <span className="flex min-w-0 items-center gap-3">{body}</span>
      )}
      {showRole && user.role && user.role !== 'user' && (
        <StatusBadge kind={user.role === 'admin' ? 'admin' : 'moderator'} />
      )}
      {match ? <MatchBadge percent={match} /> : null}
    </span>
  );
}
