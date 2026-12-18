import { useRef, useState } from 'react';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { Banner, Button, cx, Dialog, Icon, ReasonChip, TextField } from '../../../design/index.ts';
import { formatLongDateTime } from '../adminData.ts';
import { messageOf } from '../load.ts';
import { Effects } from '../parts.tsx';
import {
  type Decision,
  KIND_ICONS,
  KIND_NOUNS,
  paths,
  type QueueItem,
  REPORT_REASONS,
  type ReportReason,
} from '../moderationData.ts';

/** Longest explanation for the author (the server's `DECISION_DETAILS_MAX`). */
const DETAILS_MAX = 500;
const DAY = 24 * 60 * 60 * 1000;

/** Who and what the dialog is about: "List by @mertkaya". */
function Who({ item }: { item: QueueItem }) {
  return (
    <div className="flex items-center gap-3 rounded-m bg-surface-2 p-3">
      <Icon
        name={KIND_ICONS[item.target.kind]}
        size={20}
        className="shrink-0 text-text-secondary"
      />
      <p className="min-w-0 type-label-l [overflow-wrap:anywhere] text-text-primary">
        {KIND_NOUNS[item.target.kind].replace(/^\w/, (c) => c.toUpperCase())} by @{item.author_name}
      </p>
    </div>
  );
}

function Reasons({
  name,
  value,
  onChange,
  testId,
  error,
}: {
  name: string;
  value: ReportReason | null;
  onChange: (reason: ReportReason) => void;
  testId: string;
  error: string | null;
}) {
  return (
    <fieldset
      className="flex flex-col gap-2"
      aria-describedby={error ? `${name}-error` : undefined}
    >
      <legend className="mb-2 type-label-l text-text-secondary">
        Reason <span className="text-text-tertiary">· required</span>
      </legend>
      <div role="radiogroup" className="flex flex-wrap gap-2">
        {REPORT_REASONS.map(([reason, label]) => (
          <ReasonChip
            key={reason}
            name={name}
            value={reason}
            label={label}
            checked={value === reason}
            onChange={() => onChange(reason)}
            testId={`${testId}.reason-${reason.replace(/_/g, '-')}`}
          />
        ))}
      </div>
      {error && (
        <p id={`${name}-error`} role="alert" className="type-body-m text-danger-text">
          {error}
        </p>
      )}
    </fieldset>
  );
}

/** What removing a `kind` does, and the verb on the button. */
function removal(item: QueueItem): { text: string; confirm: string } {
  const noun = KIND_NOUNS[item.target.kind];
  if (item.target.kind === 'movie_night') {
    return {
      text: 'Removing it cancels the night. The participants are told it was cancelled; the creator is told it broke the community rules, with your reason.',
      confirm: 'Remove and cancel night',
    };
  }
  if (item.target.kind === 'film_event') {
    return {
      text: 'Removing it cancels the event. The people going are told it was cancelled; the creator is told it broke the community rules, with your reason.',
      confirm: 'Remove and cancel event',
    };
  }
  if (item.target.kind === 'user') {
    return {
      text: 'Their display name, bio and photo are cleared. The account stays. They are told it broke the community rules, with your reason.',
      confirm: 'Remove profile content',
    };
  }
  return {
    text: 'It is hidden from everyone except staff. The author is told it broke the community rules, with your reason.',
    confirm: `Remove ${noun}`,
  };
}

/** Sends a decision; a `409` goes to `onConflict` with the server's sentence. */
async function decide(
  item: QueueItem,
  body: Record<string, unknown>,
): Promise<{ decision: Decision } | { conflict: string } | { error: string }> {
  try {
    return { decision: await api<Decision>(paths.decision(item.id), { method: 'POST', body }) };
  } catch (failure) {
    if (failure instanceof ApiError && failure.status === 409) return { conflict: failure.message };
    return { error: messageOf(failure) };
  }
}

