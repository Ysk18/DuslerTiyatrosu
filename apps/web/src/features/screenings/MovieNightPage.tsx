import type { Schemas } from '@solaris/api-types';
import { useId, useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { filmFacts, fromLocalInput, timeLeft, toLocalInput, when } from './format.ts';
import {
  ConfirmDialog,
  ErrorLine,
  FilmSearch,
  NeedsLogin,
  PageFrame,
  Poster,
  ReportMenu,
  UserName,
} from './parts.tsx';
import { buttonStyles, fieldStyle, messageOf, useLiveReload, useLoad, useNow } from './ui.ts';

type Night = Schemas['MovieNight'];
type Candidate = Schemas['Candidate'];

const CANCEL_REASONS: Record<Schemas['NightCancelReason'], string> = {
  creator: 'Cancelled by its creator.',
  room_moderator: 'Cancelled by a room moderator.',
  no_participants: 'Cancelled: every participant left.',
  no_film: 'Cancelled: no film was picked before the start.',
  room_closed: 'Cancelled: the room was closed.',
  moderation: 'Removed by a moderator.',
};

/**
 * A Movie Night (T-13): the detail and voting while voting is open (`W-NIGHT-04`), the pick when
 * nobody said yes, and the result with the countdown once a film is chosen (`W-NIGHT-05`).
 */
export default function MovieNightPage() {
  const { nightId = '' } = useParams();
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const [state, reload, setState] = useLoad<Night>(
    signedIn ? `/api/movie-nights/${encodeURIComponent(nightId)}` : null,
  );
  const now = useNow();
  useLiveReload('screenings.night_updated', nightId, reload);

  if (session.status === 'anonymous') return <NeedsLogin what="Movie Night" />;
  if (!signedIn || state.kind === 'loading') return <p className="px-4 py-6">Loading…</p>;
  if (state.kind === 'missing') {
    return <p className="px-4 py-6 text-neutral-300">This Movie Night is not available.</p>;
  }
  if (state.kind === 'failed') return <ErrorLine message={state.message} />;

  const night = state.data;
  const show = (next: Night) => setState({ kind: 'ready', data: next });
  const decided = night.state === 'scheduled' || night.state === 'live' || night.state === 'ended';
  const pageId = decided ? 'W-NIGHT-05' : 'W-NIGHT-04';
  return (
    <PageFrame testId={pageId}>
      <Header night={night} pageId={pageId} />
      {night.cancelled && (
        <p
          className="rounded border border-neutral-700 p-3 text-neutral-300"
          data-testid="W-NIGHT-04.cancelled"
        >
          {CANCEL_REASONS[night.cancelled]}
        </p>
      )}
      {night.state === 'voting' && <Voting night={night} now={now} reload={reload} />}
      {night.state === 'awaiting_pick' && <Pick night={night} reload={reload} />}
      {decided && night.winner && <Result night={night} now={now} winner={night.winner} />}
      <People night={night} now={now} reload={reload} />
      <Manage night={night} show={show} />
    </PageFrame>
  );
}

function Header({ night, pageId }: { night: Night; pageId: string }) {
  return (
    <header className="flex flex-col gap-1">
      <div className="flex items-center justify-between gap-2">
        <Link to={`/rooms/${night.room}`} className="text-sm text-rose-300 hover:underline">
          Back to the room
        </Link>
        {/* Not for whoever manages it, nor for its creator once it is closed (FR-02.11). */}
        {night.me.can_report && !night.me.can_manage && (
          <ReportMenu
            id={`${pageId}.more`}
            target={{ kind: 'movie_night', id: night.id }}
            // An untitled night is told apart by its start (#211 review).
            context={night.title ?? `Movie Night, ${when(night.starts_at)}`}
          />
        )}
      </div>
      <h1 className="text-2xl font-bold">{night.title ?? 'Movie Night'}</h1>
      <p className="text-neutral-300">
        Starts {when(night.starts_at)}
        {night.time_changed && (
          <span className="ml-2 rounded bg-amber-900/60 px-1.5 text-xs text-amber-200">
            Time changed
          </span>
        )}
      </p>
    </header>
  );
}

function Voting({ night, now, reload }: { night: Night; now: number; reload: () => void }) {
  const [error, setError] = useState<string | null>(null);
  const left = timeLeft(night.voting_deadline, now);
  const open = left !== null;
  const mayVote = open && night.me.participant;

  async function act(call: () => Promise<unknown>) {
    setError(null);
    try {
      await call();
      reload();
    } catch (failure) {
      setError(messageOf(failure));
    }
  }

  const base = `/api/movie-nights/${night.id}`;
  return (
    <div className="flex flex-col gap-3">
      <p className="text-sm text-neutral-300">
        <span>{`${night.finished_voters} of ${night.participant_count} voted`}</span>
        {' · '}
        <span>{open ? `Voting closes in ${left}` : 'Voting has closed.'}</span>
      </p>
      <ErrorLine message={error} />
      <ul className="flex flex-col gap-2" aria-label="Candidates">
        {night.candidates.map((candidate) => (
          <CandidateRow
            key={candidate.film.id}
            candidate={candidate}
            mayVote={mayVote}
            onVote={(yes) =>
              void act(() =>
                api(`${base}/votes/${candidate.film.id}`, { method: 'PUT', body: { yes } }),
              )
            }
          />
        ))}
      </ul>
      {mayVote && (
        <FilmSearch
          label="Add a film"
          action="Add"
          testId="W-NIGHT-04.add-film"
          onPick={(film) =>
            void act(() => api(`${base}/candidates`, { method: 'POST', body: { film: film.id } }))
          }
        />
      )}
    </div>
  );
}

function CandidateRow({
  candidate,
  mayVote,
  onVote,
}: {
  candidate: Candidate;
  mayVote: boolean;
  onVote: (yes: boolean) => void;
}) {
  const { film } = candidate;
  const source =
    candidate.source === 'suggested'
      ? 'Suggested for the group'
      : candidate.added_by
        ? `Added by ${candidate.added_by.username}`
        : candidate.added_by_name
          ? `Added by ${candidate.added_by_name}`
          : 'Added by a participant';
  return (
    <li
      data-testid={`W-NIGHT-04.candidate-${film.id}`}
      className="flex items-center gap-3 rounded border border-neutral-800 p-2"
    >
      <Poster film={film} />
      <div className="flex flex-1 flex-col">
        <span className="font-semibold">{film.title}</span>
        <span className="text-sm text-neutral-400">
          {filmFacts(film.release_year, film.runtime_minutes)}
        </span>
        <span className="text-xs text-neutral-400">{source}</span>
      </div>
      {mayVote && (
        <div className="flex gap-2">
          <button
            type="button"
            aria-label={`No to ${film.title}`}
            aria-pressed={candidate.my_vote === false}
            data-testid={`W-NIGHT-04.candidate-${film.id}.no`}
            className={`${buttonStyles.secondary} ${candidate.my_vote === false ? 'border-orange-400 text-orange-300' : ''}`}
            onClick={() => onVote(false)}
          >
            ✕ No
          </button>
          <button
            type="button"
            aria-label={`Yes to ${film.title}`}
            aria-pressed={candidate.my_vote === true}
            data-testid={`W-NIGHT-04.candidate-${film.id}.yes`}
            className={`${buttonStyles.secondary} ${candidate.my_vote === true ? 'border-emerald-400 text-emerald-300' : ''}`}
            onClick={() => onVote(true)}
          >
            ✓ Yes
          </button>
        </div>
      )}
    </li>
  );
}

/** V5: nobody said yes; the creator (or a room moderator once the creator left) picks. */
function Pick({ night, reload }: { night: Night; reload: () => void }) {
  const groupId = useId();
  const [chosen, setChosen] = useState<Candidate | null>(null);
  const [error, setError] = useState<string | null>(null);
  const creator = night.created_by?.username ?? night.created_by_name;

  async function pick() {
    if (!chosen) return;
    setError(null);
    try {
      await api(`/api/movie-nights/${night.id}/pick`, {
        method: 'POST',
        body: { film: chosen.film.id },
      });
      reload();
    } catch (failure) {
      setError(messageOf(failure));
    }
  }

  return (
    <div className="flex flex-col gap-3" data-testid="W-NIGHT-05.pick">
      <p className="text-neutral-200">{`Nobody said yes. ${creator} picks the film.`}</p>
      {night.me.can_pick && (
        <>
          <div role="radiogroup" aria-labelledby={groupId} className="flex flex-col gap-1">
            <span id={groupId} className="text-sm text-neutral-400">
              Pick the film
            </span>
            {night.candidates.map((candidate) => (
              <label key={candidate.film.id} className="flex items-center gap-2">
                <input
                  type="radio"
                  name={groupId}
                  data-testid={`W-NIGHT-05.pick-${candidate.film.id}`}
                  checked={chosen?.film.id === candidate.film.id}
                  onChange={() => setChosen(candidate)}
                />
                {candidate.film.title}{' '}
                <span className="text-sm text-neutral-400">
                  {filmFacts(candidate.film.release_year, null)}
                </span>
              </label>
            ))}
          </div>
          <ErrorLine message={error} />
          <button
            type="button"
            className={`${buttonStyles.primary} self-start`}
            disabled={!chosen}
            data-testid="W-NIGHT-05.pick-confirm"
            onClick={() => void pick()}
          >
            {chosen ? `Pick ${chosen.film.title}` : 'Pick a film'}
          </button>
        </>
      )}
    </div>
  );
}

/** FR-13.8, FR-13.9: the winner, the countdown and where to watch it. */
function Result({
  night,
  now,
  winner,
}: {
  night: Night;
  now: number;
  winner: Schemas['ScreeningFilm'];
}) {
  const [film] = useLoad<Schemas['FilmPageDto']>(`/api/films/${winner.id}`);
  const left = timeLeft(night.starts_at, now);
  const platforms = film.kind === 'ready' ? (film.data.details?.platforms ?? []) : [];
  return (
    <div className="flex gap-4 rounded border border-neutral-800 p-3">
      <Poster film={winner} size="w342" className="w-28" />
      <div className="flex flex-col gap-2">
        <span className="text-xs tracking-widest text-neutral-400 uppercase">
          {night.state === 'ended' ? 'Watched' : 'The votes are in'}
        </span>
        <h2 className="text-xl font-semibold">{winner.title}</h2>
        <span className="text-sm text-neutral-400">
          {filmFacts(winner.release_year, winner.runtime_minutes)}
        </span>
        {night.state === 'scheduled' && left && (
          <p role="timer" aria-live="off" data-testid="W-NIGHT-05.countdown" className="text-lg">
            Starts in {left}
          </p>
        )}
        {night.state === 'live' && <p className="font-semibold text-rose-300">Now playing</p>}
        {night.state === 'ended' && <p className="text-neutral-400">Ended</p>}
        {night.state !== 'ended' && platforms.length > 0 && (
          <div
            className="flex flex-wrap items-center gap-2"
            data-testid="W-NIGHT-05.where-to-watch"
          >
            <span className="text-xs tracking-widest text-neutral-400 uppercase">Watch on</span>
            {platforms.map((platform) => (
              <a
                key={platform.key}
                href={platform.search_url}
                target="_blank"
                rel="noopener noreferrer"
                aria-label={`${platform.name} (opens in a new tab)`}
                className={buttonStyles.secondary}
              >
                {platform.name}
              </a>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

function People({ night, now, reload }: { night: Night; now: number; reload: () => void }) {
  const [error, setError] = useState<string | null>(null);
  const [confirmLeave, setConfirmLeave] = useState(false);
  const open = night.state === 'voting' && timeLeft(night.voting_deadline, now) !== null;
  const path = `/api/movie-nights/${night.id}/participation`;

  async function send(method: 'PUT' | 'DELETE') {
    setError(null);
    setConfirmLeave(false);
    try {
      await api(path, { method });
      reload();
    } catch (failure) {
      setError(messageOf(failure));
    }
  }

  const count = night.participant_count;
  return (
    <div className="flex flex-col gap-2">
      <h2 className="text-sm font-semibold text-neutral-300">
        {count === 1 ? '1 participant' : `${count} participants`}
      </h2>
      <ul aria-label="Participants" className="flex flex-wrap gap-2">
        {night.participants.map((user) => (
          <li key={user.id} className="rounded bg-neutral-800 px-2 py-0.5 text-sm">
            <UserName user={user} />
          </li>
        ))}
      </ul>
      <ErrorLine message={error} />
      {open && !night.me.participant && (
        <button
          type="button"
          className={`${buttonStyles.primary} self-start`}
          data-testid="W-NIGHT-04.join"
          onClick={() => void send('PUT')}
        >
          Join
        </button>
      )}
      {open && night.me.participant && (
        <button
          type="button"
          className={`${buttonStyles.secondary} self-start`}
          data-testid="W-NIGHT-04.leave"
          onClick={() => (count === 1 ? setConfirmLeave(true) : void send('DELETE'))}
        >
          Leave
        </button>
      )}
      {night.state === 'voting' && !open && (
        <p className="text-sm text-neutral-400">Voting has closed.</p>
      )}
      {confirmLeave && (
        <ConfirmDialog
          title="Leave this Movie Night?"
          text="You're the last one, so it will be cancelled."
          confirm="Leave"
          testId="W-NIGHT-04.leave-dialog"
          onConfirm={() => void send('DELETE')}
          onClose={() => setConfirmLeave(false)}
        />
      )}
    </div>
  );
}

/** N6, N7: the creator and the room's moderators change the time or cancel before it is live. */
function Manage({ night, show }: { night: Night; show: (next: Night) => void }) {
  const [editing, setEditing] = useState(false);
  const [confirmCancel, setConfirmCancel] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [startsAt, setStartsAt] = useState(toLocalInput(night.starts_at));
  const [deadline, setDeadline] = useState(toLocalInput(night.voting_deadline));
  const startId = useId();
  const deadlineId = useId();
  const changeable =
    night.state === 'voting' || night.state === 'awaiting_pick' || night.state === 'scheduled';
  if (!night.me.can_manage || !changeable) return null;

  async function run(call: () => Promise<Night>) {
    setError(null);
    try {
      show(await call());
      setEditing(false);
      setConfirmCancel(false);
    } catch (failure) {
      setError(messageOf(failure));
      setConfirmCancel(false);
    }
  }

  function save() {
    const start = fromLocalInput(startsAt);
    const close = night.state === 'voting' ? fromLocalInput(deadline) : null;
    const now = Date.now();
    const past = (time: string | null) => time !== null && new Date(time).getTime() <= now;
    if (!start || (night.state === 'voting' && !close) || past(start) || past(close)) {
      setError('Pick a time in the future.');
      return;
    }
    if (close && new Date(close) >= new Date(start)) {
      setError('Voting has to close before the night starts.');
      return;
    }
    void run(() =>
      api<Night>(`/api/movie-nights/${night.id}`, {
        method: 'PATCH',
        body: { starts_at: start, voting_deadline: close },
      }),
    );
  }

  return (
    <div className="flex flex-col gap-2 border-t border-neutral-800 pt-3">
      <ErrorLine message={error} />
      {editing ? (
        <div className="flex flex-col gap-2" data-testid="W-NIGHT-04.change-time">
          <label htmlFor={startId} className="text-sm text-neutral-300">
            Starts
          </label>
          <input
            id={startId}
            type="datetime-local"
            className={fieldStyle}
            value={startsAt}
            onChange={(event) => setStartsAt(event.target.value)}
          />
          {night.state === 'voting' && (
            <>
              <label htmlFor={deadlineId} className="text-sm text-neutral-300">
                Voting closes
              </label>
              <input
                id={deadlineId}
                type="datetime-local"
                className={fieldStyle}
                value={deadline}
                onChange={(event) => setDeadline(event.target.value)}
              />
            </>
          )}
          <div className="flex gap-2">
            <button type="button" className={buttonStyles.primary} onClick={save}>
              Save time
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
            data-testid="W-NIGHT-04.change-time-open"
            onClick={() => setEditing(true)}
          >
            Change time
          </button>
          <button
            type="button"
            className={buttonStyles.danger}
            data-testid="W-NIGHT-04.cancel"
            onClick={() => setConfirmCancel(true)}
          >
            Cancel night
          </button>
        </div>
      )}
      {confirmCancel && (
        <ConfirmDialog
          title="Cancel this Movie Night?"
          text="Participants will be told."
          confirm="Cancel night"
          testId="W-NIGHT-04.cancel-dialog"
          onConfirm={() =>
            void run(() =>
              api<Night>(`/api/movie-nights/${night.id}/cancel`, { method: 'POST', body: {} }),
            )
          }
          onClose={() => setConfirmCancel(false)}
        />
      )}
    </div>
  );
}
