import { buttonClass } from '../../design/styles.ts';

/** The row of actions under the film's title: two a line on phones, one line from 1280 px. */
export const actionRow = 'grid grid-cols-2 gap-2 xl:grid-cols-[repeat(4,auto)]';
export const primaryAction = buttonClass('primary', 'large');
export const secondaryAction = buttonClass('secondary', 'large');
