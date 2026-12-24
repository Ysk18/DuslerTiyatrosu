import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

const BASE =
  'inline-flex h-9 max-w-full items-center gap-1.5 rounded-full border px-3.5 type-label-l transition-colors duration-fast';
const OFF = 'border-outline-subtle bg-surface-1 text-text-secondary hover:bg-surface-2';
/** The spoiler tag of a message (W-CHAT-07.spoiler-tag-and-near-the-limit): not red like an error. */
const SPOILER = 'border-spoiler-veil bg-spoiler-veil text-spoiler-text';
const ON = 'border-accent-text bg-accent-container text-text-primary';

/**
 * C-CHIP. `filter` (several at once) and `choice` (one) toggle; a selected chip shows a check
 * icon, never only a colour. `removable` is an active filter with a "Remove …" button (a 44 px
 * target around its 28 px circle). The
 * report reasons use `ReasonChip` (a native radio in a radiogroup).
 */
export function Chip({
  label,
  variant = 'filter',
  selected = false,
  disabled = false,
  icon,
  tone = 'accent',
  onToggle,
  onRemove,
  testId,
}: {
  label: string;
  variant?: 'filter' | 'choice' | 'removable';
  selected?: boolean;
  disabled?: boolean;
  icon?: string;
  /** The colours of a `removable` chip; `spoiler` for a message's spoiler tag. */
  tone?: 'accent' | 'spoiler';
  onToggle?: (selected: boolean) => void;
  onRemove?: () => void;
  testId?: string;
}) {
  if (variant === 'removable') {
    return (
      <span data-testid={testId} className={cx(BASE, tone === 'spoiler' ? SPOILER : ON, 'pr-1')}>
        {icon && <Icon name={icon} size={18} />}
        <span className="truncate">{label}</span>
        <button
          type="button"
          aria-label={`Remove ${label}`}
          title={`Remove ${label}`}
          onClick={onRemove}
          // A 28 px circle drawn in the chip, with a 44 px target around it (WCAG 2.5.5).
          className="relative grid size-7 place-items-center rounded-full hover:bg-surface-3 after:absolute after:-inset-2 after:content-['']"
        >
          <Icon name="close" size={18} />
        </button>
      </span>
    );
  }
  return (
    <button
      type="button"
      data-testid={testId}
      aria-pressed={variant === 'filter' ? selected : undefined}
      role={variant === 'choice' ? 'radio' : undefined}
      aria-checked={variant === 'choice' ? selected : undefined}
      aria-disabled={disabled || undefined}
      onClick={() => {
        if (!disabled) onToggle?.(!selected);
      }}
      className={cx(BASE, selected ? ON : OFF, disabled && 'opacity-55')}
    >
      {selected ? <Icon name="check" size={18} /> : icon && <Icon name={icon} size={18} />}
      <span className="truncate">{label}</span>
    </button>
  );
}

/**
 * A reason chip (C-CHIP reason; the report reasons): a native radio inside its label, drawn as a
 * chip, so a `radiogroup` around them works with the keyboard as browsers do. The radio is
 * transparent and covers the whole chip, so a tap or a test click lands on it, not on a 1 px dot.
 */
export function ReasonChip({
  name,
  value,
  label,
  checked,
  onChange,
  testId,
}: {
  name: string;
  value: string;
  label: string;
  checked: boolean;
  onChange: () => void;
  testId?: string;
}) {
  return (
    <label
      className={cx(
        BASE,
        'relative h-11 cursor-pointer has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent-text',
        checked ? ON : OFF,
      )}
    >
      <input
        type="radio"
        name={name}
        value={value}
        checked={checked}
        data-testid={testId}
        onChange={onChange}
        className="absolute inset-0 m-0 size-full cursor-pointer appearance-none rounded-full opacity-0"
      />
      {checked && <Icon name="check" size={18} />}
      {label}
    </label>
  );
}
