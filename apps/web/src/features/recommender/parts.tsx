import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { linkClass } from '../../design/styles.ts';
import { posterUrl } from './posters.ts';

/** Where a user's cinema is (W-PROFILE-01, `/u/{username}`). */
function cinemaPath(user: Schemas['UserCard']): string {
  return `/u/${encodeURIComponent(user.username)}`;
}

/**
 * A user's avatar and name as one link to their cinema (UI-029): every person in Requests and
 * Matches leads to their cinema, as the screen map's "Goes to M-PROFILE-01" says.
 */
export function UserLink({ user }: { user: Schemas['UserCard'] }) {
  return (
    <Link
      to={cinemaPath(user)}
      className="flex min-w-0 items-center gap-3 rounded-lg hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
    >
      <Avatar user={user} />
      <UserName user={user} />
    </Link>
  );
}

/** "Visit cinema" for a user (the twin detail, W-TWINS-02). */
export function VisitCinema({ user }: { user: Schemas['UserCard'] }) {
  return (
    <Link to={cinemaPath(user)} className={`${linkClass} self-center text-sm`}>
      Visit cinema
    </Link>
  );
}

/** A user's name with the blue tick when verified (`C-USER-CHIP`, FR-03.4). */
export function UserName({ user }: { user: Schemas['UserCard'] }) {
  return (
    <span className="inline-flex items-center gap-1 font-semibold">
      {user.username}
      {user.verified && (
        <span
          role="img"
          aria-label="Verified"
          className="inline-flex size-4 items-center justify-center rounded-full bg-sky-500 text-[10px] text-white"
        >
          ✓
        </span>
      )}
    </span>
  );
}

/** The first letter of a username on a round background, as the design's avatars. */
export function Avatar({ user, size = 'md' }: { user: Schemas['UserCard']; size?: 'md' | 'lg' }) {
  const box = size === 'lg' ? 'size-16 text-2xl' : 'size-11 text-lg';
  return (
    <span
      aria-hidden="true"
      className={`${box} inline-flex shrink-0 items-center justify-center rounded-full bg-rose-900 font-bold text-rose-50 uppercase`}
    >
      {user.username.slice(0, 1)}
    </span>
  );
}

/** The match percent as a pill (`C-MATCH-BADGE`): "87 MATCH", read as "87 percent match". */
export function MatchBadge({ percent }: { percent: number }) {
  return (
    <span
      aria-label={`${percent} percent match`}
      className="rounded-full bg-rose-700 px-2.5 py-0.5 text-sm font-bold text-white"
    >
      {percent} <span className="text-xs font-semibold tracking-wide">MATCH</span>
    </span>
  );
}

/**
 * A film poster tile with its title as the image's text, linking to the film page (W-FILM-01,
 * UI-030). Never put it inside another link.
 */
export function Poster({ film, width = 'w-16' }: { film: Schemas['FilmCard']; width?: string }) {
  return (
    <Link
      to={`/film/${film.id}`}
      className="block rounded hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2"
    >
      <PosterImage film={film} width={width} />
    </Link>
  );
}

function PosterImage({ film, width }: { film: Schemas['FilmCard']; width: string }) {
  const url = posterUrl(film.poster_path);
  const label = film.release_year ? `${film.title} (${film.release_year})` : film.title;
  return url ? (
    <img
      src={url}
      alt={label}
      loading="lazy"
      className={`${width} aspect-[2/3] rounded object-cover`}
    />
  ) : (
    <span
      role="img"
      aria-label={label}
      className={`${width} flex aspect-[2/3] items-center justify-center rounded bg-neutral-800 p-1 text-center text-[10px] text-neutral-300`}
    >
      {film.title}
    </span>
  );
}
