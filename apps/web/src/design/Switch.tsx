import { useId } from 'react';
import { cx } from './cx.ts';

/**
 * C-SWITCH: an on/off setting that applies at once (Use my ratings for film twins). The label on
 * the left, an optional `description` under it (read as the switch's description), the track on
 * the right; the whole row is the 44 px target. `role="switch"` with `aria-checked`.
 */
export function Switch({
  label,
  description,
  checked,
  onChange,
  disabled = false,
  testId,
}: {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  testId?: string;
}) {
  const labelId = useId();
  const descriptionId = useId();
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-disabled={disabled || undefined}
      aria-labelledby={labelId}
      aria-describedby={description ? descriptionId : undefined}
      data-testid={testId}
      onClick={() => !disabled && onChange(!checked)}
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
          'relative inline-flex h-7 w-12 shrink-0 items-center rounded-full border-2 transition-colors duration-fast',
          checked ? 'border-accent-fill bg-accent-fill' : 'border-outline-strong bg-surface-2',
        )}
      >
        <span
          className={cx(
            'absolute size-5 rounded-full transition-transform duration-fast motion-reduce:transition-none',
            checked ? 'translate-x-5.5 bg-accent-on-fill' : 'translate-x-0.5 bg-text-secondary',
          )}
        />
      </span>
    </button>
  );
}
