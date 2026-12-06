import { useEffect, useId, useRef, useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import {
  buttonStyles,
  fieldStyle,
  KIND_NOUNS,
  messageOf,
  paths,
  REPORT_REASONS,
  useNow,
  when,
  type Decision,
  type QueueItem,
  type ReportReason,
} from './data.ts';

/** Longest text the user sees (the server's `DECISION_DETAILS_MAX`). */
const DETAILS_MAX = 500;

/** The lengths a Moderator gives from the queue (FR-15.7); longer ones are an Admin's. */
const DURATIONS = [1, 7, 30] as const;

const DAY_MS = 24 * 60 * 60 * 1000;

/**
 * W-MOD-03: suspend the author of a queue item (FR-15.7, decisions design section 4). The
 * content is removed with the same decision, and identity suspends the author for 1, 7 or 30
 * days with the reason as its text. `onConflict` gets the server's message when another
 * moderator closed the item meanwhile; any other refusal, "already suspended" included, stays in
 * the dialog.
 */
export default function SuspendDialog({
  item,
  onSuspended,
  onConflict,
  onCancel,
}: {
  item: QueueItem;
  onSuspended: (decision: Decision) => void;
  onConflict: (message: string) => void;
  onCancel: () => void;
}) {
  const id = 'W-MOD-03';
  const titleId = useId();
  const noun = KIND_NOUNS[item.target.kind];
  const now = useNow();
  const [days, setDays] = useState<(typeof DURATIONS)[number]>(7);
  const [reason, setReason] = useState<ReportReason | null>(null);
  const [details, setDetails] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const first = useRef<HTMLInputElement>(null);

  useEffect(() => {
    first.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onCancel();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onCancel]);

  async function submit(event: FormEvent) {
    event.preventDefault();
    const text = details.trim();
    if (reason === null) {
      setError('Choose a reason. The author sees it.');
      return;
    }
    if (!text) {
      setError('Add a reason. The user sees it on the suspended screen.');
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const decision = await api<Decision>(paths.decision(item.id), {
        method: 'POST',
        body: { action: 'remove', reason, details: text, suspend_days: days },
      });
      onSuspended(decision);
    } catch (failure) {
      // Of the two conflicts, only a closed item leaves the dialog; "already suspended" stays
      // here, so the moderator can cancel and decide without a suspension.
      if (
        failure instanceof ApiError &&
        failure.status === 409 &&
        failure.message.startsWith('Already closed')
      ) {
        onConflict(failure.message);
        return;
      }
      setError(messageOf(failure));
      setBusy(false);
    }
  }

  const ends = when(new Date(now + days * DAY_MS).toISOString());
  return (
    <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/70 p-4">
      <form
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        data-testid={id}
        onSubmit={submit}
        className="flex max-h-full w-full max-w-lg flex-col gap-4 overflow-y-auto rounded-lg border border-neutral-700 bg-neutral-900 p-5"
      >
        <p className="text-xs tracking-wide text-neutral-400 uppercase">Suspend author</p>
        <h2 id={titleId} className="text-xl font-bold">
          Suspend @{item.author_name}?
        </h2>
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-1 text-sm font-semibold">Duration</legend>
          <div className="flex flex-wrap gap-2">
            {DURATIONS.map((length) => (
              <label
                key={length}
                className="flex items-center gap-1 rounded border border-neutral-600 px-2 py-1 text-sm has-checked:border-rose-400"
              >
                <input
                  type="radio"
                  name="duration"
                  data-testid={`${id}.duration-${length}`}
                  checked={days === length}
                  onChange={() => setDays(length)}
                />
                {length === 1 ? '1 day' : `${length} days`}
              </label>
            ))}
          </div>
          <p className="text-xs text-neutral-400">
            Ends {ends} (your time zone). For longer or indefinite suspensions, ask an Admin.
          </p>
        </fieldset>
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-1 text-sm font-semibold">Reason · required</legend>
          <div className="flex flex-wrap gap-2">
            {REPORT_REASONS.map(([value, label], index) => (
              <label
                key={value}
                className="flex items-center gap-1 rounded border border-neutral-600 px-2 py-1 text-sm has-checked:border-rose-400"
              >
                <input
                  ref={index === 0 ? first : undefined}
                  type="radio"
                  name="reason"
                  value={value}
                  data-testid={`${id}.reason-${value.replace('_', '-')}`}
                  checked={reason === value}
                  onChange={() => {
                    setReason(value);
                    setError(null);
                  }}
                />
                {label}
              </label>
            ))}
          </div>
        </fieldset>
        <label className="flex flex-col gap-1 text-sm">
          <span className="font-semibold">What the user sees · required</span>
          <textarea
            data-testid={`${id}.details`}
            className={fieldStyle}
            rows={3}
            maxLength={DETAILS_MAX}
            placeholder="Write the reason the user will see"
            value={details}
            onChange={(event) => setDetails(event.target.value)}
          />
          <span className="self-end text-xs text-neutral-400">
            {details.length} / {DETAILS_MAX}
          </span>
        </label>
        <div className="text-sm text-neutral-300">
          <p className="text-xs font-semibold tracking-wide text-neutral-400 uppercase">
            What happens
          </p>
          <ul className="list-disc pl-5">
            <li>Their next request is refused; they see the suspended screen with your reason.</li>
            <li>Their open connections close.</li>
            <li>It ends by itself at the end date.</li>
            <li>The {noun} is removed too.</li>
          </ul>
        </div>
        {error && (
          <p role="alert" className="text-sm text-orange-300">
            {error}
          </p>
        )}
        <div className="flex justify-end gap-2">
          <button
            type="button"
            data-testid={`${id}.cancel`}
            className={buttonStyles.secondary}
            onClick={onCancel}
          >
            Cancel
          </button>
          <button
            type="submit"
            data-testid={`${id}.confirm`}
            className={buttonStyles.danger}
            disabled={busy}
          >
            {busy ? 'Suspending…' : `Suspend for ${days === 1 ? '1 day' : `${days} days`}`}
          </button>
        </div>
      </form>
    </div>
  );
}
