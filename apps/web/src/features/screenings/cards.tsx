import { type ReactNode, useId, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import {
  Button,
  ButtonLink,
  countdownWords,
  cx,
  FilmLink,
  Icon,
  tmdbImage,
  useToast,
} from '../../design/index.ts';
import {
  eventCancelText,
  type FilmEvent,
  goingNames,
  hasStarted,
  isPast,
  messageOf,
  type Night,
  nightCancelText,
  nightName,
  useMe,
  useNow,
  votePath,
  votingOpen,
  winnerWords,
} from './data.ts';
import { clock, count, eyebrowDate, fullDayTime, timeLeft } from './format.ts';
import {
  AvatarStack,
  CancelNote,
  FilmPoster,
  FormError,
  MonoLine,
  PosterFill,
  PreviousStart,
  StatusPill,
} from './parts.tsx';

// C-NIGHT-CARD and C-EVENT-CARD as the frames draw them (W-NIGHT-01, W-EVENT-03), filled from
// the API DTOs: the plans page, the night and event pages and, through RoomPlanCard, the room
// timeline (chat) show these. They stay here because they load and act through the screenings
// API; src/design keeps the poster-and-text rows (NightCard, EventCard) for other places.

/**
 * C-NIGHT-CARD as W-NIGHT-01 draws it: the state badge (voting open, voting closed, tonight's
 * film, now playing, ended, cancelled, time changed), the mono date line, the title (the winner
 * once chosen, a link to the film), avatars with "7 going · 6 of 7 voted · 8 films", the
 * countdown, and the actions for my part (Vote, Join, or Join disabled with its reason). Ended
 * and cancelled nights collapse to a compact card. Join runs here; `onChanged` reloads.
 */
export function NightTimelineCard({
  night,
  testId,
  onChanged,
  showDetails = true,
  headingLevel = 3,
  actionsId = testId,
  extraActions,
  inRoom = false,
}: {
  night: Night;
  testId: string;
  onChanged: () => void;
  /** The Details button (not on the night's own page). */
  showDetails?: boolean;
  headingLevel?: 2 | 3;
  /** The prefix of the actions' test ids (the night page's own: `W-NIGHT-04.join`). */
  actionsId?: string;
  /** More buttons after mine (the night page's Leave). */
  extraActions?: ReactNode;
  /** Shown in its room's timeline: a live night does not offer to open the room (RR-062). */
  inRoom?: boolean;
}) {
  const now = useNow(15_000);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const open = votingOpen(night, now);
  const closed = night.state === 'awaiting_pick' || (night.state === 'voting' && !open);
  const compact = night.state === 'ended' || night.state === 'cancelled';
  const live = night.state === 'live';
  const winner = night.winner ?? null;
  const decided = winner !== null && ['scheduled', 'live', 'ended'].includes(night.state);
  const title = decided && winner ? winner.title : nightName(night);
  const nightUrl = paths.night(night.id);
  const backdrop = tmdbImage(winner?.poster_path, 'w500');
  const Heading = headingLevel === 2 ? 'h2' : 'h3';

  async function join() {
    setBusy(true);
    setError(null);
    try {
      await api(`/api/movie-nights/${encodeURIComponent(night.id)}/participation`, {
        method: 'PUT',
      });
      onChanged();
    } catch (failure) {
      setError(messageOf(failure));
    } finally {
      setBusy(false);
    }
  }

  const going = `${night.participant_count} going`;
  const facts =
    night.state === 'voting'
      ? [
          going,
          `${night.finished_voters} of ${night.participant_count} voted`,
          count(night.candidates.length, 'film'),
        ]
      : night.state === 'awaiting_pick'
        ? [going, 'picking the film…']
        : night.state === 'live' && night.ends_at
          ? [`Live until ${clock(night.ends_at)}`, 'chat in the room']
          : night.state === 'ended'
            ? [eyebrowDate(night.starts_at, false), `${night.participant_count} watched`]
            : night.state === 'cancelled'
              ? // The night's own page says it in its banner (WSO-038).
                showDetails
                ? [nightCancelText(night)]
                : []
              : // "7 going · 5 yes votes" once the server says how it won (BG-SCR-04).
                [going, winnerWords(night)?.card ?? null].filter((fact) => fact !== null);

  const countdownTo =
    night.state === 'voting' && open
      ? { to: night.voting_deadline, prefix: 'Voting closes in' }
      : night.state === 'scheduled'
        ? { to: night.starts_at, prefix: 'Starts in' }
        : night.state === 'live' && night.ends_at
          ? { to: night.ends_at, prefix: null }
          : null;
  const left = countdownTo ? timeLeft(countdownTo.to, now) : null;
  const toldAbove = night.state === 'cancelled' && !showDetails;

  return (
    <article
      data-testid={testId}
      aria-label={`${title}, Movie Night, ${stateWords(night, open)}`}
      className={cx(
        'w-full overflow-hidden rounded-ticket border bg-surface-1',
        showDetails && (inRoom ? 'max-w-140' : 'max-w-110'),
        live ? 'border-accent-fill' : 'border-outline-subtle',
      )}
    >
      <div
        className={cx(
          'relative flex flex-col justify-end gap-1.5 overflow-hidden px-4 pb-3',
          compact ? 'min-h-28 pt-6' : 'min-h-42 pt-10',
        )}
      >
        <span
          aria-hidden="true"
          className={cx(
            'absolute inset-0',
            !backdrop && 'bg-linear-to-b from-accent-container to-surface-1',
            compact && 'opacity-70',
          )}
        >
          {backdrop && <PosterFill src={backdrop} />}
        </span>
        <span aria-hidden="true" className="absolute inset-0 bg-(image:--gradient-scrim-poster)" />
        <div className="relative flex flex-wrap items-center gap-2">
          <NightPill night={night} open={open} closed={closed} />
          {night.time_changed && !compact && (
            <StatusPill tone="changed" icon="update" testId={`${testId}.time-changed`}>
              TIME CHANGED
            </StatusPill>
          )}
        </div>
        <MonoLine className="relative">
          MOVIE NIGHT · {eyebrowDate(night.starts_at, night.state !== 'ended')}
        </MonoLine>
        <Heading
          className={cx(
            'relative text-text-primary [overflow-wrap:anywhere]',
            compact ? 'type-display-s' : 'type-display-m laptop:type-display-l',
            night.state === 'cancelled' && 'text-text-secondary line-through',
            night.state === 'ended' && 'text-text-secondary',
          )}
        >
          {decided && winner ? (
            <FilmLink id={winner.id} className="hover:underline">
              {title}
            </FilmLink>
          ) : (
            <Link to={nightUrl} className="hover:underline">
              {title}
            </Link>
          )}
        </Heading>
        {night.time_changed && !compact && (
          <PreviousStart
            item={night}
            kind="night"
            testId={`${testId}.was`}
            className="relative text-text-primary"
          />
        )}
      </div>
      <div className={cx('flex flex-col gap-3 px-4 pt-3 pb-4', toldAbove && 'hidden')}>
        <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
          <p className="flex min-w-0 items-center gap-2 type-body-m text-text-secondary">
            <AvatarStack users={night.participants} />
            <span className="min-w-0" data-testid={`${testId}.facts`}>
              {facts.join(' · ')}
            </span>
          </p>
          {countdownTo && left && (
            <span
              role="timer"
              aria-label={
                countdownTo.prefix
                  ? `${countdownTo.prefix} ${countdownWords(new Date(countdownTo.to).getTime() - now)}`
                  : `${countdownWords(new Date(countdownTo.to).getTime() - now)} left`
              }
              data-testid={`${testId}.countdown`}
              className="type-mono-s font-semibold text-warning-text normal-case"
            >
              {countdownTo.prefix ? `${countdownTo.prefix} ${left}` : `${left} left`}
            </span>
          )}
        </div>
        {night.state === 'cancelled' && !toldAbove && (
          <CancelNote item={night} testId={`${testId}.cancel-note`} />
        )}
        {!compact && (
          <NightActions
            night={night}
            testId={actionsId}
            extra={extraActions}
            open={open}
            closed={closed}
            busy={busy}
            showDetails={showDetails}
            inRoom={inRoom}
            onJoin={() => void join()}
          />
        )}
        {!compact && night.state === 'voting' && open && !night.me.participant && (
          <p className="type-body-m text-text-tertiary">
            Joining refreshes the suggestions nobody has voted on.
          </p>
        )}
        <FormError message={error} testId={`${testId}.error`} />
      </div>
    </article>
  );
}

function NightPill({ night, open, closed }: { night: Night; open: boolean; closed: boolean }) {
  if (night.state === 'cancelled') {
    return (
      <StatusPill tone="quiet" icon="event_busy">
        CANCELLED
      </StatusPill>
    );
  }
  if (night.state === 'ended') {
    return (
      <StatusPill tone="quiet" icon="check_circle">
        ENDED
      </StatusPill>
    );
  }
  if (night.state === 'live') {
    return (
      <StatusPill tone="live" icon="play_circle">
        NOW PLAYING
      </StatusPill>
    );
  }
  if (night.state === 'scheduled') {
    return (
      <StatusPill tone="vote" icon="trophy">
        TONIGHT&apos;S FILM
      </StatusPill>
    );
  }
  if (closed || !open) {
    return (
      <StatusPill tone="quiet" icon="lock_clock">
        VOTING CLOSED
      </StatusPill>
    );
  }
  return (
    <StatusPill tone="vote" icon="how_to_vote">
      VOTING OPEN
    </StatusPill>
  );
}

function stateWords(night: Night, open: boolean): string {
  switch (night.state) {
    case 'voting':
      return open ? 'voting open' : 'voting closed';
    case 'awaiting_pick':
      return 'voting closed, the film is being picked';
    case 'scheduled':
      return "tonight's film chosen";
    case 'live':
      return 'now playing';
    case 'ended':
      return 'ended';
    case 'cancelled':
      return 'cancelled';
  }
}

function NightActions({
  night,
  testId,
  open,
  closed,
  busy,
  showDetails,
  onJoin,
  extra,
  inRoom,
}: {
  night: Night;
  testId: string;
  extra?: ReactNode;
  open: boolean;
  closed: boolean;
  busy: boolean;
  showDetails: boolean;
  inRoom: boolean;
  onJoin: () => void;
}) {
  const nightUrl = paths.night(night.id);
  const details = showDetails ? (
    <ButtonLink to={nightUrl} variant="secondary" testId={`${testId}.details`}>
      Details
    </ButtonLink>
  ) : null;
  let primary = null;
  if (night.state === 'voting' && open) {
    primary = night.me.participant ? (
      <ButtonLink
        to={votePath(nightUrl)}
        variant="primary"
        icon="how_to_vote"
        testId={`${testId}.vote`}
      >
        Vote
      </ButtonLink>
    ) : (
      <Button
        variant="primary"
        icon="add"
        loading={busy}
        loadingLabel="Joining"
        testId={`${testId}.join`}
        onClick={onJoin}
      >
        Join
      </Button>
    );
  } else if ((closed || night.state === 'scheduled') && !night.me.participant) {
    primary = (
      <Button variant="secondary" disabledReason="Voting has closed." testId={`${testId}.join`}>
        Join
      </Button>
    );
  } else if (night.state === 'scheduled') {
    primary = (
      <ButtonLink
        to={`${nightUrl}#where-to-watch`}
        variant="secondary"
        icon="live_tv"
        testId={`${testId}.where-to-watch`}
      >
        Where to watch
      </ButtonLink>
    );
  } else if (night.state === 'live' && !inRoom) {
    primary = (
      <ButtonLink
        to={paths.room(night.room)}
        variant="primary"
        icon="forum"
        testId={`${testId}.room`}
      >
        Open the room chat
      </ButtonLink>
    );
  }
  if (!primary && !details && !extra) return null;
  return (
    <div className="flex flex-wrap items-start gap-2">
      {primary}
      {extra}
      {details}
    </div>
  );
}

/**
 * C-EVENT-CARD as W-EVENT-03 draws it: the film's poster down the side, FILM EVENT and my
 * state (you're going, ticket, changed, started, past, cancelled), the film title (a link), the
 * date and venue, who is going, and my actions: Going, then "I have a ticket" (a toggle that
 * puts the ticket card on Home) and Leave, or Open ticket page. `hero` is the event page's
 * own card: it always offers Leave while I am going.
 */
export function EventTimelineCard({
  event,
  testId,
  onChanged,
  hero = false,
  headingLevel = 3,
  actionsId = testId,
}: {
  event: FilmEvent;
  testId: string;
  onChanged: () => void;
  hero?: boolean;
  headingLevel?: 2 | 3;
  /** The prefix of the actions' test ids (the event page's own: `W-EVENT-02.going`). */
  actionsId?: string;
}) {
  const me = useMe();
  const now = useNow(30_000);
  const toast = useToast();
  const [busy, setBusy] = useState<null | 'going' | 'leave' | 'ticket'>(null);
  const [error, setError] = useState<string | null>(null);
  const cancelled = Boolean(event.cancelled);
  const past = !cancelled && isPast(event, now);
  const started = !cancelled && !past && hasStarted(event, now);
  const open = !cancelled && !past && !started;
  const { going, has_ticket: ticket } = event.me;
  const Heading = headingLevel === 2 ? 'h2' : 'h3';
  const base = `/api/film-events/${encodeURIComponent(event.id)}`;

  async function act(kind: 'going' | 'leave' | 'ticket') {
    setBusy(kind);
    setError(null);
    try {
      if (kind === 'going') await api(`${base}/participation`, { method: 'PUT' });
      if (kind === 'leave') await api(`${base}/participation`, { method: 'DELETE' });
      if (kind === 'ticket') {
        await api(`${base}/ticket`, { method: ticket ? 'DELETE' : 'PUT' });
        toast.show({
          message: ticket ? 'Ticket card removed from Home' : 'Ticket card added to Home',
          tone: 'success',
        });
      }
      onChanged();
    } catch (failure) {
      setError(messageOf(failure));
    } finally {
      setBusy(null);
    }
  }

  const startedId = useId();
  // The event's own page says who cancelled it, and why, in its banner (WSO-038).
  const toldAbove = cancelled && hero;
  const goingLine = cancelled
    ? eventCancelText(event)
    : past
      ? `${event.going_count} went`
      : ticket && !started
        ? `${event.going_count} going · ticket card on your Home`
        : [
            `${event.going_count} going`,
            goingNames(event.going, event.going_count, me, going) || null,
          ]
            .filter(Boolean)
            .join(' · ');

  return (
    <article
      data-testid={testId}
      aria-label={`${event.film.title}, Film Event, ${eventWords(event, { cancelled, past, started })}`}
      className={cx(
        'flex w-full overflow-hidden rounded-ticket border bg-surface-1',
        !hero && 'max-w-110',
        ticket && open ? 'border-accent-fill/60' : 'border-outline-subtle',
      )}
    >
      <FilmPoster
        film={event.film}
        size="w342"
        className={cx(
          'w-21 self-stretch',
          hero && 'tablet:w-24',
          (cancelled || past) && 'opacity-60',
        )}
      />
      <div className="flex min-w-0 flex-1 flex-col gap-1.5 p-3.5">
        <div className="flex flex-wrap items-center gap-2">
          <MonoLine>FILM EVENT</MonoLine>
          <EventPill
            event={event}
            cancelled={cancelled}
            past={past}
            started={started}
            testId={`${testId}.state`}
          />
        </div>
        <Heading
          className={cx(
            'type-display-s tablet:type-display-m [overflow-wrap:anywhere]',
            cancelled
              ? 'text-text-secondary line-through'
              : past
                ? 'text-text-secondary'
                : 'text-text-primary',
          )}
        >
          <FilmLink id={event.film.id} className="inline-block py-1 hover:underline">
            {event.film.title}
          </FilmLink>
        </Heading>
        <p className="flex items-center gap-2 type-body-m text-text-primary">
          <Icon name="calendar_month" size={18} className="text-text-secondary" />
          <time dateTime={event.starts_at}>{fullDayTime(event.starts_at)}</time>
        </p>
        {event.changed && !cancelled && !past && (
          <PreviousStart item={event} kind="event" testId={`${testId}.was`} className="pl-6.5" />
        )}
        <p className="flex items-start gap-2 type-body-m text-text-primary">
          <Icon name="location_on" size={18} className="mt-0.5 text-text-secondary" />
          <span className="min-w-0 [overflow-wrap:anywhere]">
            {event.venue_name}
            {hero && (
              <span className="block type-body-m text-text-tertiary">{event.venue_address}</span>
            )}
          </span>
        </p>
        {started && (
          <p
            id={startedId}
            className="type-body-m text-text-secondary"
            data-testid={`${testId}.started`}
          >
            This event has started.
          </p>
        )}
        {!toldAbove && (
          <p className="type-label-m text-text-tertiary" data-testid={`${testId}.going-line`}>
            {goingLine}
          </p>
        )}
        {cancelled && !toldAbove && <CancelNote item={event} testId={`${testId}.cancel-note`} />}
        <div className="mt-1 flex flex-wrap items-start gap-2">
          {open && !going && (
            <Button
              variant="primary"
              size="s"
              loading={busy === 'going'}
              loadingLabel="Going"
              testId={`${actionsId}.going`}
              onClick={() => void act('going')}
            >
              I'm going
            </Button>
          )}
          {open && going && (
            <Button
              // Marked: the green of "You're going" instead of a button's own colours (WSO-035).
              variant={ticket ? 'ghost' : 'secondary'}
              size="s"
              icon={ticket ? 'check_box' : 'confirmation_number'}
              iconFilled={ticket}
              aria-pressed={ticket}
              loading={busy === 'ticket'}
              testId={`${actionsId}.ticket`}
              className={cx(
                ticket &&
                  'border border-success-text bg-success-container text-success-text hover:bg-success-container! hover:brightness-110',
              )}
              onClick={() => void act('ticket')}
            >
              I have a ticket
            </Button>
          )}
          {open && going && ticket && event.ticket_url && (
            <a
              href={event.ticket_url}
              target="_blank"
              rel="noopener noreferrer"
              data-testid={`${testId}.open-ticket`}
              className="inline-flex h-10 shrink-0 items-center gap-2 rounded-m border border-outline-subtle bg-surface-2 px-4 type-label-l whitespace-nowrap text-text-primary hover:bg-surface-3"
            >
              <Icon name="open_in_new" size={20} />
              Open ticket page
            </a>
          )}
          {open && going && (!ticket || hero) && (
            <Button
              variant="secondary"
              size="s"
              loading={busy === 'leave'}
              testId={`${actionsId}.not-going`}
              onClick={() => void act('leave')}
            >
              Leave
            </Button>
          )}
          {started && !going && (
            <Button
              variant="secondary"
              size="s"
              // Its reason is the line above (WSO-036).
              aria-disabled
              aria-describedby={startedId}
              testId={`${actionsId}.going`}
            >
              I'm going
            </Button>
          )}
          {!hero && (
            <ButtonLink
              to={paths.event(event.id)}
              variant="secondary"
              size="s"
              testId={`${testId}.details`}
            >
              Details
            </ButtonLink>
          )}
        </div>
        <FormError message={error} testId={`${testId}.error`} />
      </div>
    </article>
  );
}

function EventPill({
  event,
  cancelled,
  past,
  started,
  testId,
}: {
  event: FilmEvent;
  cancelled: boolean;
  past: boolean;
  started: boolean;
  testId: string;
}) {
  if (cancelled) {
    return (
      <StatusPill tone="quiet" icon="event_busy" testId={testId}>
        CANCELLED
      </StatusPill>
    );
  }
  if (past) {
    return (
      <StatusPill tone="quiet" icon="history" testId={testId}>
        PAST
      </StatusPill>
    );
  }
  if (started) {
    return (
      <StatusPill tone="quiet" icon="play_circle" testId={testId}>
        STARTED
      </StatusPill>
    );
  }
  return (
    <>
      {event.me.has_ticket ? (
        <StatusPill tone="ticket" icon="confirmation_number" testId={testId}>
          TICKET
        </StatusPill>
      ) : event.me.going ? (
        <StatusPill tone="going" icon="check_circle" testId={testId}>
          YOU&apos;RE GOING
        </StatusPill>
      ) : null}
      {event.changed && (
        <StatusPill tone="changed" icon="update" testId={`${testId}-changed`}>
          CHANGED
        </StatusPill>
      )}
    </>
  );
}

function eventWords(
  event: FilmEvent,
  { cancelled, past, started }: { cancelled: boolean; past: boolean; started: boolean },
): string {
  if (cancelled) return 'cancelled';
  if (past) return 'past';
  if (started) return 'started';
  return [
    event.me.has_ticket ? 'you have a ticket' : event.me.going ? "you're going" : 'upcoming',
    event.changed ? 'changed' : null,
  ]
    .filter(Boolean)
    .join(', ');
}
