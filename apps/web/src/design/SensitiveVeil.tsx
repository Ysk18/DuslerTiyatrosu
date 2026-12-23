import { type ReactNode, useState } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

/**
 * C-SENSITIVE-VEIL (staff): blurs offensive text and spoilers in moderation lists until the
 * moderator reveals it. The text is absent from the page until then; X on the button reveals.
 * A striped cover: "Harassment · Reveal [X]", or with `compact` (a list's row) the low
 * "Harassment · hidden", which a click opens too.
 */
export function SensitiveVeil({
  reason,
  children,
  compact = false,
  testId,
}: {
  reason: string;
  children: ReactNode;
  /** The low cover of a list's row. */
  compact?: boolean;
  testId?: string;
}) {
  const [shown, setShown] = useState(false);
  if (shown) return <>{children}</>;
  return (
    <button
      type="button"
      data-testid={testId}
      data-veil=""
      aria-label={`${reason}. Reveal`}
      title="Reveal (X)"
      onClick={() => setShown(true)}
      onKeyDown={(event) => {
        if (event.key === 'x' || event.key === 'X') {
          event.preventDefault();
          setShown(true);
        }
      }}
      className={cx(
        'inline-flex max-w-full items-center gap-2 border border-outline-subtle type-label-m [overflow-wrap:normal]',
        compact
          ? 'h-6 rounded-xs bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_2px,var(--color-surface-1)_2px_8px)] px-2 text-text-secondary hover:text-text-primary pointer-coarse:h-11'
          : 'min-h-10 rounded-s bg-[repeating-linear-gradient(135deg,var(--color-surface-3)_0_2px,var(--color-surface-2)_2px_8px)] px-2.5 py-1.5 text-text-primary hover:border-outline-strong pointer-coarse:min-h-11',
      )}
    >
      <Icon name="visibility_off" size={compact ? 15 : 18} className="shrink-0" />
      {compact ? (
        <span className="truncate">{reason} · hidden</span>
      ) : (
        <>
          <span className="text-left">{reason} · Reveal</span>
          <kbd
            aria-hidden="true"
            className="hidden h-5 min-w-5 shrink-0 place-items-center rounded-xs border border-outline-strong px-1 type-mono-s text-text-tertiary laptop-compact:inline-grid"
          >
            X
          </kbd>
        </>
      )}
    </button>
  );
}
