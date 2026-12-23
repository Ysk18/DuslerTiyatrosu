import { useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate, useParams, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  Banner,
  Button,
  Confirmation,
  cx,
  ErrorState,
  FilmLink,
  Icon,
  NotFound,
  useLayout,
  UserLink,
  useRetryWhenOnline,
  useToast,
} from '../../design/index.ts';
import SafetyMenu from '../../safety/SafetyMenu.tsx';
import { NightTimelineCard } from './cards.tsx';
import {
  cancelBody,
  type Candidate,
  MAX_CANDIDATES,
  messageOf,
  type Night,
  nightCancelText,
  nightName,
  nightPath,
  sourceOf,
  useIsCreator,
  useLiveReload,
  useLoad,
  useMe,
  useNow,
  useRoomContext,
  votePath,
  votingOpen,
} from './data.ts';
import { count } from './format.ts';
import { AddFilmDialog, ChangeTimeDialog } from './nightDialogs.tsx';
import { MyVote, NightResult } from './NightResult.tsx';
import {
  BackToRoom,
  CancelNote,
  CancelNoteField,
  DetailSkeleton,
  FilmPoster,
  FormError,
  GuestScreen,
  PeopleChips,
  SectionLabel,
  StageGlow,
} from './parts.tsx';
import { VotingStage } from './VotingStage.tsx';

// The voting stage and the results are drawn on the dark red stage: no top bar, the small sidebar
// (W-NIGHT-04.voting-stage, W-NIGHT-05); voting on a phone has the whole screen (.voting-phone).
const STAGE_SHELL = { topBar: false, sidebar: 'collapsed' as const, bleed: true };
const PHONE_STAGE_SHELL = { bare: true };

/**
 * W-NIGHT-04 and W-NIGHT-05 · a Movie Night (`/movie-nights/:id`): while voting, the card, who
 * is going, the candidates with my votes and the voting stage (`?vote=1`); then the result:
 * the creator's pick, tonight's film with the countdown and where to watch it, live, ended.
 * Guests are asked to log in; a night I cannot see (not a member, blocked) is not found.
 */
export default function NightPage() {
  const { nightId = '' } = useParams();
  const session = useSession();
  if (session.status === 'anonymous') {
    return <GuestScreen what="Movie Night" testId="W-NIGHT-04.guest" />;
  }
  if (session.status !== 'authenticated') return <DetailSkeleton testId="W-NIGHT-04.loading" />;
  return <NightLoader key={nightId} nightId={nightId} />;
}

function NightLoader({ nightId }: { nightId: string }) {
  const [load, reload, set] = useLoad<Night>(nightPath(nightId));
  useLiveReload('screenings.night_updated', nightId, reload);
  const night = load.kind === 'ready' ? load.data : null;
  const [context] = useRoomContext(night?.room ?? null);
  const [search, setSearch] = useSearchParams();
  const now = useNow(15_000);
  const staging =
    night !== null && search.get('vote') !== null && night.me.participant && votingOpen(night, now);

  const roomId = night?.room ?? null;
  const result = night !== null && night.state !== 'voting' && night.state !== 'cancelled';
  const phone = useLayout() === 'phone';
  const shell = useMemo(
    () =>
      staging
        ? phone
          ? PHONE_STAGE_SHELL
          : STAGE_SHELL
        : result
          ? STAGE_SHELL
          : { appBar: { title: 'Movie Night', backTo: roomId ? paths.room(roomId) : undefined } },
    [staging, result, phone, roomId],
  );
  useShellOptions(shell);

  // The stage takes the page's place, so closing it gives the focus back to the button that
  // opened it, or to Vote when it was opened from the room (WSO-032).
  const root = useRef<HTMLDivElement>(null);
  const opener = useRef('W-NIGHT-04.vote');
  const staged = useRef(false);
  useEffect(() => {
    if (staged.current && !staging) {
      const button = root.current?.querySelector<HTMLElement>(`[data-testid="${opener.current}"]`);
      (button ?? root.current)?.focus();
    }
    staged.current = staging;
  }, [staging]);

  if (load.kind === 'missing') return <NotFound />;
  if (load.kind === 'failed') {
    return <ErrorState variant="page" onRetry={reload} testId="W-NIGHT-04.error" />;
  }
  if (!night) return <DetailSkeleton testId="W-NIGHT-04.loading" />;
  const label = context.kind === 'ready' ? context.data.label : null;

  if (staging) {
    return (
      <VotingStage
        night={night}
        onClose={() => {
          setSearch({}, { replace: true });
          reload();
        }}
      />
    );
  }
  if (result) {
    return (
      <div
        ref={root}
        tabIndex={-1}
        data-testid="W-NIGHT-05"
        className="relative flex min-h-dvh w-full flex-1 flex-col overflow-hidden px-4 py-4 outline-none tablet:px-8 laptop:py-6"
      >
        <StageGlow />
        <div
          className={cx(
            'relative mx-auto flex w-full flex-1 flex-col gap-6',
            night.winner ? 'max-w-240' : 'max-w-150',
          )}
        >
          <NightHeader night={night} label={label} testId="W-NIGHT-05" stage />
          <div className={cx('flex flex-col gap-6', night.winner && 'my-auto')}>
            <NightResult night={night} onChanged={reload} />
          </div>
          <ManageNight night={night} onSaved={set} />
        </div>
      </div>
    );
  }
  return (
    <div
      ref={root}
      tabIndex={-1}
      onFocusCapture={(event) => {
        const id = (event.target as HTMLElement).dataset.testid;
        if (id === 'W-NIGHT-04.vote' || id === 'W-NIGHT-04.vote-stage') opener.current = id;
      }}
      data-testid="W-NIGHT-04"
      className="mx-auto flex w-full max-w-180 flex-col gap-6 py-4 outline-none laptop:py-6"
    >
      <NightHeader night={night} label={label} testId="W-NIGHT-04" />
      <NightDetail night={night} reload={reload} set={set} />
    </div>
  );
}

