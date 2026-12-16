import { buttonClass, smallFieldClass } from '../../design/styles.ts';

/** The shared controls (`src/design/styles.ts`) in the size the profile screens use. */
export const buttonStyles = {
  primary: buttonClass('primary', 'small'),
  secondary: buttonClass('secondary', 'small'),
  danger: buttonClass('dangerConfirm', 'small'),
  quiet: buttonClass('ghost', 'small'),
  /** The buttons of a confirmation, as the frames draw them (W-DIARY-03.delete-then-undo). */
  cancel: buttonClass('secondary', 'large'),
  destructive: buttonClass('danger', 'large'),
};

export const fieldStyle = smallFieldClass;
