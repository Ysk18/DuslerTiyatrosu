import type { ReactNode } from 'react';
import { Icon } from './Icon.tsx';

/** C-EMPTY-STATE: nothing to show. Icon, title, one calm line and at most one action. */
export function EmptyState({
  icon,
  title,
  text,
  action,
  testId,
}: {
  icon: string;
  title: string;
  text?: ReactNode;
  action?: ReactNode;
  testId?: string;
}) {
  return (
    <div data-testid={testId} className="flex flex-col items-center gap-3 px-6 py-12 text-center">
      <span className="grid size-16 place-items-center rounded-full bg-surface-2 text-text-secondary">
        <Icon name={icon} size={32} />
      </span>
      <p className="type-display-s text-text-primary">{title}</p>
      {text && <p className="max-w-90 type-body-m text-text-secondary">{text}</p>}
      {action && <div className="mt-1">{action}</div>}
    </div>
  );
}
