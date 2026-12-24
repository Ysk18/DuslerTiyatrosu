import { type ReactNode, useState } from 'react';
import { cx } from './cx.ts';
import { useFocusOnReveal } from './hooks.ts';
import { Icon } from './Icon.tsx';

/**
 * C-SPOILER-VEIL: hides a spoiler until this reader asks. The text is not in the page (nor the
 * accessibility tree) before that; shown, it gets the focus. `preview` is the one-word form for lists ("Spoiler").
 */
export function SpoilerVeil({
  film,
  children,
  variant = 'review',
  testId,
}: {
  film: string;
  children: ReactNode;
  variant?: 'review' | 'message' | 'preview';
  testId?: string;
}) {
  const [shown, setShown] = useState(false);
  const [content, takeFocus] = useFocusOnReveal<HTMLDivElement>(shown);
  if (variant === 'preview') {
    return (
      <span className="inline-flex items-center gap-1 rounded-xs bg-spoiler-veil px-1.5 type-label-m text-spoiler-text">
        <Icon name="visibility_off" size={14} />
        Spoiler
      </span>
    );
  }
  if (shown) {
    return (
      <div ref={content} tabIndex={-1} className="focus:outline-none">
        {children}
      </div>
    );
  }
  return (
    <button
      type="button"
      data-testid={testId}
      aria-label={`Spoiler: ${film}. Show`}
      onClick={() => {
        takeFocus();
        setShown(true);
      }}
      className={cx(
        'flex w-full items-center gap-2 rounded-m bg-spoiler-veil px-4 text-left text-spoiler-text hover:brightness-110',
        variant === 'message' ? 'min-h-11 py-2' : 'min-h-16 py-3',
      )}
    >
      <Icon name="visibility_off" size={20} />
      <span className="flex min-w-0 flex-col">
        <span className="type-label-l">Spoiler: {film}</span>
        <span className="type-body-m opacity-80">Show</span>
      </span>
    </button>
  );
}
