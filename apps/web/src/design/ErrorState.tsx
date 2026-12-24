import { Button } from './Button.tsx';
import { Icon } from './Icon.tsx';
import { SystemPage } from './SystemPage.tsx';

/**
 * C-ERROR-STATE: could not load. `inline` for a section of a page, `page` for the whole content
 * (W-SYSTEM-02). Generic words, never a technical detail; Try again when it can be retried.
 */
export function ErrorState({
  variant = 'inline',
  title = "Couldn't load this.",
  text = 'Check your connection and try again.',
  onRetry,
  testId,
}: {
  variant?: 'inline' | 'page';
  title?: string;
  text?: string;
  onRetry?: () => void;
  testId?: string;
}) {
  if (variant === 'page') {
    return (
      <SystemPage
        testId={testId ?? 'W-SYSTEM-02'}
        role="alert"
        icon="cloud_off"
        iconClassName="text-danger-text"
        title={title}
        actions={
          onRetry && (
            <Button variant="secondary" fullWidth onClick={onRetry}>
              Try again
            </Button>
          )
        }
      >
        {text}
      </SystemPage>
    );
  }
  return (
    <div
      role="alert"
      data-testid={testId}
      className="flex flex-col items-center gap-3 rounded-l border border-outline-subtle bg-surface-1 px-6 py-8 text-center"
    >
      <Icon name="cloud_off" size={32} className="text-danger-text" />
      <p className="type-title-m text-text-primary">{title}</p>
      <p className="type-body-m text-text-secondary">{text}</p>
      {onRetry && (
        <Button variant="secondary" size="s" icon="refresh" onClick={onRetry}>
          Try again
        </Button>
      )}
    </div>
  );
}