function NightHeader({
  night,
  label,
  testId,
  stage = false,
}: {
  night: Night;
  label: string | null;
  testId: string;
  /** On the stage there is no app bar, so its way back shows on every width. */
  stage?: boolean;
}) {
  const navigate = useNavigate();
  const toast = useToast();
  const reportable = night.me.can_report && !night.me.can_manage;
  return (
    <header className="flex items-start justify-between gap-3">
      <div className="flex min-w-0 flex-col">
        <span className={cx(!stage && 'hidden laptop-compact:block')}>
          <BackToRoom roomId={night.room} testId={`${testId}.back`} />
        </span>
        {label && (
          <p className="type-mono-s font-semibold text-accent-text [overflow-wrap:anywhere]">
            {label}
          </p>
        )}
      </div>
      {reportable && (
        <SafetyMenu
          id={`${testId}.more`}
          reportLabel="Report Movie Night"
          report={{
            target: { kind: 'movie_night', id: night.id },
            context: nightName(night),
          }}
          onBlocked={(username) => {
            toast.show({ message: `You blocked @${username}.` });
            void navigate(paths.room(night.room));
          }}
        />
      )}
    </header>
  );
}

function NightDetail({
  night,
  reload,
  set,
}: {
  night: Night;
  reload: () => void;
  set: (night: Night) => void;
}) {
  const me = useMe();
  const now = useNow(15_000);
  const open = votingOpen(night, now);
  const [dialog, setDialog] = useState<null | 'leave' | 'add'>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // "Couldn't reach Solaris" is true until the night is read again (WSO-045); a refusal ("Voting
  // has closed.") stays until the next try.
  const [unreached, setUnreached] = useState<Night | null>(null);
  const shownError = unreached && unreached !== night ? null : error;
  const latest = useRef(night);
  useEffect(() => {
    latest.current = night;
  }, [night]);
  function failed(failure: unknown, at: Night) {
    setError(messageOf(failure));
    setUnreached(failure instanceof ApiError && failure.code === 'network' ? at : null);
  }
  useRetryWhenOnline(shownError !== null && unreached !== null, reload);
  const cancelled = night.state === 'cancelled';
  const participant = night.me.participant;
  const voted = night.candidates.filter((c) => c.my_vote !== null && c.my_vote !== undefined);
  const full = night.candidates.length >= MAX_CANDIDATES;

  async function leave() {
    setBusy(true);
    setError(null);
    try {
      await api(`${nightPath(night.id)}/participation`, { method: 'DELETE' });
      setDialog(null);
      reload();
    } catch (failure) {
      failed(failure, latest.current);
    } finally {
      setBusy(false);
    }
  }

  async function vote(candidate: Candidate, yes: boolean) {
    if (candidate.my_vote === yes) return;
    const withVote = (at: Night, vote: boolean | null) => ({
      ...at,
      candidates: at.candidates.map((c) =>
        c.film.id === candidate.film.id ? { ...c, my_vote: vote } : c,
      ),
    });
    set(withVote(night, yes));
    setError(null);
    try {
      await api(`${nightPath(night.id)}/votes/${candidate.film.id}`, {
        method: 'PUT',
        body: { yes },
      });
    } catch (failure) {
      // Not stored, so it is not shown as mine; the night is read again when that can work.
      const without = withVote(latest.current, candidate.my_vote ?? null);
      set(without);
      failed(failure, without);
      if (failure instanceof ApiError && failure.code === 'network') return;
    }
    reload();
  }

  return (
    <>
      {cancelled && (
        <Banner
          variant="inline"
          tone="neutral"
          icon="event_busy"
          title="This Movie Night was cancelled."
          testId="W-NIGHT-04.cancelled"
        >
          <div className="flex flex-col gap-2">
            {nightCancelText(night)}
            <CancelNote item={night} testId="W-NIGHT-04.cancelled.cancel-note" />
          </div>
        </Banner>
      )}
      <NightTimelineCard
        night={night}
        testId="W-NIGHT-04.card"
        actionsId="W-NIGHT-04"
        showDetails={false}
        headingLevel={2}
        onChanged={reload}
        extraActions={
          participant && open ? (
            <Button
              variant="secondary"
              testId="W-NIGHT-04.leave"
              onClick={() => setDialog('leave')}
            >
              Leave
            </Button>
          ) : null
        }
      />
      <FormError message={shownError} testId="W-NIGHT-04.error-line" />

      {!cancelled && (
        <section aria-labelledby="night-people" className="flex flex-col gap-3">
          <SectionLabel
            id="night-people"
            aside={`${night.finished_voters} OF ${night.participant_count} VOTED`}
          >
            {night.participant_count} GOING
          </SectionLabel>
          <PeopleChips
            users={night.participants}
            me={me}
            creatorId={night.created_by?.id}
            voted={new Set(night.finished_voter_ids)}
            testId="W-NIGHT-04.people"
            label="Who is going"
          />
        </section>
      )}

      <section aria-labelledby="night-candidates" className="flex flex-col gap-3">
        <SectionLabel id="night-candidates" aside={participant ? 'YOUR VOTES' : undefined}>
          {`CANDIDATES · ${night.candidates.length} / ${MAX_CANDIDATES}`}
        </SectionLabel>
        {!cancelled && (
          <p className="type-body-m text-text-secondary">
            {full
              ? 'The list is full (10 films). Votes decide from here.'
              : 'Suggestions nobody has voted on are refreshed when someone joins or leaves. Voted and added films stay.'}
          </p>
        )}
        {participant && !cancelled && (
          <p className="type-label-m text-text-tertiary">
            You voted on {voted.length} of {count(night.candidates.length, 'film')}
          </p>
        )}
        <ul className="flex flex-col">
          {night.candidates.map((candidate) => (
            <CandidateRow
              key={candidate.film.id}
              candidate={candidate}
              canVote={participant && open}
              showVote={participant}
              onVote={(yes) => void vote(candidate, yes)}
            />
          ))}
        </ul>
      </section>

      {!cancelled && (
        <div className="flex flex-wrap gap-3">
          {participant && open && (
            <Button
              variant="secondary"
              icon="add"
              disabledReason={full ? 'The list is full (10 films).' : null}
              testId="W-NIGHT-04.add-film"
              onClick={() => setDialog('add')}
            >
              Add a film
            </Button>
          )}
          {participant && open && night.candidates.length > 0 && <ButtonLinkVote night={night} />}
        </div>
      )}
      <ManageNight night={night} onSaved={set} />

      {dialog === 'leave' && (
        <Confirmation
          title="Leave this Movie Night?"
          text={
            night.participant_count <= 1
              ? "You're the last one, so it will be cancelled."
              : 'You can join again while voting is open.'
          }
          confirmLabel="Leave"
          destructive={night.participant_count <= 1}
          busy={busy}
          testId="W-NIGHT-04.leave-dialog"
          cancelTestId="W-NIGHT-04.leave-dialog.cancel"
          confirm={{ testId: 'W-NIGHT-04.leave-dialog.confirm' }}
          onConfirm={() => void leave()}
          onCancel={() => setDialog(null)}
        >
          <FormError message={shownError} />
        </Confirmation>
      )}
      {dialog === 'add' && (
        <AddFilmDialog night={night} onClose={() => setDialog(null)} onAdded={reload} />
      )}
    </>
  );
}

