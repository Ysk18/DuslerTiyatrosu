import { cx } from './cx.ts';

/**
 * C-MATCH-BADGE: taste similarity, only for positive matches. `pill` ("87% MATCH") in rows and
 * cards, `ring` in a twin's detail. As the twins and Home frames draw it: from 60 % an amber
 * outline (warning.text), the number in the display face and a small mono MATCH; lower scores
 * stay neutral. Read as "87 percent match".
 */
export function MatchBadge({
  percent,
  variant = 'pill',
}: {
  percent: number;
  variant?: 'pill' | 'ring';
}) {
  const value = Math.max(1, Math.min(100, Math.round(percent)));
  const strong = value >= 60;
  if (variant === 'ring') {
    const tone = strong ? 'var(--color-warning-text)' : 'var(--color-text-secondary)';
    return (
      <span
        role="img"
        aria-label={`${value} percent match`}
        className="relative grid size-24 shrink-0 place-items-center rounded-full"
        style={{
          background: `conic-gradient(${tone} ${value * 3.6}deg, var(--color-surface-3) 0)`,
        }}
      >
        <span className="flex size-[calc(100%-var(--spacing)*2.5)] flex-col items-center justify-center gap-0.5 rounded-full bg-surface-1">
          <span className="type-display-m leading-none text-text-primary">{value}%</span>
          <span className="font-mono text-[length:calc(var(--text-mono-s)*0.82)] leading-none font-bold tracking-wider text-text-secondary">
            MATCH
          </span>
        </span>
      </span>
    );
  }
  return (
    <span
      role="img"
      aria-label={`${value} percent match`}
      className={cx(
        'inline-flex h-7.5 shrink-0 items-center gap-1 rounded-full border-2 px-2.5 text-text-primary',
        strong ? 'border-warning-text' : 'border-outline-strong',
      )}
    >
      <span className="type-display-s leading-none">{value}%</span>
      <span className="font-mono text-[length:calc(var(--text-mono-s)*0.75)] leading-none font-bold tracking-wider">
        MATCH
      </span>
    </span>
  );
}
