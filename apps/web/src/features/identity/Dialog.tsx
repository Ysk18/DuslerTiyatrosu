import { type ReactNode, useEffect, useId, useRef, useState } from 'react';

const FOCUSABLE =
  'input:not([disabled]), select:not([disabled]), textarea:not([disabled]), button:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';

/**
 * C-DIALOG: a modal over the page, named by its title. Focus moves into it (the first field, or
 * the first button) and stays there; Escape closes it; the focus goes back to the element that
 * opened it (or to `returnFocusTo`, for a dialog that replaces another one, whose opener is
 * already gone). A bottom sheet on phones, centred from 640 px.
 */
export default function Dialog({
  testId,
  title,
  onClose,
  returnFocusTo,
  children,
}: {
  testId?: string;
  title: string;
  onClose: () => void;
  returnFocusTo?: HTMLElement | null;
  children: ReactNode;
}) {
  const titleId = useId();
  const box = useRef<HTMLDivElement>(null);
  const [opener] = useState(() =>
    returnFocusTo !== undefined
      ? returnFocusTo
      : typeof document === 'undefined'
        ? null
        : (document.activeElement as HTMLElement | null),
  );
  // The listener reads the latest `onClose` without re-subscribing.
  const close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  }, [onClose]);

  useEffect(() => {
    const root = box.current;
    root?.querySelector<HTMLElement>(FOCUSABLE)?.focus();
    function onKey(event: KeyboardEvent) {
      if (event.key === 'Escape') {
        event.stopPropagation();
        close.current();
        return;
      }
      if (event.key !== 'Tab' || !root) return;
      const items = [...root.querySelectorAll<HTMLElement>(FOCUSABLE)];
      if (items.length === 0) return;
      const first = items[0];
      const last = items[items.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    }
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('keydown', onKey);
      opener?.focus();
    };
  }, [opener]);

  return (
    <div className="fixed inset-0 z-40 flex items-end justify-center bg-black/70 sm:items-center sm:p-6">
      <div
        ref={box}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        data-testid={testId}
        className="flex w-full max-w-[480px] flex-col gap-4 rounded-t-2xl bg-neutral-900 p-6 shadow-2xl ring-1 ring-neutral-700 sm:rounded-2xl"
      >
        <h2 id={titleId} className="text-2xl font-extrabold uppercase">
          {title}
        </h2>
        {children}
      </div>
    </div>
  );
}
