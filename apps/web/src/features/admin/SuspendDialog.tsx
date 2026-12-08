import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import Dialog from '../identity/Dialog.tsx';
import {
  actionError,
  isStale,
  formatLongDateTime,
  formatLongDay,
  localDay,
  paths,
  REASON_MAX,
  type AdminUser,
} from './data.ts';
import { ActionError, Facts, Who } from './dialogParts.tsx';
import { dialogButtons, reasonStyle } from './styles.ts';

const id = 'W-ADMIN-05';
const DAY = 24 * 60 * 60 * 1000;

const CHIPS = ['Spam', 'Harassment', 'Repeated violations', 'Other'] as const;
const DURATIONS = ['1 day', '7 days', '30 days', 'Custom date', 'Until lifted'] as const;
type Duration = (typeof DURATIONS)[number];
const DAYS: Partial<Record<Duration, number>> = { '1 day': 1, '7 days': 7, '30 days': 30 };

const EFFECTS = [
  'Their next request is refused, and they see the suspended screen with your reason.',
  'Their open connections close (chat and live updates).',
  'Their profile, reviews and messages are hidden from everyone except staff.',
  'It ends by itself at the end date. You can lift it earlier.',
];

/** A chip's text at the start of the reason ("Spam: "); "Other" adds none. */
const prefix = (chip: string) => (chip === 'Other' ? '' : `${chip}: `);

/** The reason without a chip's prefix, and the chip it had. */
function split(reason: string): { chip: string | null; rest: string } {
  for (const chip of CHIPS) {
    const start = prefix(chip);
    if (start && reason.startsWith(start)) return { chip, rest: reason.slice(start.length) };
  }
  return { chip: null, rest: reason };
}

/** 23:59 local time on a `YYYY-MM-DD` day, or `null`. */
function endOfDay(value: string): Date | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) return null;
  return new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]), 23, 59);
}

/** The time of the click that sends the suspension (read in the handler, never in render). */
const clickTime = () => Date.now();

/** The end to send at `now`: an ISO time, `null` (until lifted), or `undefined` (no valid date). */
function endFor(duration: Duration, custom: Date | null, now: number): string | null | undefined {
  const days = DAYS[duration];
  if (days !== undefined) return new Date(now + days * DAY).toISOString();
  if (duration === 'Until lifted') return null;
  return custom && custom.getTime() > now ? custom.toISOString() : undefined;
}

/**
 * W-ADMIN-05: suspend a user from the admin panel (FR-04.4, FR-02.10). The reason is required
 * (the user sees it); quick chips fill its start; the end is 1, 7 or 30 days from now, 23:59 of
 * a chosen day, or none (until an Admin lifts it). A failure keeps everything filled in.
 */
