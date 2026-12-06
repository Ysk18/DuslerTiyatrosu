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
  type Decision,
  type QueueItem,
  type ReportReason,
} from './data.ts';

/** Longest explanation for the author (the server's `DECISION_DETAILS_MAX`). */
const DETAILS_MAX = 500;

/**
 * W-MOD-02: remove a queue item's content with a reason the author sees (FR-15.6, design D3).
 * `onConflict` gets the server's message when another moderator closed the item first.
 */
export default function RemoveDialog({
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
  const id = 'W-MOD-02';
  const titleId = useId();
  const noun = KIND_NOUNS[item.target.kind];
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
    if (reason === null) {
      setError('Choose a reason. The author sees it.');
      return;
    }
    setBusy(true);
    setError(null);
    const text = details.trim();
    try {
      const decision = await api<Decision>(paths.decision(item.id), {
        method: 'POST',
        body: text ? { action: 'remove', reason, details: text } : { action: 'remove', reason },
      });
      onRemoved(decision);
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 409) {
        onConflict(failure.message);
        return;
      }
      setError(messageOf(failure));
      setBusy(false);
    }
  }

  return (
    <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/70 p-4">
      <form
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        data-testid={id}
        onSubmit={submit}
        className="flex w-full max-w-lg flex-col gap-4 rounded-lg border border-neutral-700 bg-neutral-900 p-5"
      >
        <h2 id={titleId} className="text-xl font-bold">
          Remove this {noun}?
        </h2>
        <p className="text-sm text-neutral-300">
          {item.target.kind === 'user'
            ? 'Their display name, bio and photo are cleared. The account stays. They are told it broke the community rules, with your reason.'
            : 'It is hidden from everyone except staff. The author is told it broke the community rules, with your reason.'}
        </p>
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
          <span className="font-semibold">Details for the author · optional</span>
          <textarea
            data-testid={`${id}.details`}
            className={fieldStyle}
            rows={3}
            maxLength={DETAILS_MAX}
            placeholder="Add a short explanation"
            value={details}
            onChange={(event) => setDetails(event.target.value)}
          />
          <span className="self-end text-xs text-neutral-400">
            {details.length} / {DETAILS_MAX}
          </span>
        </label>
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
            {busy ? 'Removing…' : `Remove ${noun}`}
          </button>
        </div>
      </form>
    </div>
  );
}
