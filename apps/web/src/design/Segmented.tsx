import { type KeyboardEvent, useId, useRef } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  icon?: string;
}

/**
 * C-SEGMENTED: a 2–3 way choice (privacy levels, view toggles). A radiogroup with text labels:
 * arrow keys move the choice, only the chosen option is in the Tab order. `limitReason` says why
 * a stricter setting elsewhere limits it, and is read with the group. `look="pills"` draws each
 * option as its own bordered pill, the chosen one in the accent container with a check
 * (W-PRIVACY-01); the default `joined` look is one track with the chosen segment raised.
 * Options are as wide as their labels at least: a label is never cut ("Un…").
 */
export function Segmented<T extends string>({
  label,
  hideLabel = false,
  options,
  value,
  onChange,
  limitReason,
  disabled = false,
  testId,
  size = 'm',
  look = 'joined',
  iconOnly = false,
}: {
  label: string;
  hideLabel?: boolean;
  options: SegmentedOption<T>[];
  value: T;
  onChange: (value: T) => void;
  limitReason?: string | null;
  disabled?: boolean;
  testId?: string;
  size?: 'm' | 's';
  look?: 'joined' | 'pills';
  /** Joined look only: the icons alone, the labels kept for screen readers (a tight toolbar). */
  iconOnly?: boolean;
}) {
  const labelId = useId();
  const reasonId = useId();
  const group = useRef<HTMLDivElement>(null);

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const step =
      event.key === 'ArrowRight' || event.key === 'ArrowDown'
        ? 1
        : event.key === 'ArrowLeft' || event.key === 'ArrowUp'
          ? -1
          : 0;
    if (step === 0 || disabled) return;
    event.preventDefault();
    const at = options.findIndex((option) => option.value === value);
    const next = options[(at + step + options.length) % options.length];
    onChange(next.value);
    group.current?.querySelector<HTMLElement>(`[data-value="${next.value}"]`)?.focus();
  }

  return (
    <div className="flex min-w-0 flex-col gap-2">
      <span id={labelId} className={cx('type-label-l text-text-secondary', hideLabel && 'sr-only')}>
        {label}
      </span>
      <div
        ref={group}
        role="radiogroup"
        aria-labelledby={labelId}
        aria-describedby={limitReason ? reasonId : undefined}
        aria-disabled={disabled || undefined}
        data-testid={testId}
        data-look={look}
        onKeyDown={onKeyDown}
        className={cx(
          'flex',
          look === 'joined'
            ? 'w-full rounded-m border border-outline-subtle bg-surface-1 p-1'
            : 'flex-wrap gap-1',
          disabled && 'opacity-55',
        )}
      >
        {options.map((option) => {
          const chosen = option.value === value;
          if (look === 'pills') {
            return (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={chosen}
                tabIndex={chosen ? 0 : -1}
                data-value={option.value}
                data-testid={testId ? `${testId}.${option.value}` : undefined}
                onClick={() => !disabled && onChange(option.value)}
                className={cx(
                  'flex shrink-0 items-center justify-center gap-1.5 rounded-m border px-3 type-label-l whitespace-nowrap transition-colors duration-fast',
                  size === 'm' ? 'h-10' : 'h-8',
                  chosen
                    ? 'border-accent-text bg-accent-container text-text-primary'
                    : 'border-outline-subtle bg-surface-1 text-text-secondary hover:bg-surface-2 hover:text-text-primary',
                )}
              >
                {chosen ? (
                  <Icon name="check" size={18} />
                ) : (
                  option.icon && <Icon name={option.icon} size={18} />
                )}
                <span>{option.label}</span>
              </button>
            );
          }
          return (
            <button
              key={option.value}
              type="button"
              role="radio"
              aria-checked={chosen}
              tabIndex={chosen ? 0 : -1}
              data-value={option.value}
              data-testid={testId ? `${testId}.${option.value}` : undefined}
              onClick={() => !disabled && onChange(option.value)}
              className={cx(
                'flex flex-1 shrink-0 items-center justify-center gap-1.5 rounded-s px-3 type-label-l whitespace-nowrap transition-colors duration-fast',
                size === 'm' ? 'h-10' : 'h-8',
                chosen
                  ? 'bg-surface-3 text-text-primary shadow-1'
                  : 'text-text-secondary hover:text-text-primary',
              )}
            >
              {option.icon && <Icon name={option.icon} size={18} filled={chosen} />}
              <span className={cx(iconOnly && option.icon && 'sr-only')}>{option.label}</span>
            </button>
          );
        })}
      </div>
      {limitReason && (
        <p id={reasonId} className="flex items-start gap-1.5 type-body-m text-text-secondary">
          <Icon name="lock" size={16} className="mt-0.5" />
          {limitReason}
        </p>
      )}
    </div>
  );
}
