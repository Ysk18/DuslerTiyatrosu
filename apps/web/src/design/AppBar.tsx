import type { ReactNode } from 'react';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';

/**
 * C-APP-BAR: the top bar of the web phone and tablet layouts (56 px). Top-level screens show the
 * wordmark or a title with the bell (`actions`); pushed screens a Back or Close button and a
 * title. `scrolled` lifts it onto surface.1; `transparent` lets a backdrop show through.
 */
export function AppBar({
  title,
  leading = 'none',
  onLeading,
  actions,
  scrolled = false,
  transparent = false,
  testId,
}: {
  title: ReactNode;
  leading?: 'none' | 'back' | 'close';
  onLeading?: () => void;
  actions?: ReactNode;
  scrolled?: boolean;
  transparent?: boolean;
  testId?: string;
}) {
  return (
    <header
      data-testid={testId}
      className={cx(
        'sticky top-0 z-30 flex h-app-bar shrink-0 items-center gap-1 px-2 transition-colors duration-fast',
        transparent ? 'bg-transparent' : scrolled ? 'bg-surface-1' : 'bg-surface-0',
        leading === 'none' && 'pl-4',
      )}
    >
      {leading !== 'none' && (
        <Button
          variant="ghost"
          icon={leading === 'back' ? 'arrow_back' : 'close'}
          label={leading === 'back' ? 'Back' : 'Close'}
          onClick={onLeading}
        />
      )}
      <div className="flex min-w-0 flex-1 items-center">
        {typeof title === 'string' ? (
          <h1 className="truncate type-title-l text-text-primary">{title}</h1>
        ) : (
          title
        )}
      </div>
      {actions && <div className="flex shrink-0 items-center gap-1">{actions}</div>}
    </header>
  );
}
