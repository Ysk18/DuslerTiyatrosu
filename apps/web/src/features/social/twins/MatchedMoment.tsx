import { useCurrentUser } from '../../../api/session.ts';
import { paths } from '../../../app/paths.ts';
import { Avatar, ButtonLink, Dialog, UserAvatar } from '../../../design/index.ts';
import type { UserCard } from '../data.ts';

/**
 * W-TWINS-02.matched-desktop (copy.md TWINS): "You're matched with {name}", both avatars with
 * the match between them, Visit cinema and Message (the private conversation, FR-11.12).
 */
export function MatchedMoment({
  user,
  percent,
  messageTo,
  onClose,
}: {
  user: UserCard;
  percent: number | null;
  messageTo: string;
  onClose: () => void;
}) {
  const me = useCurrentUser();
  return (
    <Dialog
      title={`You're matched with ${user.username}`}
      testId="W-TWINS-02.matched"
      onClose={onClose}
      actions={
        <>
          <ButtonLink
            to={paths.cinema(user.username)}
            variant="secondary"
            icon="theaters"
            testId="W-TWINS-02.matched.visit"
          >
            Visit cinema
          </ButtonLink>
          <ButtonLink
            to={messageTo}
            variant="primary"
            icon="chat_bubble"
            testId="W-TWINS-02.matched.message"
          >
            Message
          </ButtonLink>
        </>
      }
    >
      {/* Above the title, as drawn: the two avatars overlap with the match between them. */}
      <div className="-order-1 flex flex-col items-center gap-3 pt-2">
        <span className="relative flex items-center" aria-hidden="true">
          <Avatar name={me?.username ?? '?'} size="l" className="ring-4 ring-surface-3" />
          <UserAvatar user={user} size="l" className="-ml-6 ring-4 ring-surface-3" />
          {percent !== null && (
            <span className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-warning-text bg-surface-0 px-2 py-0.5 type-mono-s text-text-primary">
              {percent}%
            </span>
          )}
        </span>
        <p className="type-mono-s tracking-widest text-warning-text uppercase">Double feature</p>
      </div>
      <p className="type-body-l text-text-secondary">
        You can message each other now, and you'll see what {user.username} shares with matches.
      </p>
    </Dialog>
  );
}
