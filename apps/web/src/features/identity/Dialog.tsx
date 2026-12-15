import { iconButtonClass } from '../../design/styles.ts';
import Icon from '../../design/Icon.tsx';
import { type ReactNode, useEffect, useId, useRef, useState } from 'react';

const FOCUSABLE =
  'input:not([disabled]), select:not([disabled]), textarea:not([disabled]), button:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';

/**
 * C-DIALOG: a modal over the page, named by its title. Focus moves into it (the first field, or
 * the first button) and stays there; Escape closes it; the focus goes back to the element that
 * opened it (or to `returnFocusTo`, for a dialog that replaces another one, whose opener is
 * already gone). A bottom sheet on phones, centred from 640 px. `eyebrow` stands above the title;
 * `closable` adds the round close button.
 */
export default function Dialog({
  testId,
  title,
  onClose,
  returnFocusTo,
  eyebrow,
  closable = false,
  drawer = false,
  children,
}: {
  testId?: string;
  title: string;
  onClose: () => void;
  returnFocusTo?: HTMLElement | null;
  eyebrow?: ReactNode;
  closable?: boolean;
  /** From 640 px a full-height panel at the left edge, for filters. */
  drawer?: boolean;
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
    <div
      className={`fixed inset-0 z-40 flex items-end justify-center bg-[rgba(5,3,3,.72)] ${drawer ? 'sm:items-stretch sm:justify-start' : 'sm:items-center sm:p-6'}`}
    >
      <div
        ref={box}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        data-testid={testId}
        className={`relative flex max-h-[90vh] w-full flex-col gap-3.5 overflow-y-auto rounded-t-sheet bg-surface-3 p-6 shadow-2xl ${drawer ? 'sm:max-h-none sm:max-w-[340px] sm:rounded-none' : 'max-w-[480px] sm:rounded-sheet'}`}
      >
        {eyebrow}
        <h2
          id={titleId}
          className={`text-[30px] leading-[30px] ${closable && !eyebrow ? 'pr-10' : ''}`}
        >
          {title}
        </h2>
        {children}
        {closable && (
          <button
            type="button"
            aria-label="Close"
            onClick={onClose}
            className={`${iconButtonClass} absolute top-2.5 right-2.5 hover:bg-surface-2`}
          >
            <Icon name="close" />
          </button>
        )}
      </div>
    </div>
  );
}
