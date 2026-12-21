import { useState } from 'react';
import { api } from '../../api/client.ts';
import { Button, DateTimeField, Dialog } from '../../design/index.ts';
import {
  formProblem,
  MAX_CANDIDATES,
  messageOf,
  type Night,
  NIGHT_DAYS,
  nightPath,
  retryAt,
} from './data.ts';
import { FilmLine, FilmSearch } from './forms.tsx';
import { fromLocalInput, horizonEnd, toLocalInput } from './format.ts';
import { FormError } from './parts.tsx';
import { nightTimeProblems } from './rules.ts';

/**
 * Add a film (W-NIGHT-04.add-*, FR-13.4): search the catalogue; a film already on the list
 * says so and cannot be added again, and the counter shows how many more fit. `onAdded`
 * reloads the night.
 */
export function AddFilmDialog({
  night,
  onClose,
  onAdded,
}: {
  night: Night;
  onClose: () => void;
  onAdded: () => void;
}) {
  const [added, setAdded] = useState<number[]>([]);
  const [busy, setBusy] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [limited, setLimited] = useState<number | null>(null);
  const onList = new Set([...night.candidates.map((c) => c.film.id), ...added]);
  const total =
    night.candidates.length +
    added.filter((id) => !night.candidates.some((c) => c.film.id === id)).length;
  const full = total >= MAX_CANDIDATES;
  const left = MAX_CANDIDATES - total;

  async function add(film: number) {
    setBusy(film);
    setError(null);
    try {
      await api(`${nightPath(night.id)}/candidates`, { method: 'POST', body: { film } });
      setAdded((current) => [...current, film]);
      onAdded();
    } catch (failure) {
      const until = retryAt(failure);
      if (until) setLimited(until);
      else setError(messageOf(failure));
    } finally {
      setBusy(null);
    }
  }

  return (
    <Dialog
      title="Add a film"
      onClose={onClose}
      testId="W-NIGHT-04.add-dialog"
      size="l"
      actions={
        <Button variant="secondary" testId="W-NIGHT-04.add-dialog.done" onClick={onClose}>
          Done
        </Button>
      }
    >
      <div className="flex flex-col gap-4">
        <FilmSearch
          testId="W-NIGHT-04.add-dialog"
          action={(film) => {
            const there = onList.has(film.id);
            return (
              <div className="flex items-center gap-3 rounded-m p-2">
                <FilmLine film={film} note={there ? 'already a candidate' : undefined} />
                <Button
                  variant="secondary"
                  size="s"
                  testId={`W-NIGHT-04.add-dialog.add-${film.id}`}
                  aria-disabled={there || full || undefined}
                  loading={busy === film.id}
                  loadingLabel="Adding"
                  rateLimitedUntil={limited}
                  title={
                    there
                      ? 'Already a candidate.'
                      : full
                        ? 'The list is full (10 films).'
                        : undefined
                  }
                  onClick={() => {
                    if (!there && !full) void add(film.id);
                  }}
                >
                  {there ? 'Added' : 'Add'}
                </Button>
              </div>
            );
          }}
        />
        <p className="type-body-m text-text-secondary" aria-live="polite">
          {full
            ? 'The list is full (10 films). Votes decide from here.'
            : `Candidates: ${total} / ${MAX_CANDIDATES}.${left === 1 ? ' One more can be added.' : ''}`}
        </p>
        <FormError message={error} testId="W-NIGHT-04.add-dialog.error" />
      </div>
    </Dialog>
  );
}

/**
 * Change time (creator and room moderators, FR-13.10): the start and, while voting is open, the
 * deadline, starting from the night as it is now (UI-146). Participants are told; the card shows
 * "Time changed". `onSaved` gets the changed night.
 */
export function ChangeTimeDialog({
  night,
  onClose,
  onSaved,
}: {
  night: Night;
  onClose: () => void;
  onSaved: (night: Night) => void;
}) {
  const voting = night.state === 'voting';
  const [starts, setStarts] = useState(() => toLocalInput(night.starts_at));
  const [deadline, setDeadline] = useState(() => toLocalInput(night.voting_deadline));
  const [problems, setProblems] = useState<{ start?: string; deadline?: string; form?: string }>(
    {},
  );
  const [busy, setBusy] = useState(false);
  const [limited, setLimited] = useState<number | null>(null);

  async function save() {
    const found = nightTimeProblems(starts, voting ? deadline : null);
    if (found.start || found.deadline) {
      setProblems(found);
      return;
    }
    setBusy(true);
    setProblems({});
    try {
      const changed = await api<Night>(nightPath(night.id), {
        method: 'PATCH',
        body: voting
          ? { starts_at: fromLocalInput(starts), voting_deadline: fromLocalInput(deadline) }
          : { starts_at: fromLocalInput(starts) },
      });
      onSaved(changed);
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
    <Dialog
      title="Change time"
      onClose={onClose}
      testId="W-NIGHT-04.change-time"
      description="Participants will be told about the new time."
      actions={
        <>
          <Button variant="secondary" onClick={onClose} testId="W-NIGHT-04.change-time.cancel">
            Cancel
          </Button>
          <Button
            variant="primary"
            loading={busy}
            loadingLabel="Saving"
            rateLimitedUntil={limited}
            testId="W-NIGHT-04.change-time.save"
            onClick={() => void save()}
          >
            Save
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-5">
        <DateTimeField
          label="Starts"
          value={starts}
          onChange={(value) => {
            setStarts(value);
            setProblems({});
          }}
          min={new Date()}
          max={horizonEnd(NIGHT_DAYS)}
          error={problems.start}
          testId="W-NIGHT-04.change-time.starts"
        />
        {voting && (
          <DateTimeField
            label="Voting closes"
            value={deadline}
            onChange={(value) => {
              setDeadline(value);
              setProblems({});
            }}
            min={new Date()}
            max={horizonEnd(NIGHT_DAYS)}
            error={problems.deadline}
            testId="W-NIGHT-04.change-time.deadline"
          />
        )}
        <FormError message={problems.form ?? null} testId="W-NIGHT-04.change-time.error" />
      </div>
    </Dialog>
  );
}
