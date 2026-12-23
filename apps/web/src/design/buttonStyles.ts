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

const TEXT_COLOUR = /(^|\s)text-(?:text|accent|danger|warning|success|spoiler)-[\w-]+/;

/**
 * Adds the caller's classes. A text colour among them replaces the variant's: with both in the
 * list, the style sheet's order decides, and the caller's was lost (WSO-011).
 */
export function withClasses(classes: string, extra?: string): string {
  if (!extra) return classes;
  return cx(TEXT_COLOUR.test(extra) ? classes.replace(TEXT_COLOUR, '') : classes, extra);
}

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
