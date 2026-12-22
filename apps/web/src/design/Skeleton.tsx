import { cx } from './cx.ts';

/**
 * C-SKELETON: a placeholder while loading, in the shape of what comes (poster 2:3, row, text
 * line, circle). The surrounding list carries `aria-busy`; the shimmer stops under reduced
 * motion.
 */
export function Skeleton({
  shape = 'line',
  className,
}: {
  shape?: 'poster' | 'row' | 'line' | 'circle';
  className?: string;
}) {
  return (
    <span
      aria-hidden="true"
      data-skeleton={shape}
      className={cx(
        'block bg-surface-2 motion-safe:animate-pulse',
        shape === 'poster' && 'aspect-poster w-full rounded-poster',
        shape === 'row' && 'h-16 w-full rounded-m',
        shape === 'line' && 'h-3.5 w-full rounded-xs',
        shape === 'circle' && 'size-avatar-m rounded-full',
        className,
      )}
    />
  );
}
