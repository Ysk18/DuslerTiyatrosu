import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { paths } from '../../../app/paths.ts';
import { ButtonLink, cx, Icon, tmdbImage } from '../../../design/index.ts';
import { clock, dayLabel, dayWithin, until } from './time.ts';

type Night = Schemas['MovieNight'];

/** So many candidates show their posters while a night has no film yet. */
const FANNED = 3;

/**
 * One open night on Home. While nothing is chosen it shows the posters of its first candidates,
 * then the winner's. `stacked` (the rail, phones) puts the action under the words.
 */
export function NightRow({
  night,
  room,
  now,
  stacked = false,
}: {
  night: Night;
  room: string;
  now: Date;
  stacked?: boolean;
}) {
  const start = new Date(night.starts_at);
  const deadline = new Date(night.voting_deadline);
  const title = night.title ?? night.winner?.title ?? 'Movie Night';
  const films = night.winner ? [night.winner] : night.candidates.map((candidate) => candidate.film);
  const posters = films
    .flatMap((film) => tmdbImage(film.poster_path, 'w154') ?? [])
    .slice(0, FANNED);
  const live = night.state === 'live';

  let badge: { icon: string; text: string; tone: string };
  let subtitle: string;
  let action: { label: string; to: string } | null = null;
  switch (night.state) {
    case 'voting':
      badge = {
        icon: 'how_to_vote',
        text: `Vote now · Closes ${dayWithin(deadline, now)} ${clock(deadline)}`,
        tone: 'bg-warning-text text-surface-0',
      };
      subtitle = `${room} · ${night.finished_voters} of ${night.participant_count} voted`;
      action = { label: 'Vote', to: paths.night(night.id) };
      break;
    case 'live': {
      badge = {
        icon: 'play_circle',
        text: 'Now playing',
        tone: 'bg-accent-fill text-accent-on-fill',
      };
      const ends = night.ends_at ? new Date(night.ends_at) : null;
      subtitle = ends ? `${room} · ${until(ends, now)} left` : room;
      action = { label: 'Join chat', to: paths.room(night.room) };
      break;
    }
    case 'awaiting_pick':
      badge = {
        icon: 'hourglass_top',
        text: 'Waiting for the pick',
        tone: 'bg-surface-3 text-text-primary',
      };
      subtitle = `${room} · ${dayLabel(start)} ${clock(start)}`;
      if (night.me.can_pick) action = { label: 'Pick the film', to: paths.night(night.id) };
      break;
    default:
      badge = {
        icon: 'emoji_events',
        text: `Result · Starts in ${until(start, now)}`,
        tone: 'bg-surface-3 text-warning-text',
      };
      subtitle = `${room} · ${dayWithin(start, now)} ${clock(start)}`;
  }

  const tag = (
    <span
      className={cx(
        'inline-flex max-w-full items-center gap-1 rounded-xs px-1.5 py-0.5 type-mono-s',
        badge.tone,
      )}
    >
      <Icon name={badge.icon} size={14} />
      <span className="min-w-0">{badge.text}</span>
    </span>
  );
  return (
    <li
      className={cx(
        'flex rounded-l border bg-surface-1 p-3',
        stacked ? 'flex-col gap-3' : 'items-center gap-4',
        live ? 'border-accent-text' : 'border-outline-subtle',
      )}
    >
      {/* On its own line in the narrow card, where it would break in two beside the posters. */}
      {stacked && <div className="flex">{tag}</div>}
      <div className="flex min-w-0 flex-1 items-center gap-3">
        <Posters urls={posters} />
        <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
          {!stacked && tag}
          <Link
            to={paths.night(night.id)}
            className="max-w-full type-title-m text-text-primary hover:underline [overflow-wrap:anywhere]"
          >
            {title}
          </Link>
          <p className="type-body-m text-text-secondary">{subtitle}</p>
        </div>
      </div>
      {action && (
        <ButtonLink
          to={action.to}
          variant="primary"
          size="s"
          fullWidth={stacked}
          className="shrink-0"
        >
          {action.label}
        </ButtonLink>
      )}
    </li>
  );
}

/** The film's poster, or those of the films in the vote, each partly over the next. */
function Posters({ urls }: { urls: string[] }) {
  if (urls.length === 0) {
    return (
      <span className="grid aspect-poster w-13 shrink-0 place-items-center rounded-xs bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_6px,var(--color-surface-3)_6px_12px)] text-text-tertiary">
        <Icon name="movie" size={16} />
      </span>
    );
  }
  return (
    <span className="flex shrink-0 -space-x-6">
      {urls.map((url, index) => (
        <img
          key={url}
          src={url}
          alt=""
          style={{ zIndex: urls.length - index }}
          className="relative aspect-poster w-13 rounded-xs bg-surface-2 object-cover ring-2 ring-surface-1"
        />
      ))}
    </span>
  );
}
