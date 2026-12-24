import { type ShownToast, ToastContext } from './toastContext.ts';
import { type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export type ToastTone = 'success' | 'info' | 'error';

export interface ToastAction {
  label: string;
  onClick: () => void;
}

const TOAST_MS = 6000;

const TONE_ICONS: Record<ToastTone, { name: string; className: string }> = {
  success: { name: 'check_circle', className: 'text-success-text' },
  info: { name: 'info', className: 'text-text-secondary' },
  error: { name: 'error', className: 'text-danger-text' },
};

/**
 * C-TOAST: a short result ("Added to watchlist"), `role="status"`, gone after 6 s; the timer
 * waits while the pointer or the focus is on it. An action (Undo, View, Retry) runs and closes
 * it. Never the only place an error is shown. `children` replace the message (a link). It is
 * drawn on `document.body`, above every pane (RR-059), and a page can lift it above its own
 * bottom bar with `useToastLift`.
 */
export function Toast({
  message,
  tone = 'info',
  action,
  onDismiss,
  testId,
  label,
  children,
  leading,
  placement = 'bottom',
}: {
  message?: string;
  tone?: ToastTone;
  action?: ToastAction;
  onDismiss: () => void;
  testId?: string;
  /** The status region's name ("New notification"). */
  label?: string;
  children?: ReactNode;
  /** Instead of the tone's icon: the person's avatar or the kind's icon (a live arrival). */
  leading?: ReactNode;
  /** `bottom`: centred at the bottom; `corner`: bottom right (live arrivals on desktop).
   * In a staff area every toast sits bottom right, results without the ✕ (W-ADMIN-05, W-MOD-02). */
  placement?: 'bottom' | 'corner';
}) {
  const [paused, setPaused] = useState({ hover: false, focus: false });
  const dismiss = useRef(onDismiss);
  useEffect(() => {
    dismiss.current = onDismiss;
  }, [onDismiss]);

  const waiting = paused.hover || paused.focus;
  useEffect(() => {
    if (waiting) return;
    const timer = setTimeout(() => dismiss.current(), TOAST_MS);
    return () => clearTimeout(timer);
  }, [waiting]);

  const icon = TONE_ICONS[tone];
  return createPortal(
    <div
      role="status"
      aria-live="polite"
      aria-label={label}
      data-testid={testId}
      onMouseEnter={() => setPaused((now) => ({ ...now, hover: true }))}
      onMouseLeave={() => setPaused((now) => ({ ...now, hover: false }))}
      onFocus={() => setPaused((now) => ({ ...now, focus: true }))}
      onBlur={() => setPaused((now) => ({ ...now, focus: false }))}
      className={cx(
        'fixed z-60 flex enter-toast w-[calc(100vw-var(--spacing)*8)] max-w-100 items-center gap-3 rounded-ticket border border-outline-subtle bg-surface-3 py-2 pr-2 pl-4 text-text-primary shadow-2',
        'bottom-[calc(var(--spacing-bottom-nav)+var(--spacing-4)+var(--toast-lift,0px))] laptop-compact:bottom-[calc(var(--spacing-6)+var(--toast-lift,0px))]',
        placement === 'corner'
          ? 'right-4 laptop-compact:right-6'
          : 'left-1/2 -translate-x-1/2 in-data-[area=staff]:right-6 in-data-[area=staff]:left-auto in-data-[area=staff]:min-h-14 in-data-[area=staff]:translate-x-0',
      )}
    >
      {leading ?? <Icon name={icon.name} size={20} filled className={icon.className} />}
      <div className="min-w-0 flex-1 py-1 type-body-m [overflow-wrap:anywhere]">
        {children ?? message}
      </div>
      {action && (
        <Button
          variant="ghost"
          size="s"
          className="text-accent-text"
          onClick={() => {
            action.onClick();
            dismiss.current();
          }}
        >
          {action.label}
        </Button>
      )}
      <Button
        variant="ghost"
        size="s"
        icon="close"
        label="Dismiss"
        className={cx(placement === 'bottom' && 'in-data-[area=staff]:hidden')}
        onClick={() => dismiss.current()}
      />
    </div>,
    document.body,
  );
}

/** Gives `useToast()` to everything under it; the app shell has one. One toast at a time. */
export function ToastProvider({ children }: { children: ReactNode }) {
  const [toast, setToast] = useState<(ShownToast & { key: number }) | null>(null);
  const show = useCallback(
    (next: ShownToast) => setToast((current) => ({ ...next, key: (current?.key ?? 0) + 1 })),
    [],
  );
  const hide = useCallback(() => setToast(null), []);
  const value = useMemo(() => ({ show }), [show]);
  return (
    <ToastContext.Provider value={value}>
      {children}
      {toast && (
        <Toast
          key={toast.key}
          message={toast.message}
          tone={toast.tone}
          action={toast.action}
          testId={toast.testId}
          onDismiss={hide}
        />
      )}
    </ToastContext.Provider>
  );
}