/** W-MOD-02: remove the content with a reason the author sees (FR-15.6). */
export function RemoveDialog({
  item,
  onRemoved,
  onConflict,
  onCancel,
}: {
  item: QueueItem;
  onRemoved: (decision: Decision) => void;
  onConflict: (message: string) => void;
  onCancel: () => void;
}) {
  const noun = KIND_NOUNS[item.target.kind];
  const [reason, setReason] = useState<ReportReason | null>(null);
  const [details, setDetails] = useState('');
  const [missing, setMissing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const what = removal(item);

  async function confirm() {
    if (reason === null) {
      setMissing(true);
      return;
    }
    setBusy(true);
    setError(null);
    const text = details.trim();
    const answer = await decide(
      item,
      text ? { action: 'remove', reason, details: text } : { action: 'remove', reason },
    );
    if ('decision' in answer) onRemoved(answer.decision);
    else if ('conflict' in answer) onConflict(answer.conflict);
    else {
      setError(answer.error);
      setBusy(false);
    }
  }

  return (
    <Dialog
      testId="W-MOD-02"
      eyebrow="Remove"
      titleStyle="plain"
      title={`Remove this ${noun}?`}
      onClose={onCancel}
      actions={
        <>
          <Button variant="secondary" testId="W-MOD-02.cancel" onClick={onCancel}>
            Cancel
          </Button>
          <Button
            variant="destructive-confirm"
            testId="W-MOD-02.confirm"
            loading={busy}
            loadingLabel="Removing"
            onClick={() => void confirm()}
          >
            {what.confirm}
          </Button>
        </>
      }
    >
      <Who item={item} />
      <p className="type-body-l text-text-secondary">{what.text}</p>
      <Reasons
        name="W-MOD-02-reason"
        value={reason}
        testId="W-MOD-02"
        error={missing ? 'Choose a reason. The author sees it.' : null}
        onChange={(next) => {
          setReason(next);
          setMissing(false);
        }}
      />
      <TextField
        label="Details for the author · optional"
        multiline
        rows={3}
        alwaysCount
        counterLimit={DETAILS_MAX}
        placeholder="Add a short explanation"
        value={details}
        testId="W-MOD-02.details"
        onChange={setDetails}
      />
      {error && (
        <Banner variant="inline" tone="danger" testId="W-MOD-02.error">
          {error}
        </Banner>
      )}
    </Dialog>
  );
}

const DURATIONS = [1, 7, 30] as const;
type Days = (typeof DURATIONS)[number];

/**
 * W-MOD-03: remove the content and suspend its author for 1, 7 or 30 days (FR-15.7; longer or
 * indefinite suspensions are an Admin's, W-ADMIN-05).
 */
export function SuspendAuthorDialog({
  item,
  onSuspended,
  onConflict,
  onCancel,
}: {
  item: QueueItem;
  onSuspended: (decision: Decision, days: Days) => void;
  onConflict: (message: string) => void;
  onCancel: () => void;
}) {
  const [days, setDays] = useState<Days>(7);
  const [reason, setReason] = useState<ReportReason | null>(null);
  const [details, setDetails] = useState('');
  const [missing, setMissing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [openedAt] = useState(() => Date.now());
  const first = useRef<HTMLInputElement>(null);

  async function confirm() {
    if (reason === null) {
      setMissing(true);
      return;
    }
    setBusy(true);
    setError(null);
    const text = details.trim();
    const answer = await decide(item, {
      action: 'remove',
      reason,
      ...(text ? { details: text } : {}),
      suspend_days: days,
    });
    if ('decision' in answer) onSuspended(answer.decision, days);
    else if ('conflict' in answer) onConflict(answer.conflict);
    else {
      setError(answer.error);
      setBusy(false);
    }
  }

  const ends = formatLongDateTime(new Date(openedAt + days * DAY).toISOString());
  return (
    <Dialog
      testId="W-MOD-03"
      eyebrow="Suspend author"
      titleStyle="plain"
      title={`Suspend @${item.author_name}?`}
      onClose={onCancel}
      initialFocus={first}
      actions={
        <>
          <Button variant="secondary" testId="W-MOD-03.cancel" onClick={onCancel}>
            Cancel
          </Button>
          <Button
            variant="destructive-confirm"
            testId="W-MOD-03.confirm"
            loading={busy}
            loadingLabel="Suspending"
            onClick={() => void confirm()}
          >
            Suspend for {days} {days === 1 ? 'day' : 'days'}
          </Button>
        </>
      }
    >
      <Who item={item} />
      <p className="type-body-l text-text-secondary">
        The {KIND_NOUNS[item.target.kind]} is removed and its author suspended.
      </p>
      <fieldset className="flex flex-col gap-2">
        <legend className="mb-2 type-label-l text-text-secondary">Duration</legend>
        <div className="grid grid-cols-3 overflow-hidden rounded-m border border-outline-subtle">
          {DURATIONS.map((option) => (
            <label
              key={option}
              data-testid={`W-MOD-03.duration-${option}`}
              className={cx(
                'relative flex h-11 cursor-pointer items-center justify-center border-outline-subtle type-label-l transition-colors duration-fast not-last:border-r has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-accent-text',
                days === option
                  ? 'bg-accent-container text-text-primary'
                  : 'text-text-secondary hover:bg-surface-2',
              )}
            >
              <input
                ref={days === option ? first : undefined}
                type="radio"
                name="W-MOD-03-days"
                value={option}
                checked={days === option}
                onChange={() => setDays(option)}
                className="absolute inset-0 cursor-pointer appearance-none opacity-0"
              />
              {option} {option === 1 ? 'day' : 'days'}
            </label>
          ))}
        </div>
        <p className="type-body-m text-text-secondary">
          Ends {ends} (your time zone). For longer or indefinite suspensions, ask an Admin.
        </p>
      </fieldset>
      <Reasons
        name="W-MOD-03-reason"
        value={reason}
        testId="W-MOD-03"
        error={missing ? 'Choose a reason. The author sees it.' : null}
        onChange={(next) => {
          setReason(next);
          setMissing(false);
        }}
      />
      <TextField
        label="Details for the author · optional"
        multiline
        rows={3}
        alwaysCount
        counterLimit={DETAILS_MAX}
        placeholder="Add a short explanation"
        value={details}
        testId="W-MOD-03.details"
        onChange={setDetails}
      />
      <Effects
        title="What happens"
        effects={[
          [
            'logout',
            'Their next request is refused, and they see the suspended screen with your reason.',
          ],
          ['link_off', 'Their open connections close (chat and live updates).'],
          [
            'visibility_off',
            'Their profile, reviews and messages are hidden from everyone except staff.',
          ],
          ['event_available', 'It ends by itself at the end date. An Admin can lift it earlier.'],
        ]}
      />
      {error && (
        <Banner variant="inline" tone="danger" testId="W-MOD-03.error">
          {error}
        </Banner>
      )}
    </Dialog>
  );
}
