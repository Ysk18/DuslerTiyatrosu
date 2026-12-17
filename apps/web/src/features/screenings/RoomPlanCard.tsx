import { Link } from 'react-router';
import type { Schemas } from '@solaris/api-types';
import { paths } from '../../app/paths.ts';
import { Icon } from '../../design/index.ts';
import { EventTimelineCard, NightTimelineCard } from './cards.tsx';
import {
  eventPath,
  type FilmEvent,
  type Night,
  nightPath,
  useLiveReload,
  useLoad,
} from './data.ts';

/**
 * A Movie Night or Film Event in a room's timeline (W-CHAT-07): the night's own card
 * (W-NIGHT-01) or the event's (W-EVENT-03), read from the API and read again when the room says
 * it changed. Until it is read, or when it cannot be (gone, hidden, offline), a plain card opens
 * the night or the event, whose page says why. The room's chat imports only this from
 * screenings.
 *
 * Test ids: `W-NIGHT-01.card-<id>` / `W-EVENT-03.card-<id>`, as on the plans page.
 */
export function RoomPlanCard({ card }: { card: Schemas['RoomCard'] }) {
  const night = card.type === 'movie_night';
  const testId = night ? `W-NIGHT-01.card-${card.id}` : `W-EVENT-03.card-${card.id}`;
  const [nightLoad, reloadNight] = useLoad<Night>(night ? nightPath(card.id) : null);
  const [eventLoad, reloadEvent] = useLoad<FilmEvent>(night ? null : eventPath(card.id));
  useLiveReload('screenings.night_updated', night ? card.id : null, reloadNight);
  useLiveReload('screenings.event_updated', night ? null : card.id, reloadEvent);

  if (night && nightLoad.kind === 'ready') {
    return (
      <div className="mx-auto flex w-full max-w-112">
        <NightTimelineCard night={nightLoad.data} testId={testId} onChanged={reloadNight} inRoom />
      </div>
    );
  }
  if (!night && eventLoad.kind === 'ready') {
    return (
      <div className="mx-auto flex w-full max-w-112">
        <EventTimelineCard event={eventLoad.data} testId={testId} onChanged={reloadEvent} />
      </div>
    );
  }
  return (
    <Link
      to={night ? paths.night(card.id) : paths.event(card.id)}
      data-testid={testId}
      className="mx-auto flex w-full max-w-112 items-center gap-3 rounded-l border border-dashed border-outline-strong px-4 py-3 hover:bg-surface-1"
    >
      <Icon name={night ? 'movie' : 'local_activity'} size={24} className="text-warning-text" />
      <span className="flex min-w-0 flex-col">
        <span className="type-mono-s text-text-secondary uppercase">
          {night ? 'Movie Night' : 'Film Event'}
        </span>
        <span className="type-label-l text-text-primary">
          {night ? 'Open the Movie Night' : 'Open the event'}
        </span>
      </span>
      <Icon name="chevron_right" size={20} className="ml-auto text-text-tertiary" />
    </Link>
  );
}
