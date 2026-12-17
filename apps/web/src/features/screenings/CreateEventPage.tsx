import type { Schemas } from '@solaris/api-types';
import { useMemo, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  Button,
  ButtonLink,
  DateTimeField,
  ErrorState,
  NotFound,
  SystemPage,
  TextField,
} from '../../design/index.ts';
import { FormSkeleton } from './CreateNightPage.tsx';
import {
  EVENT_DAYS,
  type FilmEvent,
  NOTE_MAX,
  retryAt,
  type RoomContext,
  useRoomContext,
  VENUE_ADDRESS_MAX,
  VENUE_NAME_MAX,
} from './data.ts';
import { FilmLine, FilmSearch, FormPanel } from './forms.tsx';
import { fromLocalInput, horizonEnd, optional, toLocalInput } from './format.ts';
import { FormError } from './parts.tsx';
import {
  defaultEventStart,
  type EventDraft,
  type EventField,
  type EventProblems,
  eventProblems,
  serverProblem,
} from './rules.ts';

type FilmCard = Schemas['FilmCardDto'];

/**
 * W-EVENT-01 · Create Film Event (FR-14.1): the film (searched here), the date within a year
 * (decision 37), the venue and address, the ticket and festival links (https only) and a note.
 * A private conversation has no Film Events (decision 3); a room I cannot see is not found.
 */
export default function CreateEventPage() {
  const { roomId = '' } = useParams();
  const [context, retry] = useRoomContext(roomId);
  const shell = useMemo(
    () => ({ appBar: { title: 'New Film Event', backTo: paths.room(roomId) } }),
    [roomId],
  );
  useShellOptions(shell);

  if (context.kind === 'missing') return <NotFound />;
  if (context.kind === 'failed') {
    return <ErrorState variant="page" onRetry={retry} testId="W-EVENT-01.error" />;
  }
  if (context.kind === 'loading') return <FormSkeleton />;
  if (context.data.direct) {
    return (
      <SystemPage
        testId="W-EVENT-01.direct"
        icon="local_activity"
        iconClassName="text-text-secondary"
        eyebrow="FILM EVENT"
        title="Not in a private conversation"
        actions={
          <ButtonLink to={paths.room(roomId)} variant="primary" fullWidth>
            Back to the conversation
          </ButtonLink>
        }
      >
        <p>Film Events can be created in rooms.</p>
      </SystemPage>
    );
  }
  return <EventForm key={roomId} roomId={roomId} context={context.data} />;
}

