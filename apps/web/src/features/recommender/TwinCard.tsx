import type { Schemas } from '@solaris/api-types';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { Avatar, MatchBadge, Poster, UserName } from './parts.tsx';

type Twin = Schemas['TwinCard'];

/** How many shared favorites a card mentions. */
function sharedText(count: number): string {
  if (count === 0) return 'No shared favorites yet';
  return count === 1 ? '1 shared favorite' : `${count} shared favorites`;
}

/**
 * One twin on the list (W-TWINS-02.twins-desktop): avatar, name with the tick, match %, the
 * posters of the first shared favorites and the relation button (`action`). Selecting the card
 * opens the detail at `/twins/{id}`.
 */
export default function TwinCard({
  twin,
  selected,
  action,
}: {
  twin: Twin;
  selected: boolean;
  action?: ReactNode;
}) {
  return (
    <li
      className={`flex flex-col gap-3 rounded-lg bg-neutral-900 p-4 ${selected ? 'ring-2 ring-rose-500' : ''}`}
    >
      <div className="flex items-center gap-3">
        <Avatar user={twin.user} />
        <div className="flex min-w-0 flex-1 flex-col">
          <Link
            to={`/twins/${twin.user.id}`}
            data-testid="W-TWINS-02.twin"
            aria-current={selected ? 'true' : undefined}
            className="truncate hover:underline focus-visible:underline"
          >
            <UserName user={twin.user} />
          </Link>
          <span className="text-sm text-neutral-400">
            {sharedText(twin.shared_favorites_count)}
          </span>
        </div>
        <MatchBadge percent={twin.match_percent} />
      </div>
      {twin.shared_favorites.length > 0 && (
        <ul aria-label={`Shared favorites with ${twin.user.username}`} className="flex gap-2">
          {twin.shared_favorites.map((film) => (
            <li key={film.id}>
              <Poster film={film} />
            </li>
          ))}
        </ul>
      )}
      {action}
    </li>
  );
}
