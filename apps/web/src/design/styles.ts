/**
 * The shared look of controls (C-BUTTON, C-TEXT-FIELD, C-CHIP), as Tailwind classes for elements that
 * are not a plain `<Button>`: links that look like buttons, inputs, labels. Change a control here,
 * never in a feature folder.
 */
const focus =
  'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text';
const button = `inline-flex items-center justify-center gap-2 font-semibold whitespace-nowrap ${focus} disabled:cursor-not-allowed aria-disabled:cursor-not-allowed`;
const off =
  'disabled:bg-surface-2 disabled:text-outline-strong aria-disabled:bg-surface-2 aria-disabled:text-outline-strong';

const sizes = {
  /** Forms and the main action of a screen. */
  large: 'h-12 rounded-m px-5 text-[15px]',
  /** Rows, cards and toolbars. */
  small: 'h-10 rounded-[10px] px-4 text-sm',
};

const variants = {
  /** One per screen: the main action. */
  primary: `bg-accent-fill text-accent-on-fill hover:bg-accent-hover ${off}`,
  secondary: `border border-outline-subtle bg-surface-2 text-primary hover:bg-surface-3 ${off}`,
  ghost: 'text-accent-text hover:bg-surface-2 disabled:text-outline-strong',
  /** Opens a destructive confirmation. */
  danger:
    'border-[1.5px] border-danger-text text-danger-text hover:bg-danger-container disabled:border-outline-subtle disabled:text-outline-strong aria-disabled:border-outline-subtle aria-disabled:text-outline-strong',
  /** Only the confirm button inside a destructive confirmation. */
  dangerConfirm: `bg-danger-text text-surface-0 hover:bg-danger-hover ${off}`,
};

export type ButtonVariant = keyof typeof variants;
export type ButtonSize = keyof typeof sizes;

export function buttonClass(variant: ButtonVariant = 'primary', size: ButtonSize = 'large') {
  return `${button} ${sizes[size]} ${variants[variant]}`;
}

/** A round button with only an icon (give it an `aria-label`): bell, arrows, close. */
export const iconButtonClass = `grid size-11 shrink-0 cursor-pointer place-items-center rounded-full hover:bg-surface-2 disabled:cursor-not-allowed disabled:text-outline-strong ${focus}`;

export const linkClass = `font-semibold text-accent-text underline-offset-4 hover:text-accent-text-hover hover:underline ${focus}`;

const field =
  'w-full border border-outline-strong bg-surface-1 text-primary placeholder:text-tertiary focus:border-accent-text focus:ring-1 focus:ring-accent-text focus:outline-none aria-invalid:border-danger-text aria-invalid:ring-1 aria-invalid:ring-danger-text';
export const fieldClass = `${field} h-12 rounded-m px-3.5 text-[15px]`;
/** A smaller field in rows and toolbars; also for a textarea, which has no fixed height. */
export const smallFieldClass = `${field} min-h-10 rounded-[10px] px-3 py-2 text-sm`;

/** The chips of filters; the selected one also shows a check icon, never the colour alone. */
export const chipClass = (selected: boolean) =>
  `inline-flex h-9 items-center gap-1.5 rounded-full border px-3.5 text-sm font-semibold ${focus} ${
    selected
      ? 'border-accent-text bg-accent-container text-primary'
      : 'border-outline-strong text-secondary hover:bg-surface-2'
  }`;
