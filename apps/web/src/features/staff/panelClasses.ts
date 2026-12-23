import { cx } from '../../design/index.ts';

/** The box of a panel in a `SplitView`, or a card of its own on a narrow screen. */
export const panelClasses = (docked: boolean) =>
  cx(
    'flex min-w-0 flex-col gap-3 px-5 py-4.5',
    docked
      ? 'sticky top-14 h-[calc(100dvh-3.5rem)] overflow-y-auto'
      : 'rounded-m border border-surface-3 bg-surface-1',
  );
