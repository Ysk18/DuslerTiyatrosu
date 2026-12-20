import { type ReactNode, useState } from 'react';
import { Icon } from './Icon.tsx';

/**
 * C-SENSITIVE-VEIL (staff): blurs offensive text and spoilers in moderation lists until the
 * moderator reveals it. The text is absent from the page until then; X on the button reveals.
 */
export function SensitiveVeil({
  reason,
  children,
  testId,
}: {
  reason: string;
  children: ReactNode;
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
      className="inline-flex min-h-9 items-center gap-2 rounded-s border border-dashed border-outline-strong bg-surface-2 px-3 type-label-m text-text-secondary hover:bg-surface-3"
    >
      <Icon name="visibility_off" size={16} />
      <span aria-hidden="true" className="h-2 w-16 rounded-full bg-outline-subtle blur-[2px]" />
      {reason}
    </button>
  );
}
