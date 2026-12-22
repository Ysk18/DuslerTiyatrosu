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
  Skeleton,
  TextField,
} from '../../design/index.ts';
import {
  formProblem,
  messageOf,
  type Night,
  NIGHT_DAYS,
  retryAt,
  type RoomContext,
  TITLE_MAX,
  useRoomContext,
} from './data.ts';
import { FormPanel } from './forms.tsx';
import { fromLocalInput, horizonEnd, optional, toLocalInput } from './format.ts';
import { FormError } from './parts.tsx';
import { defaultDeadline, defaultStart, nightTimeProblems } from './rules.ts';

/**
 * W-NIGHT-03 · Create Movie Night (FR-13.1): an optional title, the start and the voting
 * deadline (the evening before at 23:00 until moved), in the room's words. The room is read
 * first: one I cannot see is not found (UI-144). Create opens the new night.
 */
export default function CreateNightPage() {
  const { roomId = '' } = useParams();
  const [context, retry] = useRoomContext(roomId);
  const shell = useMemo(
    () => ({ appBar: { title: 'New Movie Night', backTo: paths.room(roomId) } }),
    [roomId],
  );
  useShellOptions(shell);

  if (context.kind === 'missing') return <NotFound />;
  if (context.kind === 'failed') {
    return <ErrorState variant="page" onRetry={retry} testId="W-NIGHT-03.error" />;
  }
  if (context.kind === 'loading') return <FormSkeleton />;
  return <NightForm key={roomId} roomId={roomId} context={context.data} />;
}

function NightForm({ roomId, context }: { roomId: string; context: RoomContext }) {
  const navigate = useNavigate();
  const [title, setTitle] = useState('');
  const [starts, setStarts] = useState(() => toLocalInput(defaultStart()));
  const [deadline, setDeadline] = useState(() => toLocalInput(defaultDeadline(defaultStart())));
  const [deadlineMoved, setDeadlineMoved] = useState(false);
  const [problems, setProblems] = useState<{ start?: string; deadline?: string; form?: string }>(
    {},
  );
  const [busy, setBusy] = useState(false);
  const [limited, setLimited] = useState<number | null>(null);

  function changeStart(value: string) {
    setStarts(value);
    setProblems({});
    const start = fromLocalInput(value);
    // The default deadline follows the start until it is moved by hand.
    if (start && !deadlineMoved) setDeadline(toLocalInput(defaultDeadline(new Date(start))));
  }

  async function create() {
    const found = nightTimeProblems(starts, deadline);
    if (found.start || found.deadline) {
      setProblems(found);
      return;
    }
    setBusy(true);
    setProblems({});
    try {
      const night = await api<Night>('/api/movie-nights', {
        method: 'POST',
        body: {
          room: roomId,
          title: optional(title),
          starts_at: fromLocalInput(starts),
          voting_deadline: fromLocalInput(deadline),
        },
      });
      void navigate(paths.night(night.id));
    } catch (failure) {
      const until = retryAt(failure);
      if (until) setLimited(until);
      else {
        const problem = formProblem(messageOf(failure));
        setProblems(
          problem.field === 'start'
            ? { start: problem.text }
            : problem.field === 'deadline'
              ? { deadline: problem.text }
              : { form: problem.text },
        );
      }
      setBusy(false);
    }
  }

  return (
    <FormPanel
      testId="W-NIGHT-03"
      eyebrow={context.label}
      title="New Movie Night"
      closeTo={paths.room(roomId)}
      onSubmit={() => void create()}
      actions={
        <>
          <ButtonLink to={paths.room(roomId)} variant="ghost" testId="W-NIGHT-03.cancel">
            Cancel
          </ButtonLink>
          <Button
            type="submit"
            variant="primary"
            loading={busy}
            loadingLabel="Creating"
            rateLimitedUntil={limited}
            testId="W-NIGHT-03.create"
          >
            Create
          </Button>
        </>
      }
    >
      <p className="type-body-m text-text-secondary">
        {context.direct && context.other
          ? `Only you and ${context.other} can see and join this Movie Night.`
          : 'Everyone in the room can join, suggest films and vote until the deadline.'}
      </p>
      <TextField
        label="Title (optional)"
        placeholder="Movie Night"
        value={title}
        onChange={setTitle}
        counterLimit={TITLE_MAX}
        testId="W-NIGHT-03.title"
      />
      <div className="flex flex-col gap-5">
        <DateTimeField
          label="Starts"
          value={starts}
          onChange={changeStart}
          min={new Date()}
          max={horizonEnd(NIGHT_DAYS)}
          error={problems.start}
          testId="W-NIGHT-03.starts"
        />
        <DateTimeField
          label="Voting closes"
          value={deadline}
          onChange={(value) => {
            setDeadline(value);
            setDeadlineMoved(true);
            setProblems({});
          }}
          min={new Date()}
          max={horizonEnd(NIGHT_DAYS)}
          error={problems.deadline}
          hint={deadlineMoved ? undefined : 'Default: the evening before, 23:00'}
          testId="W-NIGHT-03.deadline"
        />
      </div>
      <FormError message={problems.form ?? null} testId="W-NIGHT-03.form-error" />
    </FormPanel>
  );
}

export function FormSkeleton() {
  return (
    <div className="flex justify-center py-10" aria-busy="true">
      <p role="status" className="sr-only">
        Loading…
      </p>
      <Skeleton className="h-112 w-full max-w-140 rounded-sheet" />
    </div>
  );
}
