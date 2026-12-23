import { useCallback, useEffect, useMemo, useState } from 'react';
import { useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import { Button, ButtonLink, ErrorState, Icon, NotFound, Skeleton } from '../../design/index.ts';
import { EventTimelineCard, NightTimelineCard } from './cards.tsx';
import {
  type FilmEvent,
  messageOf,
  type Night,
  type RoomContext,
  roomPath,
  useRoomContext,
} from './data.ts';
import { BackToRoom, FormError, MonoLine } from './parts.tsx';
import { sortEvents, sortNights } from './rules.ts';

type Page<T> = { items: T[]; page: number; has_more: boolean };
type List<T> = { items: T[]; page: number; more: boolean; busy: boolean; error: string | null };

const fromPage = <T,>(page: Page<T>): List<T> => ({
  items: page.items,
  page: page.page,
  more: page.has_more,
  busy: false,
  error: null,
});

/**
 * W-NIGHT-01, W-NIGHT-02, W-EVENT-03 · a room's Movie Nights and Film Events (FR-13.11,
 * FR-14.2): the room's "New…" choices (W-NIGHT-02; a private conversation offers only a Movie
 * Night, decision 3) and the cards of its plans, open ones first by the soonest start, ended and
 * cancelled after them (UI-083). The API answers 20 a page; "Load more" reads the next.
 */
export default function PlansPage() {
  const { roomId = '' } = useParams();
  // Another room starts from a fresh page, so nothing of the previous room shows.
  return <Plans key={roomId} roomId={roomId} />;
}

function Plans({ roomId }: { roomId: string }) {
  const [context, retryRoom] = useRoomContext(roomId);
  const shell = useMemo(
    () => ({ appBar: { title: 'Nights and events', backTo: paths.room(roomId) } }),
    [roomId],
  );
  useShellOptions(shell);

  if (context.kind === 'missing') return <NotFound />;
  if (context.kind === 'failed') {
    return <ErrorState variant="page" onRetry={retryRoom} testId="W-NIGHT-02.error" />;
  }
  if (context.kind === 'loading') return <PlansSkeleton />;
  return <PlansOf roomId={roomId} context={context.data} />;
}

function PlansOf({ roomId, context }: { roomId: string; context: RoomContext }) {
  const base = roomPath(roomId);
  const [nights, setNights] = useState<List<Night> | null>(null);
  const [events, setEvents] = useState<List<FilmEvent> | null>(null);
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);

  const load = useCallback(
    (signal?: AbortSignal) =>
      Promise.all([
        api<Page<Night>>(`${base}/movie-nights`, { signal }),
        context.direct
          ? Promise.resolve({ items: [], page: 1, has_more: false } as Page<FilmEvent>)
          : api<Page<FilmEvent>>(`${base}/film-events`, { signal }),
      ]),
    [base, context.direct],
  );

  useEffect(() => {
    const controller = new AbortController();
    load(controller.signal)
      .then(([nightPage, eventPage]) => {
        setNights(fromPage(nightPage));
        setEvents(fromPage(eventPage));
        setFailed(false);
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        if (error instanceof ApiError && error.status === 404) setFailed(true);
        else setFailed(true);
      });
    return () => controller.abort();
  }, [load, attempt]);

  // A card's action (Join, Going, a ticket) reads the first pages again: the card moves.
  const refresh = useCallback(() => setAttempt((n) => n + 1), []);

  async function more<T extends { id: string }>(
    kind: 'movie-nights' | 'film-events',
    list: List<T>,
    set: (update: (current: List<T> | null) => List<T> | null) => void,
  ) {
    set((current) => current && { ...current, busy: true, error: null });
    try {
      const next = await api<Page<T>>(`${base}/${kind}?page=${list.page + 1}`);
      set((current) => {
        if (!current) return current;
        const shown = new Set(current.items.map((item) => item.id));
        return {
          items: [...current.items, ...next.items.filter((item) => !shown.has(item.id))],
          page: next.page,
          more: next.has_more,
          busy: false,
          error: null,
        };
      });
    } catch (error) {
      set((current) => current && { ...current, busy: false, error: messageOf(error) });
    }
  }

  const sortedNights = useMemo(() => sortNights(nights?.items ?? []), [nights]);
  const sortedEvents = useMemo(() => sortEvents(events?.items ?? []), [events]);
  const ready = nights !== null && events !== null;

  return (
    <div
      data-testid="W-NIGHT-01"
      className="mx-auto flex w-full max-w-240 flex-col gap-8 py-4 laptop:py-8"
    >
      <header className="flex flex-col gap-2">
        <span className="hidden laptop-compact:block">
          <BackToRoom roomId={roomId} testId="W-NIGHT-02.back" />
        </span>
        <MonoLine className="text-accent-text uppercase">{context.label}</MonoLine>
        <h1 className="type-display-l text-text-primary">Nights and events</h1>
      </header>

      <section
        aria-labelledby="new-plan"
        data-testid="W-NIGHT-02"
        className="flex max-w-120 flex-col gap-4 rounded-sheet border border-outline-subtle bg-surface-2 p-5"
      >
        <h2 id="new-plan" className="type-display-m text-text-primary">
          New
        </h2>
        <div className="flex flex-wrap gap-3">
          <ButtonLink
            to={paths.newNight(roomId)}
            variant="secondary"
            icon="live_tv"
            testId="W-NIGHT-02.new-movie-night"
          >
            New Movie Night
          </ButtonLink>
          {!context.direct && (
            <ButtonLink
              to={paths.newEvent(roomId)}
              variant="secondary"
              icon="local_activity"
              testId="W-NIGHT-02.new-film-event"
            >
              New Film Event
            </ButtonLink>
          )}
        </div>
        <p className="type-body-m text-text-secondary">
          {context.direct
            ? 'Film Events can be created in rooms.'
            : 'Movie Night: everyone watches online. Film Event: a real screening.'}
        </p>
      </section>

      {failed && !ready && <ErrorState onRetry={refresh} testId="W-NIGHT-02.load-error" />}
      {!failed && !ready && <CardsSkeleton />}
      {ready && sortedNights.length === 0 && sortedEvents.length === 0 && (
        <p
          data-testid="W-NIGHT-02.empty"
          className="flex items-center gap-2 type-body-l text-text-secondary"
        >
          <Icon name="event_upcoming" size={22} className="text-text-tertiary" />
          No Movie Nights or Film Events yet. Start one above.
        </p>
      )}

      {ready && sortedNights.length > 0 && (
        <section aria-labelledby="nights" className="flex flex-col gap-4">
          <h2 id="nights" className="type-mono-s font-semibold text-text-secondary">
            Movie Nights
          </h2>
          <ul className="grid items-start gap-4 laptop:grid-cols-2">
            {sortedNights.map((night) => (
              <li key={night.id} className="flex min-w-0">
                <NightTimelineCard
                  night={night}
                  testId={`W-NIGHT-01.card-${night.id}`}
                  onChanged={refresh}
                />
              </li>
            ))}
          </ul>
          {nights.more && (
            <Button
              variant="secondary"
              className="self-start"
              loading={nights.busy}
              loadingLabel="Loading"
              testId="W-NIGHT-02.more-nights"
              onClick={() => void more('movie-nights', nights, setNights)}
            >
              Load more Movie Nights
            </Button>
          )}
          <FormError message={nights.error} />
        </section>
      )}

      {ready && sortedEvents.length > 0 && (
        <section aria-labelledby="events" className="flex flex-col gap-4">
          <h2 id="events" className="type-mono-s font-semibold text-text-secondary">
            Film Events
          </h2>
          <ul className="grid items-start gap-4 laptop:grid-cols-2">
            {sortedEvents.map((event) => (
              <li key={event.id} className="flex min-w-0">
                <EventTimelineCard
                  event={event}
                  testId={`W-EVENT-03.card-${event.id}`}
                  onChanged={refresh}
                />
              </li>
            ))}
          </ul>
          {events.more && (
            <Button
              variant="secondary"
              className="self-start"
              loading={events.busy}
              loadingLabel="Loading"
              testId="W-NIGHT-02.more-events"
              onClick={() => void more('film-events', events, setEvents)}
            >
              Load more Film Events
            </Button>
          )}
          <FormError message={events.error} />
        </section>
      )}
    </div>
  );
}

function CardsSkeleton() {
  return (
    <div aria-busy="true" className="grid gap-4 laptop:grid-cols-2">
      <p role="status" className="sr-only">
        Loading…
      </p>
      <Skeleton className="h-64 w-full max-w-110 rounded-ticket" />
      <Skeleton className="h-64 w-full max-w-110 rounded-ticket" />
    </div>
  );
}

function PlansSkeleton() {
  return (
    <div className="mx-auto flex w-full max-w-240 flex-col gap-6 py-8" aria-busy="true">
      <Skeleton className="h-4 w-40" />
      <Skeleton className="h-9 w-72" />
      <CardsSkeleton />
    </div>
  );
}
