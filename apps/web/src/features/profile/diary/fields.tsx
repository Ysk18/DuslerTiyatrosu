import { type RefObject, useId, useState } from 'react';
import { cx, DateTimeField, Icon, RatingInput } from '../../../design/index.ts';
import { starsLabel } from '../data.ts';

/** C-DATE-TIME-FIELD drawn as the frame has it: a pill beside its label, its error below. */
const PILL =
  '[&>div]:flex-row [&>div]:flex-wrap [&>div]:items-center [&>div>div]:w-62 [&>div>div>div]:h-11 [&>div>div>div]:rounded-full [&>div>label]:w-20 [&>div>label]:font-regular [&>div>p]:basis-full [&_input]:text-label-l [&_input]:font-semibold';

/**
 * The watch date (W-DIARY-01: "Today · Sat 14 Nov"): the app's date field (C-DATE-FIELD), typed
 * ("12 Dec", "yesterday") or picked in its calendar, never after today (FR-08.1). The value is
 * `''` while the typed text cannot be read: a form must not save then (WPR-001).
 */
export function WatchedDate({
  value,
  onChange,
  testId,
  inputRef,
}: {
  value: string;
  onChange: (value: string) => void;
  testId: string;
  inputRef?: RefObject<HTMLInputElement | null>;
}) {
  const [max] = useState(endOfToday);
  return (
    <div className={PILL}>
      <DateTimeField
        label="Watched"
        dateOnly
        value={value}
        onChange={onChange}
        max={max}
        timeZone={null}
        testId={testId}
        inputRef={inputRef}
      />
    </div>
  );
}

function endOfToday(): Date {
  const now = new Date();
  return new Date(now.getFullYear(), now.getMonth(), now.getDate(), 23, 59);
}

/** The large stars with "Clear" beside them, and what the rating reads as. */
export function Stars({
  value,
  onChange,
  testId,
}: {
  value: number | null;
  onChange: (value: number | null) => void;
  testId: string;
}) {
  return (
    <div className="flex flex-col items-center gap-1">
      <RatingInput
        value={value}
        onChange={onChange}
        size="large"
        label="Rating"
        clearable
        testId={testId}
      />
      <span className="type-body-m text-text-secondary">
        {value === null ? 'Optional · tap a star, twice for a half' : starsLabel(value)}
        {value !== null && (
          <span className="hidden laptop-compact:inline">
            {` · keys: ${Math.ceil(value)}${value % 1 ? ' with Shift' : ''}`}
          </span>
        )}
      </span>
    </div>
  );
}

/** A labelled on/off switch row (Rewatch, Contains spoilers). */
export function Switch({
  label,
  hint,
  icon,
  checked,
  onChange,
  testId,
  tone = 'accent',
}: {
  label: string;
  hint?: string;
  icon: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  testId: string;
  tone?: 'accent' | 'spoiler';
}) {
  const id = useId();
  return (
    <div className="flex min-h-12 items-center gap-3">
      <Icon
        name={icon}
        size={22}
        className={tone === 'spoiler' ? 'text-spoiler-text' : 'text-text-secondary'}
      />
      <label htmlFor={id} className="flex flex-1 flex-col">
        <span className="type-title-m text-text-primary">{label}</span>
        {hint && <span className="type-body-m text-text-tertiary">{hint}</span>}
      </label>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        data-testid={testId}
        onClick={() => onChange(!checked)}
        // A 40px tap target around the 28px track.
        className="grid h-10 w-14 shrink-0 place-items-center rounded-full"
      >
        <span
          aria-hidden="true"
          className={cx(
            'relative h-7 w-12 rounded-full transition-colors duration-fast',
            checked
              ? tone === 'spoiler'
                ? 'bg-spoiler-text'
                : 'bg-accent-fill'
              : 'bg-surface-1 ring-1 ring-outline-strong',
          )}
        >
          <span
            className={cx(
              'absolute top-1 size-5 rounded-full bg-text-primary transition-[left] duration-fast',
              checked ? 'left-6' : 'left-1',
            )}
          />
        </span>
      </button>
    </div>
  );
}
