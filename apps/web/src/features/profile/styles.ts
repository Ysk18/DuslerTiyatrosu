import { buttonClass, smallFieldClass } from '../../design/styles.ts';

/** The shared controls (`src/design/styles.ts`) in the size the profile screens use. */
export const buttonStyles = {
  primary: buttonClass('primary', 'small'),
  secondary: buttonClass('secondary', 'small'),
  danger: buttonClass('dangerConfirm', 'small'),
  quiet: buttonClass('ghost', 'small'),
};

export const fieldStyle = smallFieldClass;