function ButtonLinkVote({ night }: { night: Night }) {
  const navigate = useNavigate();
  return (
    <Button
      variant="primary"
      icon="how_to_vote"
      testId="W-NIGHT-04.vote-stage"
      onClick={() => void navigate(votePath(paths.night(night.id)))}
    >
      Vote
    </Button>
  );
}

function CandidateRow({
  candidate,
  canVote,
  showVote,
  onVote,
}: {
  candidate: Candidate;
  canVote: boolean;
  showVote: boolean;
  onVote: (yes: boolean) => void;
}) {
  const film = candidate.film;
  const source = sourceOf(candidate);
  const id = `W-NIGHT-04.candidate-${film.id}`;
  return (
    <li
      data-testid={id}
      className="flex items-center gap-3 border-b border-outline-subtle py-2.5 last:border-b-0"
    >
      <FilmPoster film={film} size="w92" className="w-9 rounded-xs aspect-poster" />
      <div className="flex min-w-0 flex-1 flex-col">
        <FilmLink
          id={film.id}
          className="inline-block py-1.5 type-title-m text-text-primary [overflow-wrap:anywhere] hover:underline"
        >
          {film.title}
        </FilmLink>
        <span className="type-body-m text-text-tertiary">
          {source.text}
          {source.username && (
            <>
              {' '}
              <UserLink username={source.username} className="inline-block py-2 hover:underline">
                @{source.username}
              </UserLink>
            </>
          )}
        </span>
      </div>
      {canVote ? (
        <div
          role="group"
          aria-label={`Your vote on ${film.title}`}
          className="flex shrink-0 gap-1.5"
        >
          <VoteToggle
            yes={false}
            pressed={candidate.my_vote === false}
            testId={`${id}.no`}
            onClick={() => onVote(false)}
          />
          <VoteToggle
            yes
            pressed={candidate.my_vote === true}
            testId={`${id}.yes`}
            onClick={() => onVote(true)}
          />
        </div>
      ) : (
        showVote && <MyVote vote={candidate.my_vote} />
      )}
    </li>
  );
}

