import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { EventFields } from './EventFields.tsx';
import { type EventDraft, draftProblem, optional } from './eventDraft.ts';
import { filmFacts, fromLocalInput, isSecureLink, toLocalInput, when } from './format.ts';
import {
  ConfirmDialog,
  ErrorLine,
  NeedsLogin,
  PageFrame,
  Poster,
  ReportMenu,
  UserName,
} from './parts.tsx';
import { buttonStyles, messageOf, useLiveReload, useLoad, useNow } from './ui.ts';

type FilmEvent = Schemas['FilmEvent'];

const CANCEL_REASONS: Record<Schemas['EventCancelReason'], string> = {
  creator: 'This event was cancelled.',
  room_moderator: 'This event was cancelled by a room moderator.',
  room_closed: 'This event was cancelled: the room was closed.',
  moderation: 'This event was removed by a moderator.',
};

/** A Film Event (T-14, `W-EVENT-02`): details, going, the ticket mark, change and cancel. */
export default function FilmEventPage() {
  const { eventId = '' } = useParams();
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const [state, reload, setState] = useLoad<FilmEvent>(
    signedIn ? `/api/film-events/${encodeURIComponent(eventId)}` : null,
  );
  const [error, setError] = useState<string | null>(null);
  const now = useNow();
  useLiveReload('screenings.event_updated', eventId, reload);

  if (session.status === 'anonymous') return <NeedsLogin what="Film Event" />;
  if (!signedIn || state.kind === 'loading') return <p className="px-4 py-6">Loading…</p>;
  if (state.kind === 'missing') {
    return <p className="px-4 py-6 text-neutral-300">This Film Event is not available.</p>;
  }
  if (state.kind === 'failed') return <ErrorLine message={state.message} />;

  const event = state.data;
  const started = new Date(event.starts_at).getTime() <= now;
  const open = !started && !event.cancelled;
  const base = `/api/film-events/${event.id}`;

  async function act(path: string, method: 'PUT' | 'DELETE') {
    setError(null);
    try {
      await api(path, { method });
      reload();
    } catch (failure) {
      setError(messageOf(failure));
    }
  }

  return (
    <PageFrame testId="W-EVENT-02">
      <div className="flex items-center justify-between gap-2">
        <Link to={`/rooms/${event.room}`} className="text-sm text-rose-300 hover:underline">
          Back to the room
        </Link>
        {/* Not for whoever manages it, nor for its creator once it is closed (FR-02.11). */}
        {event.me.can_report && !event.me.can_manage && (
          <ReportMenu
            id="W-EVENT-02.more"
            target={{ kind: 'film_event', id: event.id }}
            context={`${event.film.title} at ${event.venue_name}`}
          />
        )}
      </div>
      <div className="flex gap-4">
        <Poster film={event.film} size="w342" className="w-28" />
        <div className="flex flex-col gap-1">
          <span className="text-xs tracking-widest text-neutral-400 uppercase">Film Event</span>
          <h1 className="text-2xl font-bold">{event.film.title}</h1>
          <span className="text-sm text-neutral-400">
            {filmFacts(event.film.release_year, event.film.runtime_minutes)}
          </span>
          <p className="text-neutral-200">
            {when(event.starts_at)}
            {event.changed && (
              <span className="ml-2 rounded bg-amber-900/60 px-1.5 text-xs text-amber-200">
                Changed
              </span>
            )}
          </p>
          <p className="font-semibold">{event.venue_name}</p>
          <p className="text-sm text-neutral-300">{event.venue_address}</p>
        </div>
      </div>
      {event.note && <p className="text-neutral-200">{event.note}</p>}
      <Links event={event} />
      {event.cancelled && (
        <p className="rounded border border-neutral-700 p-3 text-neutral-300">
          {CANCEL_REASONS[event.cancelled]}
        </p>
      )}
      {started && !event.cancelled && <p className="text-neutral-400">This event has started.</p>}

      <div className="flex flex-col gap-2">
        <h2 className="text-sm font-semibold text-neutral-300">{`${event.going_count} going`}</h2>
        <ul aria-label="Going" className="flex flex-wrap gap-2">
          {event.going.map((user) => (
            <li key={user.id} className="rounded bg-neutral-800 px-2 py-0.5 text-sm">
              <UserName user={user} />
            </li>
          ))}
        </ul>
        <ErrorLine message={error} />
        {open && !event.me.going && (
          <button
            type="button"
            className={`${buttonStyles.primary} self-start`}
            data-testid="W-EVENT-02.going"
            onClick={() => void act(`${base}/participation`, 'PUT')}
          >
            Going
          </button>
        )}
        {open && event.me.going && (
          <div className="flex flex-wrap items-center gap-3">
            <label className="flex items-center gap-2">
              <input
                type="checkbox"
                checked={event.me.has_ticket}
                data-testid="W-EVENT-02.ticket"
                onChange={(change) =>
                  void act(`${base}/ticket`, change.target.checked ? 'PUT' : 'DELETE')
                }
              />
              I have a ticket
            </label>
            <button
              type="button"
              className={buttonStyles.secondary}
              data-testid="W-EVENT-02.not-going"
              onClick={() => void act(`${base}/participation`, 'DELETE')}
            >
              Not going
            </button>
          </div>
        )}
      </div>
      {event.me.can_manage && open && (
        <Manage event={event} show={(next) => setState({ kind: 'ready', data: next })} />
      )}
    </PageFrame>
  );
}

