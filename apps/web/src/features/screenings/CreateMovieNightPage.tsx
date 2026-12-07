import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useId, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { fromLocalInput, timeZone } from './format.ts';
import { ErrorLine, PageFrame } from './parts.tsx';
import { buttonStyles, fieldStyle, messageOf } from './ui.ts';

/** Plan a Movie Night in a room or a private conversation (`W-NIGHT-03`, FR-13.1, FR-13.2). */
export default function CreateMovieNightPage() {
  const { roomId = '' } = useParams();
  const session = useSession();
  const navigate = useNavigate();
  const titleId = useId();
  const startId = useId();
  const deadlineId = useId();
  const [title, setTitle] = useState('');
  const [startsAt, setStartsAt] = useState('');
  const [deadline, setDeadline] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [sending, setSending] = useState(false);

  if (session.status === 'anonymous') {
    return <p className="px-4 py-6 text-neutral-300">Log in to plan a Movie Night.</p>;
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    const start = fromLocalInput(startsAt);
    const close = fromLocalInput(deadline);
    const now = Date.now();
    if (!start || !close || new Date(start).getTime() <= now || new Date(close).getTime() <= now) {
      setError('Pick a time in the future.');
      return;
    }
    if (new Date(close) >= new Date(start)) {
      setError('Voting has to close before the night starts.');
      return;
    }
    setError(null);
    setSending(true);
    try {
      const night = await api<Schemas['MovieNight']>('/api/movie-nights', {
        method: 'POST',
        body: {
          room: roomId,
          title: title.trim() || null,
          starts_at: start,
          voting_deadline: close,
        } satisfies Schemas['NewMovieNight'],
      });
      void navigate(`/movie-nights/${night.id}`);
    } catch (failure) {
      setError(messageOf(failure));
      setSending(false);
    }
  }

  const zone = `Your time zone: ${timeZone()}`;
  return (
    <PageFrame testId="W-NIGHT-03">
      <Link to={`/rooms/${roomId}`} className="text-sm text-rose-300 hover:underline">
        Back to the room
      </Link>
      <h1 className="text-2xl font-bold">New Movie Night</h1>
      <form className="flex flex-col gap-3" onSubmit={(event) => void submit(event)} noValidate>
        <label htmlFor={titleId} className="text-sm text-neutral-300">
          Title (optional)
        </label>
        <input
          id={titleId}
          className={fieldStyle}
          maxLength={80}
          value={title}
          data-testid="W-NIGHT-03.title"
          onChange={(event) => setTitle(event.target.value)}
        />
        <label htmlFor={startId} className="text-sm text-neutral-300">
          Starts
        </label>
        <input
          id={startId}
          type="datetime-local"
          className={fieldStyle}
          value={startsAt}
          data-testid="W-NIGHT-03.starts"
          onChange={(event) => setStartsAt(event.target.value)}
        />
        <p className="text-xs text-neutral-400">{zone}</p>
        <label htmlFor={deadlineId} className="text-sm text-neutral-300">
          Voting closes
        </label>
        <input
          id={deadlineId}
          type="datetime-local"
          className={fieldStyle}
          value={deadline}
          data-testid="W-NIGHT-03.deadline"
          onChange={(event) => setDeadline(event.target.value)}
        />
        <p className="text-xs text-neutral-400">{zone}</p>
        <p className="text-xs text-neutral-400">
          The group gets film suggestions; everyone can vote until voting closes.
        </p>
        <ErrorLine message={error} />
        <button
          type="submit"
          className={`${buttonStyles.primary} self-start`}
          disabled={sending}
          data-testid="W-NIGHT-03.create"
        >
          Create Movie Night
        </button>
      </form>
    </PageFrame>
  );
}