function EventForm({ roomId, context }: { roomId: string; context: RoomContext }) {
  const navigate = useNavigate();
  const [film, setFilm] = useState<FilmCard | null>(null);
  const [draft, setDraft] = useState<EventDraft>(() => ({
    starts: toLocalInput(defaultEventStart()),
    venueName: '',
    venueAddress: '',
    ticket: '',
    festival: '',
    note: '',
  }));
  const [problems, setProblems] = useState<EventProblems>({});
  const [busy, setBusy] = useState(false);
  const [limited, setLimited] = useState<number | null>(null);

  const edit = (field: keyof EventDraft, problem: EventField) => (value: string) => {
    setDraft((current) => ({ ...current, [field]: value }));
    setProblems((current) => ({ ...current, [problem]: undefined, form: undefined }));
  };

  async function create() {
    const found = eventProblems(draft, film !== null);
    if (Object.values(found).some(Boolean) || !film) {
      setProblems(found);
      return;
    }
    setBusy(true);
    setProblems({});
    try {
      const event = await api<FilmEvent>('/api/film-events', {
        method: 'POST',
        body: {
          room: roomId,
          film: film.id,
          starts_at: fromLocalInput(draft.starts),
          venue_name: draft.venueName.trim(),
          venue_address: draft.venueAddress.trim(),
          ticket_url: optional(draft.ticket),
          festival_url: optional(draft.festival),
          note: optional(draft.note),
        },
      });
      void navigate(paths.event(event.id));
    } catch (failure) {
      const until = retryAt(failure);
      if (until) setLimited(until);
      else setProblems(serverProblem(failure, draft));
      setBusy(false);
    }
  }

  return (
    <FormPanel
      testId="W-EVENT-01"
      eyebrow={context.label}
      title="New Film Event"
      closeTo={paths.room(roomId)}
      onSubmit={() => void create()}
      actions={
        <>
          <ButtonLink to={paths.room(roomId)} variant="ghost" testId="W-EVENT-01.cancel">
            Cancel
          </ButtonLink>
          <Button
            type="submit"
            variant="primary"
            loading={busy}
            loadingLabel="Creating"
            rateLimitedUntil={limited}
            testId="W-EVENT-01.create"
          >
            Create
          </Button>
        </>
      }
    >
      <p className="type-body-m text-text-secondary">
        A real screening: a festival, a cinema, a film society. People mark that they are going and
        can keep a ticket card on Home.
      </p>
      <fieldset className="flex flex-col gap-2">
        <legend className="mb-1.5 type-label-l text-text-secondary">Film</legend>
        {film ? (
          <div className="flex items-center gap-3 rounded-m border border-outline-subtle bg-surface-1 p-2.5">
            <span data-testid="W-EVENT-01.film.chosen" className="flex min-w-0 flex-1">
              <span aria-hidden="true" className="flex min-w-0 flex-1">
                <FilmLine film={film} />
              </span>
              <span className="sr-only">
                {film.title}
                {film.release_year ? ` (${film.release_year})` : ''}
              </span>
            </span>
            <Button
              variant="ghost"
              size="s"
              type="button"
              testId="W-EVENT-01.film.change"
              onClick={() => setFilm(null)}
            >
              Change
            </Button>
          </div>
        ) : (
          <FilmSearch
            testId="W-EVENT-01.film"
            label="Film"
            error={problems.film}
            action={(result) => (
              <button
                type="button"
                data-testid={`W-EVENT-01.film.result-${result.id}`}
                onClick={() => {
                  setFilm(result);
                  setProblems((current) => ({ ...current, film: undefined }));
                }}
                className="flex w-full items-center rounded-m p-2 text-left hover:bg-surface-3 focus-visible:bg-surface-3"
              >
                <FilmLine film={result} />
              </button>
            )}
          />
        )}
      </fieldset>
      <DateTimeField
        label="Date and time"
        value={draft.starts}
        onChange={edit('starts', 'start')}
        min={new Date()}
        max={horizonEnd(EVENT_DAYS)}
        error={problems.start}
        testId="W-EVENT-01.starts"
      />
      <TextField
        label="Venue"
        placeholder="Cinema or venue name"
        value={draft.venueName}
        onChange={edit('venueName', 'venueName')}
        counterLimit={VENUE_NAME_MAX}
        error={problems.venueName}
        testId="W-EVENT-01.venue-name"
      />
      <TextField
        label="Address"
        placeholder="Street, district, city"
        value={draft.venueAddress}
        onChange={edit('venueAddress', 'venueAddress')}
        counterLimit={VENUE_ADDRESS_MAX}
        error={problems.venueAddress}
        testId="W-EVENT-01.venue-address"
      />
      <TextField
        label="Ticket link (optional)"
        type="url"
        icon="confirmation_number"
        placeholder="https://"
        value={draft.ticket}
        onChange={edit('ticket', 'ticket')}
        error={problems.ticket}
        testId="W-EVENT-01.ticket-url"
      />
      <TextField
        label="Festival link (optional)"
        type="url"
        icon="link"
        placeholder="https://"
        value={draft.festival}
        onChange={edit('festival', 'festival')}
        error={problems.festival}
        testId="W-EVENT-01.festival-url"
      />
      <TextField
        label="Note (optional)"
        multiline
        rows={3}
        value={draft.note}
        onChange={edit('note', 'form')}
        counterLimit={NOTE_MAX}
        testId="W-EVENT-01.note"
      />
      <FormError message={problems.form ?? null} testId="W-EVENT-01.form-error" />
    </FormPanel>
  );
}
