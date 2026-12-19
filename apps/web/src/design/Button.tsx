import type { ButtonHTMLAttributes, ReactNode } from 'react';
import Icon from './Icon.tsx';
import type { IconName } from './iconPaths.ts';
import { buttonClass, type ButtonSize, type ButtonVariant } from './styles.ts';

/** C-BUTTON. For a link that looks like a button, use `buttonClass()` on the `<Link>`. */
export default function Button({
  variant = 'primary',
  size = 'large',
  icon,
  loading,
  className = '',
  disabled,
  children,
  ...rest
}: Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  icon?: IconName;
  /** While the action runs: what it is doing ("Saving"). Shown instead of the label. */
  loading?: string | false;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      {...rest}
      disabled={disabled || Boolean(loading)}
      aria-busy={loading ? true : undefined}
      className={`${buttonClass(variant, size)} ${className}`}
    >
      {loading ? (
        <span
          aria-hidden="true"
          className="size-4 rounded-full border-2 border-current border-t-transparent motion-safe:animate-spin"
        />
      ) : (
        icon && <Icon name={icon} className="size-5" />
      )}
      {loading || children}
    </button>
  );
}
