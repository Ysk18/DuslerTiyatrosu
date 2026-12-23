import { useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import { DateTimeField, ErrorState, TextField } from '../../design/index.ts';
import {
  formProblem,
  MAX_CANDIDATES,
  messageOf,
  type Night,
  NIGHT_DAYS,
  retryAt,
  type RoomContext,
  TITLE_MAX,
  useRoomContext,
} from './data.ts';
import { FormDialog, FormNotice } from './forms.tsx';
import { fromLocalInput, horizonEnd, optional, toLocalInput } from './format.ts';
import { FormError } from './parts.tsx';
import { defaultDeadline, defaultStart, nightTimeProblems } from './rules.ts';

/**
 * W-NIGHT-03 · Create Movie Night (FR-13.1): an optional title, the start and the voting
 * deadline (the evening before at 23:00 until moved), in a dialog over the room (WSO-040). A room
 * I cannot see is not found, by the page behind it (UI-144). Create opens the new night.
 */
export default function CreateNightPage() {
  const { roomId = '' } = useParams();
  const [context, retry] = useRoomContext(roomId);

  // The room behind says it is not found; the form waits for the room's name and kind.
  if (context.kind === 'missing' || context.kind === 'loading') return null;
  if (context.kind === 'failed') {
    return (
      <FormNotice testId="W-NIGHT-03.error" title="New Movie Night" roomId={roomId}>
        <ErrorState onRetry={retry} />
      </FormNotice>
    );
  }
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
      void navigate(paths.night(night.id), { replace: true });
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
    <FormDialog
      testId="W-NIGHT-03"
      room={context.label}
      roomId={roomId}
      title="New Movie Night"
      verb="Create Movie Night"
      busy={busy}
      limitedUntil={limited}
      onSubmit={() => void create()}
    >
      <TextField
        label="Title · optional"
        placeholder="Movie Night"
        value={title}
        onChange={setTitle}
        counterLimit={TITLE_MAX}
        alwaysCount
        testId="W-NIGHT-03.title"
      />
      <div className="flex flex-col gap-4">
        <DateTimeField
          label="Film starts"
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
      <p className="type-body-m text-text-tertiary">
        We&apos;ll suggest up to 5 films for this group. When someone joins or leaves, suggestions
        nobody has voted on are refreshed; voted ones and added films stay. Up to {MAX_CANDIDATES}{' '}
        in total.
      </p>
      <FormError message={problems.form ?? null} testId="W-NIGHT-03.form-error" />
    </FormDialog>
  );
}
