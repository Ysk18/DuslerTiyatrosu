import { buttonClass, fieldClass, linkClass } from '../../design/styles.ts';

/** The shared controls (`src/design/styles.ts`) by the names the identity screens use. */
export const buttonStyles = {
  /** One per screen: the main action (accent fill). */
  primary: buttonClass('primary'),
  secondary: buttonClass('secondary'),
  /** Outlined danger: the button that opens a destructive confirmation. */
  danger: buttonClass('danger', 'small'),
  /** Filled danger: only the confirm button inside a destructive confirmation. */
  dangerConfirm: buttonClass('dangerConfirm', 'small'),
  small: buttonClass('secondary', 'small'),
};

export const linkStyle = linkClass;
export const fieldStyle = fieldClass;
