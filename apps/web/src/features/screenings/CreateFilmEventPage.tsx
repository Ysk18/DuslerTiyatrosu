import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { EventFields } from './EventFields.tsx';
import { type EventDraft, draftProblem, optional } from './eventDraft.ts';
import { fromLocalInput, isSecureLink } from './format.ts';
import { ErrorLine, FilmSearch, PageFrame } from './parts.tsx';
import { buttonStyles, messageOf } from './ui.ts';

const EMPTY: EventDraft = {
  startsAt: '',
  venueName: '',
  venueAddress: '',
  festivalUrl: '',
  ticketUrl: '',
  note: '',
};

/** Invite the room to an in-person screening (`W-EVENT-01`, FR-14.1). */
export default function CreateFilmEventPage() {
  const { roomId = '' } = useParams();
  const session = useSession();
  const navigate = useNavigate();
  const [film, setFilm] = useState<Schemas['FilmCardDto'] | null>(null);
  const [draft, setDraft] = useState<EventDraft>(EMPTY);
  const [error, setError] = useState<string | null>(null);
  const [sending, setSending] = useState(false);

  if (session.status === 'anonymous') {
    return <p className="px-4 py-6 text-neutral-300">Log in to plan a Film Event.</p>;
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    const problem = film ? draftProblem(draft, isSecureLink) : 'Choose a film.';
    if (problem || !film) {
      setError(problem);
      return;
    }
    setError(null);
    setSending(true);
    try {
      const created = await api<Schemas['FilmEvent']>('/api/film-events', {
        method: 'POST',
        body: {
          room: roomId,
          film: film.id,
          starts_at: fromLocalInput(draft.startsAt) ?? '',
          venue_name: draft.venueName.trim(),
          venue_address: draft.venueAddress.trim(),
          festival_url: optional(draft.festivalUrl),
          ticket_url: optional(draft.ticketUrl),
          note: optional(draft.note),
        } satisfies Schemas['NewFilmEvent'],
      });
      void navigate(`/film-events/${created.id}`);
    } catch (failure) {
      setError(messageOf(failure));
      setSending(false);
    }
  }

  const chosen = film && (film.release_year ? `${film.title} (${film.release_year})` : film.title);
  return (
    <PageFrame testId="W-EVENT-01">
      <Link to={`/rooms/${roomId}`} className="text-sm text-rose-300 hover:underline">
        Back to the room
      </Link>
      <h1 className="text-2xl font-bold">New Film Event</h1>
      <p className="text-sm text-neutral-400">
        Solaris does not sell tickets; the links open the festival or ticket site.
      </p>
      <form className="flex flex-col gap-3" onSubmit={(event) => void submit(event)} noValidate>
        <FilmSearch label="Film" action="Choose" testId="W-EVENT-01.film" onPick={setFilm} />
        {chosen && <p className="text-sm text-neutral-200">{`Chosen: ${chosen}`}</p>}
        <EventFields draft={draft} onChange={setDraft} testId="W-EVENT-01" />
        <ErrorLine message={error} />
        <button
          type="submit"
          className={`${buttonStyles.primary} self-start`}
          disabled={sending}
          data-testid="W-EVENT-01.create"
        >
          Create Film Event
        </button>
      </form>
    </PageFrame>
  );
}
