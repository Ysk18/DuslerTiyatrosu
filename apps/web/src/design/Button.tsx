import { type ButtonHTMLAttributes, type MouseEvent, type ReactNode, type Ref, useId } from 'react';
import { Link, type LinkProps } from 'react-router';
import { cx } from './cx.ts';
import { formatWait, useSecondsUntil } from './hooks.ts';
import { Icon } from './Icon.tsx';
import { Spinner } from './Spinner.tsx';

import {
  buttonClasses,
  type ButtonSize,
  type ButtonVariant,
  SIZES,
  withClasses,
} from './buttonStyles.ts';

export type { ButtonSize, ButtonVariant };

export interface ButtonProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** A Material Symbols name before the label. */
  icon?: string;
  /** Draws `icon` filled (Send). */
  iconFilled?: boolean;
  /** A Material Symbols name after the label (`expand_more`, `open_in_new`). */
  iconEnd?: string;
  /** The name of an icon-only button (no children); also its tooltip. */
  label?: string;
  children?: ReactNode;
  /** Shows the spinner and `loadingLabel` ("Saving"); the button does nothing meanwhile. */
  loading?: boolean;
  loadingLabel?: string;
  /** Why the button can't be used now: shown under it and tied to it; it stays focusable. */
  disabledReason?: string | null;
  /** A `Date.now()` time: until then the button reads "Try again in m:ss" (a `429`). */
  rateLimitedUntil?: number | null;
  fullWidth?: boolean;
  /** Icon-only: a rounded square instead of a circle. */
  square?: boolean;
  testId?: string;
  ref?: Ref<HTMLButtonElement>;
}

/**
 * C-BUTTON. Variants primary (one per screen), secondary, ghost, destructive (outlined) and
 * destructive-confirm (filled, only inside a confirmation). Disabled states use
 * `aria-disabled`, so the button keeps its focus and its reason; a rate limit counts down.
 */
export function Button({
  variant = 'secondary',
  size = 'm',
  icon,
  iconFilled = false,
  iconEnd,
  label,
  children,
  loading = false,
  loadingLabel,
  disabledReason,
  rateLimitedUntil,
  fullWidth = false,
  square = false,
  testId,
  type = 'button',
  className,
  onClick,
  disabled,
  ref,
  ...rest
}: ButtonProps) {
  const reasonId = useId();
  const wait = useSecondsUntil(rateLimitedUntil);
  const limited = wait > 0;
  const blocked = loading || limited || Boolean(disabledReason);
  const iconOnly = children === undefined && !loading && !limited;
  const glyph = SIZES[size].glyph;

  function click(event: MouseEvent<HTMLButtonElement>) {
    if (blocked) {
      event.preventDefault();
      return;
    }
    onClick?.(event);
  }

  const button = (
    <button
      {...rest}
      ref={ref}
      type={type}
      data-testid={testId}
      data-variant={variant}
      aria-label={iconOnly ? label : rest['aria-label']}
      title={iconOnly ? label : rest.title}
      aria-busy={loading || undefined}
      aria-disabled={blocked || rest['aria-disabled'] || undefined}
      aria-describedby={disabledReason ? reasonId : rest['aria-describedby']}
      disabled={disabled || limited}
      onClick={click}
      className={withClasses(
        buttonClasses({
          variant,
          size,
          iconOnly,
          square,
          limited,
          fullWidth: fullWidth || Boolean(disabledReason),
        }),
        limited ? className?.replace(/(^|\s)(?:bg|text)-[\w-]+/g, ' ') : className,
      )}
    >
      {loading ? (
        <>
          <Spinner />
          {loadingLabel ?? children}
        </>
      ) : limited ? (
        <>
          <Icon name="timer" size={glyph} />
          {`Try again in ${formatWait(wait)}`}
        </>
      ) : (
        <>
          {icon && <Icon name={icon} size={glyph} filled={iconFilled} />}
          {children}
          {iconEnd && <Icon name={iconEnd} size={glyph} />}
        </>
      )}
    </button>
  );

  if (!disabledReason) return button;
  return (
    <span className={cx('inline-flex flex-col gap-1', fullWidth ? 'w-full' : 'items-start')}>
      {button}
      <span id={reasonId} className="type-body-m text-text-secondary">
        {disabledReason}
      </span>
    </span>
  );
}

/** A link that looks like a button (Log in, Create account, Back to Solaris). */
export function ButtonLink({
  variant = 'secondary',
  size = 'm',
  icon,
  iconEnd,
  fullWidth = false,
  glyphSize,
  testId,
  className,
  children,
  ...rest
}: LinkProps & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  icon?: string;
  iconEnd?: string;
  fullWidth?: boolean;
  /** A smaller icon than the size's own, for a row of compact buttons (W-CHAT-07 list). */
  glyphSize?: number;
  testId?: string;
}) {
  const glyph = glyphSize ?? SIZES[size].glyph;
  return (
    <Link
      data-testid={testId}
      className={withClasses(buttonClasses({ variant, size, fullWidth }), className as string)}
      {...rest}
    >
      {icon && <Icon name={icon} size={glyph} />}
      {children as ReactNode}
      {iconEnd && <Icon name={iconEnd} size={glyph} />}
    </Link>
  );
}