function Links({ event }: { event: FilmEvent }) {
  const links = [
    { url: event.ticket_url, label: 'Tickets', testId: 'W-EVENT-02.ticket-link' },
    { url: event.festival_url, label: 'Festival page', testId: 'W-EVENT-02.festival-link' },
  ].filter((link): link is { url: string; label: string; testId: string } => Boolean(link.url));
  if (links.length === 0) return null;
  return (
    <div className="flex flex-wrap gap-2">
      {links.map((link) => (
        <a
          key={link.label}
          href={link.url}
          target="_blank"
          rel="noopener noreferrer"
          aria-label={`${link.label} (opens in a new tab)`}
          data-testid={link.testId}
          className={buttonStyles.secondary}
        >
          {link.label} ↗
        </a>
      ))}
    </div>
  );
}

/** E4: the creator and the room's moderators change or cancel before the start. */
function Manage({ event, show }: { event: FilmEvent; show: (next: FilmEvent) => void }) {
  const [editing, setEditing] = useState(false);
  const [confirmCancel, setConfirmCancel] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState<EventDraft>({
    startsAt: toLocalInput(event.starts_at),
    venueName: event.venue_name,
    venueAddress: event.venue_address,
    festivalUrl: event.festival_url ?? '',
    ticketUrl: event.ticket_url ?? '',
    note: event.note ?? '',
  });

  async function run(call: () => Promise<FilmEvent>) {
    setError(null);
    try {
      show(await call());
      setEditing(false);
    } catch (failure) {
      setError(messageOf(failure));
    }
    setConfirmCancel(false);
  }

  function save() {
    const problem = draftProblem(draft, isSecureLink);
    if (problem) {
      setError(problem);
      return;
    }
    // The form sends every editable field, so a removed link is sent as none (design E4).
    void run(() =>
      api<FilmEvent>(`/api/film-events/${event.id}`, {
        method: 'PATCH',
        body: {
          starts_at: fromLocalInput(draft.startsAt) ?? '',
          venue_name: draft.venueName.trim(),
          venue_address: draft.venueAddress.trim(),
          festival_url: optional(draft.festivalUrl),
          ticket_url: optional(draft.ticketUrl),
          note: optional(draft.note),
        } satisfies Schemas['FilmEventChange'],
      }),
    );
  }

  return (
    <div className="flex flex-col gap-2 border-t border-neutral-800 pt-3">
      <ErrorLine message={error} />
      {editing ? (
        <div className="flex flex-col gap-2" data-testid="W-EVENT-02.change">
          <EventFields draft={draft} onChange={setDraft} testId="W-EVENT-02.change" />
          <div className="flex gap-2">
            <button type="button" className={buttonStyles.primary} onClick={save}>
              Save changes
            </button>
            <button
              type="button"
              className={buttonStyles.secondary}
              onClick={() => setEditing(false)}
            >
              Back
            </button>
          </div>
        </div>
      ) : (
        <div className="flex gap-2">
          <button
            type="button"
            className={buttonStyles.secondary}
            data-testid="W-EVENT-02.change-open"
            onClick={() => setEditing(true)}
          >
            Change event
          </button>
          <button
            type="button"
            className={buttonStyles.danger}
            data-testid="W-EVENT-02.cancel"
            onClick={() => setConfirmCancel(true)}
          >
            Cancel event
          </button>
        </div>
      )}
      {confirmCancel && (
        <ConfirmDialog
          title="Cancel this event?"
          text="Participants will be told, and ticket cards are removed."
          confirm="Cancel event"
          testId="W-EVENT-02.cancel-dialog"
          onConfirm={() =>
            void run(() =>
              api<FilmEvent>(`/api/film-events/${event.id}/cancel`, { method: 'POST', body: {} }),
            )
          }
          onClose={() => setConfirmCancel(false)}
        />
      )}
    </div>
  );
}