function VoteToggle({
  yes,
  pressed,
  testId,
  onClick,
}: {
  yes: boolean;
  pressed: boolean;
  testId: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={pressed}
      data-testid={testId}
      onClick={onClick}
      className={cx(
        'inline-flex h-11 items-center gap-1 rounded-full border px-3 type-label-m transition-colors duration-fast',
        pressed
          ? yes
            ? 'border-success-text/50 bg-success-container text-success-text'
            : 'border-danger-text/50 bg-danger-container text-danger-text'
          : 'border-outline-subtle text-text-secondary hover:bg-surface-2',
      )}
    >
      <Icon name={yes ? 'thumb_up' : 'thumb_down'} size={14} />
      {yes ? 'Yes' : 'No'}
    </button>
  );
}

/** Change time and Cancel night, for the creator and room moderators (FR-13.10). */
function ManageNight({ night, onSaved }: { night: Night; onSaved: (night: Night) => void }) {
  const [dialog, setDialog] = useState<null | 'time' | 'cancel'>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState('');
  const creator = useIsCreator(night);
  const changeable = ['voting', 'awaiting_pick', 'scheduled'].includes(night.state);
  if (!night.me.can_manage || !changeable) return null;

  async function cancel() {
    setBusy(true);
    setError(null);
    try {
      const cancelled = await api<Night>(`${nightPath(night.id)}/cancel`, {
        method: 'POST',
        body: cancelBody(creator ? note : ''),
      });
      setDialog(null);
      // The answer is the cancelled night; the room's live frame reloads it for everyone else.
      onSaved(cancelled);
    } catch (failure) {
      setError(messageOf(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="flex flex-wrap gap-3 border-t border-outline-subtle pt-5">
      {night.state !== 'awaiting_pick' && (
        <Button
          variant="secondary"
          icon="schedule"
          testId="W-NIGHT-04.change-time-open"
          onClick={() => setDialog('time')}
        >
          Change time
        </Button>
      )}
      <Button variant="destructive" testId="W-NIGHT-04.cancel" onClick={() => setDialog('cancel')}>
        Cancel night
      </Button>
      {dialog === 'time' && (
        <ChangeTimeDialog
          night={night}
          onClose={() => setDialog(null)}
          onSaved={(changed) => {
            setDialog(null);
            onSaved(changed);
          }}
        />
      )}
      {dialog === 'cancel' && (
        <Confirmation
          title="Cancel this Movie Night?"
          text="Participants will be told."
          confirmLabel="Cancel night"
          cancelLabel="Keep it"
          destructive
          busy={busy}
          testId="W-NIGHT-04.cancel-dialog"
          cancelTestId="W-NIGHT-04.cancel-dialog.cancel"
          confirm={{ testId: 'W-NIGHT-04.cancel-dialog.confirm' }}
          onConfirm={() => void cancel()}
          onCancel={() => setDialog(null)}
        >
          {creator && (
            <CancelNoteField
              value={note}
              onChange={setNote}
              testId="W-NIGHT-04.cancel-dialog.note"
            />
          )}
          <FormError message={error} />
        </Confirmation>
      )}
    </div>
  );
}
