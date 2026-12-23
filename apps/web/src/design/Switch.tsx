import { useId } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

/**
 * C-SWITCH: an on/off setting that applies at once (Use my ratings for film twins). The label on
 * the left, an optional `description` under it (read as the switch's description), the track on
 * the right; the whole row is the 44 px target. `role="switch"` with `aria-checked`.
 *
 * `tone="warning"` is a mode that needs attention while on (flag-only, W-MOD-08): an amber
 * track with a checked dark knob. `readOnly` cannot be changed by this person, but its text is
 * there to be read, so it is not faded as `disabled` is.
 */
export function Switch({
  label,
  description,
  checked,
  onChange,
  disabled = false,
  readOnly = false,
  tone = 'accent',
  testId,
}: {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  readOnly?: boolean;
  tone?: 'accent' | 'warning';
  testId?: string;
}) {
  const labelId = useId();
  const descriptionId = useId();
  const locked = disabled || readOnly;
  const warning = tone === 'warning';
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-disabled={locked || undefined}
      aria-labelledby={labelId}
      aria-describedby={description ? descriptionId : undefined}
      data-testid={testId}
      onClick={() => !locked && onChange(!checked)}
      className={cx(
        'flex min-h-11 w-full items-center gap-4 rounded-s text-left',
        disabled && 'opacity-55',
      )}
    >
      <span className="flex min-w-0 flex-1 flex-col">
        <span id={labelId} className="type-title-m text-text-primary">
          {label}
        </span>
        {description && (
          <span id={descriptionId} className="type-body-m text-text-secondary">
            {description}
          </span>
        )}
      </span>
      <span
        aria-hidden="true"
        className={cx(
          'relative inline-flex shrink-0 items-center rounded-full border-2 transition-colors duration-fast',
          warning ? 'h-8 w-14' : 'h-7 w-12',
          !checked
            ? 'border-outline-strong bg-surface-2'
            : warning
              ? 'border-warning-text bg-warning-text'
              : 'border-accent-fill bg-accent-fill',
        )}
      >
        <span
          className={cx(
            'absolute grid place-items-center rounded-full transition-transform duration-fast motion-reduce:transition-none',
            warning ? 'size-6' : 'size-5',
            !checked
              ? 'translate-x-0.5 bg-text-secondary'
              : warning
                ? 'translate-x-6.5 bg-warning-container text-warning-text'
                : 'translate-x-5.5 bg-accent-on-fill',
          )}
        >
          {warning && checked && <Icon name="check" size={16} />}
        </span>
      </span>
    </button>
  );
}
