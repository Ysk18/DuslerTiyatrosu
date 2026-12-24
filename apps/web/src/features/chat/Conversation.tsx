import {
  Avatar,
  BlueTick,
  Button,
  ButtonLink,
  FilmLink,
  MatchBadge,
  tmdbImage,
  UserLink,
} from '../../design/index.ts';
import { paths } from '../../app/paths.ts';
import { type ChatUser, photoOf, shortDate } from './data.ts';
import type { ConversationInfo } from './useConversation.ts';
import { DangerButton, MuteSwitch, PaneHeader } from './parts.tsx';

/** W-CHAT-06's right pane: the other person's cinema in short, Visit cinema, Report, Block. */
export function ConversationPane({
  roomId,
  muted,
  onMuted,
  conversation,
  user,
  onReport,
  onBlock,
  onClose,
}: {
  roomId: string;
  muted: boolean;
  onMuted: (muted: boolean) => void;
  conversation: ConversationInfo;
  user: ChatUser | null;
  onReport: () => void;
  onBlock: () => void;
  onClose: () => void;
}) {
  if (!user) return null;
  const { twin, matchedAt } = conversation;
  const favorites = twin?.shared_favorites.slice(0, 4) ?? [];
  return (
    <div data-testid="W-CHAT-06.cinema" className="flex flex-col">
      <PaneHeader title="Cinema" onClose={onClose} />
      <div className="flex flex-col items-center gap-2 px-5 pt-6 pb-4 text-center">
        <UserLink
          username={user.username}
          aria-hidden="true"
          tabIndex={-1}
          className="rounded-full ring-2 ring-accent-fill ring-offset-4 ring-offset-surface-1"
        >
          <Avatar name={user.username} src={photoOf(user)} size="l" />
        </UserLink>
        <p className="mt-2 flex max-w-full items-center gap-1.5 type-display-s">
          <span className="min-w-0 truncate">{user.username}</span>
          {user.verified && <BlueTick size={16} />}
        </p>
        <p className="type-body-m text-text-secondary">
          @{user.username}
          {matchedAt ? ` · Matched ${shortDate(matchedAt)}` : ''}
        </p>
        {twin && (
          <div className="mt-1">
            <MatchBadge percent={twin.match_percent} />
          </div>
        )}
      </div>
      {favorites.length > 0 && (
        <section className="flex flex-col gap-2 px-5 pb-4">
          <h3 className="type-mono-s text-text-tertiary uppercase">Shared favorites</h3>
          <ul className="grid grid-cols-4 gap-1.5">
            {favorites.map((film) => (
              <li key={film.id}>
                <FilmLink
                  id={film.id}
                  aria-label={film.title}
                  className="block overflow-hidden rounded-poster bg-surface-3"
                >
                  {film.poster_path ? (
                    <img
                      src={tmdbImage(film.poster_path, 'w185') ?? undefined}
                      alt=""
                      className="aspect-poster w-full object-cover"
                    />
                  ) : (
                    <span className="grid aspect-poster place-items-center p-1 text-center type-label-m">
                      {film.title}
                    </span>
                  )}
                </FilmLink>
              </li>
            ))}
          </ul>
        </section>
      )}
      <div className="flex flex-col gap-2 px-5 pb-6">
        <ButtonLink to={paths.cinema(user.username)} icon="theaters" fullWidth>
          Visit cinema
        </ButtonLink>
        <hr className="my-2 border-surface-3" />
        <MuteSwitch roomId={roomId} muted={muted} onChanged={onMuted} testId="W-CHAT-06.mute" />
        <hr className="my-2 border-surface-3" />
        <Button variant="ghost" icon="flag" onClick={onReport} className="justify-start px-2">
          Report @{user.username}
        </Button>
        <DangerButton icon="block" onClick={onBlock} className="px-2">
          Block @{user.username}
        </DangerButton>
      </div>
    </div>
  );
}
