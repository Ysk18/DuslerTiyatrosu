import { buttonClass, smallFieldClass } from '../../design/styles.ts';

/** The shared controls (`src/design/styles.ts`) of the admin dialogs. */
export const reasonStyle = `${smallFieldClass} min-h-16`;

export const dialogButtons = {
  cancel: buttonClass('secondary', 'small'),
  primary: buttonClass('primary', 'small'),
  danger: buttonClass('dangerConfirm', 'small'),
};
