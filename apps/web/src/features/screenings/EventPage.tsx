import { useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  Banner,
  Button,
  Confirmation,
  DateTimeField,
  Dialog,
  ErrorState,
  Icon,
  NotFound,
  TextField,
  useToast,
} from '../../design/index.ts';
import SafetyMenu from '../../safety/SafetyMenu.tsx';
import { EventTimelineCard } from './cards.tsx';
import {
  cancelBody,
  EVENT_DAYS,
  eventCanceller,
  eventPath,
  type FilmEvent,
  isPast,
  messageOf,
  NOTE_MAX,
  retryAt,
  useIsCreator,
  useLiveReload,
  useLoad,
  useMe,
  useNow,
  useRoomContext,
  VENUE_ADDRESS_MAX,
  VENUE_NAME_MAX,
} from './data.ts';
import { clock, fromLocalInput, horizonEnd, optional, toLocalInput } from './format.ts';
import {
  BackToRoom,
  CancelNote,
  CancelNoteField,
  DetailSkeleton,
  FormError,
  GuestScreen,
  PeopleChips,
  SectionLabel,
} from './parts.tsx';
import { type EventDraft, eventProblems, serverProblem } from './rules.ts';

/**
 * W-EVENT-02 · a Film Event (`/film-events/:id`, FR-14.2–FR-14.7): the ticket card (Going, "I
 * have a ticket", Leave), the note, the ticket and festival links (new tab), who is going, and
 * Edit / Cancel event for the creator and room moderators. A change from the room updates the
 * page in place with a banner; a cancellation says who cancelled it. Guests are asked to log
 * in; an event I cannot see is not found. No "Add to calendar" and no map (decision 5).
 */
export default function EventPage() {
  const { eventId = '' } = useParams();
  const session = useSession();
  if (session.status === 'anonymous') {
    return <GuestScreen what="Film Event" testId="W-EVENT-02.guest" />;
  }
  if (session.status !== 'authenticated') return <DetailSkeleton testId="W-EVENT-02.loading" />;
  return <EventLoader key={eventId} eventId={eventId} />;
}

/** What changed while the page was open; the venue with the one it replaced. */
interface Change {
  time: string | null;
  venue: { to: string; was: string } | null;
}

/** The changes from `before` to `event`, added to what the page already told (`told`). */
function changesOf(told: Change | null, before: FilmEvent, event: FilmEvent): Change | null {
  const time = before.starts_at !== event.starts_at ? event.starts_at : (told?.time ?? null);
  // The same hall name at another address is a new venue too.
  const key = before.venue_name !== event.venue_name ? 'venue_name' : 'venue_address';
  const venue =
    before[key] !== event[key]
      ? { to: event[key], was: told?.venue?.was ?? before[key] }
      : (told?.venue ?? null);
  return time || venue ? { time, venue } : null;
}

function EventLoader({ eventId }: { eventId: string }) {
  const [load, reload, set] = useLoad<FilmEvent>(eventPath(eventId));
  useLiveReload('screenings.event_updated', eventId, reload);
  const event = load.kind === 'ready' ? load.data : null;
  const [context] = useRoomContext(event?.room ?? null);
  const roomId = event?.room ?? null;
  const shell = useMemo(
    () => ({ appBar: { title: 'Film Event', backTo: roomId ? paths.room(roomId) : undefined } }),
    [roomId],
  );
  useShellOptions(shell);

  // What changed while the page was open (E5): the previous answer against the new one.
  const previous = useRef<FilmEvent | null>(null);
  const [change, setChange] = useState<Change | null>(null);
  const [hadTicket, setHadTicket] = useState(false);
  useEffect(() => {
    if (!event) return;
    const before = previous.current;
    previous.current = event;
    if (!before || before.id !== event.id) return;
    if (event.me.has_ticket || before.me.has_ticket) {
      setHadTicket(before.me.has_ticket || event.me.has_ticket);
    }
    setChange((told) => changesOf(told, before, event));
  }, [event]);

  if (load.kind === 'missing') return <NotFound />;
  if (load.kind === 'failed') {
    return <ErrorState variant="page" onRetry={reload} testId="W-EVENT-02.error" />;
  }
  if (!event) return <DetailSkeleton testId="W-EVENT-02.loading" />;
  const label = context.kind === 'ready' ? context.data.label : null;
  return (
    <EventDetail
      event={event}
      label={label}
      change={event.cancelled ? null : change}
      hadTicket={hadTicket || event.me.has_ticket}
      reload={reload}
      set={set}
    />
  );
}

