import { cx } from './cx.ts';

export type ButtonVariant =
  'primary' | 'secondary' | 'outline' | 'ghost' | 'destructive' | 'destructive-confirm';
export type ButtonSize = 'm' | 's';

const BASE =
  'inline-flex shrink-0 items-center justify-center gap-2 type-label-l whitespace-nowrap select-none transition-colors duration-fast ease-standard aria-disabled:opacity-55';

const VARIANTS: Record<ButtonVariant, string> = {
  primary: 'bg-accent-fill text-accent-on-fill hover:bg-accent-fill/88 active:bg-accent-fill/80',
  secondary:
    'border border-outline-subtle bg-surface-2 text-text-primary hover:bg-surface-3 active:bg-surface-3',
  /** Secondary without the fill: an outline only (the twin cards' Send request). */
  outline: 'border border-outline-strong text-text-primary hover:bg-surface-2 active:bg-surface-3',
  ghost: 'text-text-primary hover:bg-surface-2 active:bg-surface-3',
  destructive:
    'border-[1.5px] border-danger-text text-danger-text hover:bg-danger-container active:bg-danger-container',
  'destructive-confirm': 'bg-danger-fill text-danger-on-fill hover:bg-danger-fill/88',
};

export const SIZES: Record<ButtonSize, { text: string; icon: string; glyph: number }> = {
  m: { text: 'h-12 rounded-m px-5', icon: 'size-12 rounded-full', glyph: 22 },
  s: { text: 'h-10 rounded-m px-4', icon: 'size-11 rounded-full', glyph: 20 },
};

/** The classes of a button, for the rare element that must look like one. */
export function buttonClasses({
  variant = 'secondary',
  size = 'm',
  iconOnly = false,
  square = false,
  fullWidth = false,
}: {
  variant?: ButtonVariant;
  size?: ButtonSize;
  iconOnly?: boolean;
  /** An icon-only button drawn square instead of round (the member lists' relation button). */
  square?: boolean;
  fullWidth?: boolean;
}): string {
  return cx(
    BASE,
    VARIANTS[variant],
    iconOnly
      ? square
        ? SIZES[size].icon.replace('rounded-full', 'rounded-m')
        : SIZES[size].icon
      : SIZES[size].text,
    fullWidth && 'w-full',
  );
}
