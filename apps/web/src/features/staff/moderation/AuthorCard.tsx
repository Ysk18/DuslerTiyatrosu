import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { StatusBadge, UserAvatar, UserLink } from '../../../design/index.ts';
import { ROLE_LABELS } from '../adminData.ts';
import { userFacts } from '../moderationData.ts';
import { staffPaths } from '../staffPaths.ts';

type ModeratedUser = Schemas['ModeratedUser'];

const linkClass =
  'type-label-m text-accent-text underline underline-offset-4 pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center';

/**
 * A user as the moderation tools show them (BG-STAFF-04, BG-STAFF-07): photo, display name over
 * @username, role, member since and the decisions about them. Without the card (the contract
 * placeholder, or an account deleted meanwhile) only the name is shown. Staff get no privacy
 * bypass (decision 7): with no display name from the server, the username leads.
 */
export function AuthorCard({
  user,
  name,
  userId,
  earlier,
  isAdmin,
  historyLink,
  testId,
}: {
  user: ModeratedUser | null;
  /** The name to show without a card: the username or the kept name of a deleted account. */
  name: string;
  /** `null`: the account was deleted. */
  userId: string | null;
  earlier: boolean;
  isAdmin: boolean;
  /** Show "Moderation history" (not on the history page itself). */
  historyLink: boolean;
  testId: string;
}) {
  const username = user?.username || name;
  const display = user?.display_name ?? null;
  const shown = display ?? (userId ? `@${username}` : username);
  return (
    <div data-testid={testId} className="flex items-start gap-3 rounded-m bg-surface-2 p-3">
      <UserAvatar
        user={{ username, shownName: display, photo_version: user?.photo_version }}
        size="m"
      />
      <div className="flex min-w-0 flex-col gap-1">
        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
          {/* The API hides a suspended person's cinema from staff too: no link (WST-018). */}
          {userId && !user?.suspended_now ? (
            <UserLink
              username={username}
              className="type-label-l [overflow-wrap:anywhere] text-text-primary hover:underline pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center"
            >
              {shown}
            </UserLink>
          ) : (
            <p className="type-label-l [overflow-wrap:anywhere] text-text-primary">{shown}</p>
          )}
          {display && (
            <span className="type-body-m [overflow-wrap:anywhere] text-text-secondary">
              @{username}
            </span>
          )}
          {user && <StatusBadge kind={user.role} text={ROLE_LABELS[user.role]} />}
        </div>
        {user && <p className="type-body-m text-text-secondary">{userFacts(user, earlier)}</p>}
        {userId ? (
          (historyLink || isAdmin) && (
            <div className="flex flex-wrap gap-x-4 gap-y-1">
              {historyLink && (
                <Link to={staffPaths.userHistory(userId)} className={linkClass}>
                  Moderation history
                </Link>
              )}
              {isAdmin && (
                <Link to={staffPaths.user(userId)} className={linkClass}>
                  Admin user page
                </Link>
              )}
            </div>
          )
        ) : (
          <p className="type-body-m text-text-secondary">The author deleted their account.</p>
        )}
      </div>
    </div>
  );
}