function EventDetail({
  event,
  label,
  change,
  hadTicket,
  reload,
  set,
}: {
  event: FilmEvent;
  label: string | null;
  change: Change | null;
  hadTicket: boolean;
  reload: () => void;
  set: (event: FilmEvent) => void;
}) {
  const me = useMe();
  const navigate = useNavigate();
  const toast = useToast();
  const now = useNow(30_000);
  const [dialog, setDialog] = useState<null | 'edit' | 'cancel'>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState('');
  const creator = useIsCreator(event);
  const cancelled = Boolean(event.cancelled);
  const past = isPast(event, now);
  const manageable = event.me.can_manage && !cancelled && !past;
  const reportable = event.me.can_report && !event.me.can_manage;

  async function cancel() {
    setBusy(true);
    setError(null);
    try {
      const done = await api<FilmEvent>(`${eventPath(event.id)}/cancel`, {
        method: 'POST',
        body: cancelBody(creator ? note : ''),
      });
      setDialog(null);
      set(done);
    } catch (failure) {
      setError(messageOf(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      data-testid="W-EVENT-02"
      className="mx-auto flex w-full max-w-180 flex-col gap-5 py-4 laptop:py-6"
    >
      <header className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col">
          <span className="hidden laptop-compact:block">
            <BackToRoom roomId={event.room} testId="W-EVENT-02.back" />
          </span>
          {label && (
            <p className="type-mono-s font-semibold text-accent-text [overflow-wrap:anywhere]">
              {label}
            </p>
          )}
        </div>
        {reportable && (
          <SafetyMenu
            id="W-EVENT-02.more"
            reportLabel="Report Film Event"
            report={{
              target: { kind: 'film_event', id: event.id },
              context: event.film.title,
            }}
            onBlocked={(username) => {
              toast.show({ message: `You blocked @${username}.` });
              void navigate(paths.room(event.room));
            }}
          />
        )}
      </header>

      {cancelled && (
        <Banner
          variant="inline"
          tone="neutral"
          icon="event_busy"
          title="This event was cancelled."
          testId="W-EVENT-02.cancelled"
        >
          <div className="flex flex-col gap-2">
            <span>
              {eventCanceller(event)} cancelled it.
              {hadTicket ? ' Your ticket card was removed from Home.' : ''}
            </span>
            <CancelNote item={event} testId="W-EVENT-02.cancelled.cancel-note" />
          </div>
        </Banner>
      )}
      {change && (
        <Banner
          variant="inline"
          tone="warning"
          icon="update"
          title={
            [
              change.time && `Time changed to ${clock(change.time)}`,
              change.venue && 'Venue changed just now',
            ]
              .filter(Boolean)
              .join(' · ') + '.'
          }
          testId="W-EVENT-02.changed"
        >
          {change.venue ? `Now at ${change.venue.to} (was ${change.venue.was}).` : null}
          {event.me.has_ticket ? ' Your ticket card is updated.' : null}
        </Banner>
      )}

      <EventTimelineCard
        event={event}
        testId="W-EVENT-02.card"
        actionsId="W-EVENT-02"
        hero
        headingLevel={2}
        onChanged={reload}
      />

      {event.note && !cancelled && (
        <p
          data-testid="W-EVENT-02.note"
          className="type-body-l whitespace-pre-line text-text-secondary [overflow-wrap:anywhere]"
        >
          {event.note}
        </p>
      )}

      {!cancelled && (event.ticket_url || event.festival_url) && (
        <section aria-labelledby="event-links" className="flex flex-col gap-3">
          <SectionLabel id="event-links">LINKS</SectionLabel>
          <div className="flex flex-wrap gap-3">
            {event.ticket_url && (
              <ExternalButton href={event.ticket_url} testId="W-EVENT-02.ticket-link">
                Open ticket page
              </ExternalButton>
            )}
            {event.festival_url && (
              <ExternalButton href={event.festival_url} testId="W-EVENT-02.festival-link">
                Festival page
              </ExternalButton>
            )}
          </div>
        </section>
      )}

      {!cancelled && event.going.length > 0 && (
        <section aria-labelledby="event-people" className="flex flex-col gap-3">
          <SectionLabel id="event-people">
            {`${event.going_count} ${past ? 'WENT' : 'GOING'}`}
          </SectionLabel>
          <PeopleChips
            users={event.going}
            me={me}
            creatorId={event.created_by?.id}
            testId="W-EVENT-02.people"
            label={past ? 'Who went' : 'Who is going'}
          />
        </section>
      )}

      {manageable && (
        <div className="flex flex-wrap gap-3 border-t border-outline-subtle pt-5">
          <Button
            variant="secondary"
            icon="edit"
            testId="W-EVENT-02.edit"
            onClick={() => setDialog('edit')}
          >
            Edit
          </Button>
          <Button
            variant="destructive"
            testId="W-EVENT-02.cancel"
            onClick={() => setDialog('cancel')}
          >
            Cancel event
          </Button>
        </div>
      )}

      {dialog === 'edit' && (
        <EditEventDialog
          event={event}
          onClose={() => setDialog(null)}
          onSaved={(changed) => {
            setDialog(null);
            set(changed);
          }}
        />
      )}
      {dialog === 'cancel' && (
        <Confirmation
          title="Cancel this event?"
          text="Participants will be told, and ticket cards are removed."
          confirmLabel="Cancel event"
          cancelLabel="Keep it"
          destructive
          busy={busy}
          testId="W-EVENT-02.cancel-dialog"
          cancelTestId="W-EVENT-02.cancel-dialog.cancel"
          confirm={{ testId: 'W-EVENT-02.cancel-dialog.confirm' }}
          onConfirm={() => void cancel()}
          onCancel={() => setDialog(null)}
        >
          {creator && (
            <CancelNoteField
              value={note}
              onChange={setNote}
              testId="W-EVENT-02.cancel-dialog.note"
            />
          )}
          <FormError message={error} />
        </Confirmation>
      )}
    </div>
  );
}

function ExternalButton({
  href,
  testId,
  children,
}: {
  href: string;
  testId: string;
  children: string;
}) {
  return (
    <a
      href={href}
      target="_blank"
      rel="noopener noreferrer"
      data-testid={testId}
      className="inline-flex h-12 items-center gap-2 rounded-m border border-outline-subtle bg-surface-2 px-4 type-label-l text-text-primary hover:bg-surface-3"
    >
      <Icon name="open_in_new" size={20} />
      {children}
      <span className="sr-only">(opens in a new tab)</span>
    </a>
  );
}

/** Edit (creator and room moderators, FR-14.5): the whole event, starting from it as it is. */
function EditEventDialog({
  event,
  onClose,
  onSaved,
}: {
  event: FilmEvent;
  onClose: () => void;
  onSaved: (event: FilmEvent) => void;
}) {
  const [draft, setDraft] = useState<EventDraft>(() => ({
    starts: toLocalInput(event.starts_at),
    venueName: event.venue_name,
    venueAddress: event.venue_address,
    ticket: event.ticket_url ?? '',
    festival: event.festival_url ?? '',
    note: event.note ?? '',
  }));
  const [problems, setProblems] = useState<ReturnType<typeof eventProblems>>({});
  const [busy, setBusy] = useState(false);
  const [limited, setLimited] = useState<number | null>(null);
  const id = 'W-EVENT-02.edit-dialog';
  // SR-24 (#440): only the creator changes the texts and links; a room moderator moves the event.
  const texts = event.me.can_edit_texts;
  const edit = (field: keyof EventDraft) => (value: string) => {
    setDraft((current) => ({ ...current, [field]: value }));
    setProblems({});
  };

  async function save() {
    const found = eventProblems(draft, true);
    if (Object.values(found).some(Boolean)) {
      setProblems(found);
      return;
    }
    setBusy(true);
    try {
      const changed = await api<FilmEvent>(eventPath(event.id), {
        method: 'PATCH',
        body: {
          starts_at: fromLocalInput(draft.starts),
          venue_name: draft.venueName.trim(),
          venue_address: draft.venueAddress.trim(),
          ticket_url: optional(draft.ticket),
          festival_url: optional(draft.festival),
          note: optional(draft.note),
        },
      });
      onSaved(changed);
    } catch (failure) {
      const until = retryAt(failure);
      if (until) setLimited(until);
      else setProblems(serverProblem(failure, draft));
      setBusy(false);
    }
  }

  return (
    <Dialog
      title="Edit event"
      onClose={onClose}
      testId={id}
      size="l"
      description="People who are going will be told what changed."
      actions={
        <>
          <Button variant="secondary" testId={`${id}.cancel`} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            loading={busy}
            loadingLabel="Saving"
            rateLimitedUntil={limited}
            testId={`${id}.save`}
            onClick={() => void save()}
          >
            Save
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-5">
        {!texts && (
          <p className="type-body-m text-text-secondary" data-testid={`${id}.creator-only`}>
            Only the creator can change the venue, the links and the note.
          </p>
        )}
        <DateTimeField
          label="Date and time"
          value={draft.starts}
          onChange={edit('starts')}
          min={new Date()}
          max={horizonEnd(EVENT_DAYS)}
          error={problems.start}
          testId={`${id}.starts`}
        />
        <TextField
          label="Venue"
          value={draft.venueName}
          onChange={edit('venueName')}
          counterLimit={VENUE_NAME_MAX}
          error={problems.venueName}
          readOnly={!texts}
          testId={`${id}.venue-name`}
        />
        <TextField
          label="Address"
          value={draft.venueAddress}
          onChange={edit('venueAddress')}
          counterLimit={VENUE_ADDRESS_MAX}
          error={problems.venueAddress}
          readOnly={!texts}
          testId={`${id}.venue-address`}
        />
        <TextField
          label="Ticket link · optional"
          type="url"
          icon="link"
          value={draft.ticket}
          onChange={edit('ticket')}
          error={problems.ticket}
          readOnly={!texts}
          testId={`${id}.ticket-url`}
        />
        <TextField
          label="Festival link · optional"
          type="url"
          icon="link"
          value={draft.festival}
          onChange={edit('festival')}
          error={problems.festival}
          readOnly={!texts}
          testId={`${id}.festival-url`}
        />
        <TextField
          label="Note · optional"
          multiline
          rows={3}
          value={draft.note}
          onChange={edit('note')}
          counterLimit={NOTE_MAX}
          readOnly={!texts}
          testId={`${id}.note`}
        />
        <FormError message={problems.form ?? null} testId={`${id}.error`} />
      </div>
    </Dialog>
  );
}