export default function SuspendDialog({
  user,
  onClose,
  onStale,
  onSuspended,
}: {
  user: AdminUser;
  onClose: () => void;
  /** The page is out of date (`403`, `404`, `409`): read the user again. */
  onStale: () => void;
  onSuspended: (endsAt: string | null) => void;
}) {
  const [reason, setReason] = useState('');
  const [duration, setDuration] = useState<Duration>('7 days');
  const [date, setDate] = useState('');
  const [reasonError, setReasonError] = useState(false);
  const [dateError, setDateError] = useState(false);
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const reasonField = useRef<HTMLTextAreaElement>(null);
  const dateField = useRef<HTMLInputElement>(null);
  // When the dialog opened: the preview of a 1, 7 or 30 day end counts from it.
  const [openedAt] = useState(() => Date.now());
  const chip = split(reason).chip;

  // The reason is what the Admin writes first, not the first chip.
  useEffect(() => reasonField.current?.focus(), []);
  const custom = endOfDay(date);

  function pick(next: string) {
    setReason(prefix(next) + split(reason).rest);
    setReasonError(false);
    reasonField.current?.focus();
  }

  async function confirm() {
    const trimmed = reason.trim();
    if (!trimmed) {
      setReasonError(true);
      reasonField.current?.focus();
      return;
    }
    const end = endFor(duration, custom, clickTime());
    if (end === undefined) {
      setDateError(true);
      dateField.current?.focus();
      return;
    }
    setSending(true);
    setFailed(null);
    try {
      await api(paths.suspension(user.id), {
        method: 'POST',
        body: { reason: trimmed, ends_at: end },
      });
      onSuspended(end);
    } catch (error) {
      setFailed(actionError(error, 'suspend', user.username));
      if (isStale(error)) onStale();
      setSending(false);
    }
  }

  const days = DAYS[duration];
  const until =
    days !== undefined
      ? `Ends ${formatLongDateTime(new Date(openedAt + days * DAY).toISOString())} (your time zone)`
      : duration === 'Until lifted'
        ? 'No end date. It lasts until an admin lifts it.'
        : custom
          ? `Ends ${formatLongDay(custom.toISOString())}, 23:59 (your time zone)`
          : '';

  return (
    <Dialog testId={id} title={`Suspend @${user.username}?`} onClose={onClose}>
      <Who user={user} withRole />
      <div className="flex flex-col gap-1.5">
        <label
          htmlFor={`${id}-reason`}
          className={`text-xs font-semibold ${reasonError ? 'text-orange-300' : 'text-neutral-300'}`}
        >
          Reason · required
        </label>
        <div role="group" aria-label="Common reasons" className="flex flex-wrap gap-1.5">
          {CHIPS.map((name) => (
            <button
              key={name}
              type="button"
              aria-pressed={chip === name}
              onClick={() => pick(name)}
              className={`h-9 rounded-full px-3 text-sm font-semibold ${
                chip === name
                  ? 'border-[1.5px] border-rose-400 bg-rose-950'
                  : 'border border-neutral-500'
              }`}
            >
              {name}
            </button>
          ))}
        </div>
        <textarea
          ref={reasonField}
          id={`${id}-reason`}
          data-testid={`${id}.reason`}
          value={reason}
          maxLength={REASON_MAX}
          placeholder="Write the reason the user will see"
          aria-invalid={reasonError || undefined}
          aria-describedby={reasonError ? `${id}-reason-error` : undefined}
          onChange={(event) => {
            setReason(event.target.value);
            setReasonError(false);
          }}
          className={reasonStyle}
        />
        {reasonError && (
          <span id={`${id}-reason-error`} className="text-xs text-orange-300">
            Add a reason. The user sees it on the suspended screen.
          </span>
        )}
      </div>
      <fieldset className="flex flex-col gap-1.5">
        <legend className="mb-1.5 text-xs font-semibold text-neutral-300">Duration</legend>
        <div className="grid grid-cols-5 overflow-hidden rounded-lg border border-neutral-500">
          {DURATIONS.map((option) => (
            // The input is screen-reader only, so the test id is on the label acceptance tests tap.
            <label
              key={option}
              data-testid={`${id}.duration-${option.toLowerCase().replace(/\s+/g, '-')}`}
              className={`flex h-10 cursor-pointer items-center justify-center border-l border-neutral-700 text-center text-xs font-semibold first:border-l-0 has-focus-visible:outline-2 has-focus-visible:outline-rose-400 ${
                option === duration ? 'bg-rose-950 text-neutral-100' : 'text-neutral-300'
              }`}
            >
              <input
                type="radio"
                name="duration"
                className="sr-only"
                checked={option === duration}
                onChange={() => {
                  setDuration(option);
                  setDateError(false);
                }}
              />
              {option}
            </label>
          ))}
        </div>
        {duration === 'Custom date' && (
          <div className="flex items-center gap-3">
            <label htmlFor={`${id}-date`} className="sr-only">
              End date
            </label>
            <input
              ref={dateField}
              id={`${id}-date`}
              data-testid={`${id}.custom-date`}
              type="date"
              min={localDay(openedAt)}
              value={date}
              aria-invalid={dateError || undefined}
              aria-describedby={dateError ? `${id}-date-error` : undefined}
              onChange={(event) => {
                setDate(event.target.value);
                setDateError(false);
              }}
              className="h-10 rounded-lg border-2 border-rose-400 bg-neutral-950 px-2 text-sm aria-invalid:border-orange-400"
            />
            {dateError && (
              <span id={`${id}-date-error`} className="text-xs text-orange-300">
                Choose a date in the future.
              </span>
            )}
          </div>
        )}
        {until && <span className="text-sm text-neutral-300">{until}</span>}
      </fieldset>
      <Facts title="WHAT HAPPENS">
        <ul className="flex flex-col gap-1">
          {EFFECTS.map((effect) => (
            <li key={effect}>{effect}</li>
          ))}
        </ul>
      </Facts>
      {failed && <ActionError testId={`${id}.error`}>{failed}</ActionError>}
      <div className="flex justify-end gap-2">
        <button type="button" onClick={onClose} className={dialogButtons.cancel}>
          Cancel
        </button>
        <button
          type="button"
          data-testid={`${id}.confirm`}
          disabled={sending}
          onClick={() => void confirm()}
          className={dialogButtons.danger}
        >
          {sending ? 'Suspending' : failed ? 'Try again' : 'Suspend user'}
        </button>
      </div>
    </Dialog>
  );
}
