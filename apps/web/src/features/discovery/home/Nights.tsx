import type { Schemas } from '@solaris/api-types';
import { Link } from 'react-router';
import { paths } from '../../../app/paths.ts';
import { ButtonLink, cx, Icon, tmdbImage } from '../../../design/index.ts';
import { clock, dayLabel, dayWithin, until } from './time.ts';

type Night = Schemas['MovieNight'];

export function NightRow({ night, room, now }: { night: Night; room: string; now: Date }) {
  const start = new Date(night.starts_at);
  const deadline = new Date(night.voting_deadline);
  const title = night.title ?? night.winner?.title ?? 'Movie Night';
  const poster = tmdbImage(night.winner?.poster_path, 'w92');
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

  return (
    <li
      className={cx(
        'flex items-center gap-3 rounded-l border bg-surface-1 p-3 tablet:gap-4',
        live ? 'border-accent-text' : 'border-outline-subtle',
      )}
    >
      <span className="block w-11 shrink-0 overflow-hidden rounded-xs bg-surface-2">
        {poster ? (
          <img src={poster} alt="" className="aspect-poster w-full object-cover" />
        ) : (
          <span className="grid aspect-poster w-full place-items-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_6px,var(--color-surface-3)_6px_12px)] text-text-tertiary">
            <Icon name="movie" size={16} />
          </span>
        )}
      </span>
      <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
        <span
          className={cx(
            'inline-flex max-w-full items-center gap-1 rounded-xs px-1.5 py-0.5 type-mono-s',
            badge.tone,
          )}
        >
          <Icon name={badge.icon} size={14} />
          <span className="min-w-0">{badge.text}</span>
        </span>
        <Link
          to={paths.night(night.id)}
          className="max-w-full type-title-m text-text-primary hover:underline [overflow-wrap:anywhere]"
        >
          {title}
        </Link>
        <p className="type-body-m text-text-secondary">{subtitle}</p>
      </div>
      {action && (
        <ButtonLink to={action.to} variant="primary" size="s" className="shrink-0">
          {action.label}
        </ButtonLink>
      )}
    </li>
  );
}
