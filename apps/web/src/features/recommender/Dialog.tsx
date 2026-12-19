import { type ReactNode, useEffect, useId, useRef } from 'react';

const focusable =
  'button:not([disabled]), a[href], input:not([disabled]), select, textarea, [tabindex]:not([tabindex="-1"])';

/**
 * A modal dialog over the page: named by its title, focus moves into it and stays there (Tab
 * and Shift+Tab wrap around), Escape closes it, and the focus goes back to the element that
 * opened it. Used for the confirmations of W-TWINS-02 (decline, withdraw) and the matched moment,
 * and, as a sheet from the bottom with a hidden title, for the twin detail below 1280 px
 * (W-TWINS-02.detail-phone-web, UI-034).
 */
export default function Dialog({
  title,
  testId,
  children,
  onClose,
  sheet = false,
}: {
  title: string;
  /** A sheet from the bottom of the screen, with the title only for screen readers. */
  sheet?: boolean;
  /** The dialog's test id (`W-TWINS-02.withdraw-confirmation`). */
  testId?: string;
  children: ReactNode;
  onClose: () => void;
}) {
  const titleId = useId();
  const box = useRef<HTMLDivElement>(null);
  // `onClose` changes on every render of the parent; the listener reads the latest one.
  const close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  }, [onClose]);

  useEffect(() => {
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    box.current?.querySelector<HTMLElement>(focusable)?.focus();
    const onKey = (event: KeyboardEvent) => {
      // A dialog opened inside this one (a confirmation in the twin sheet) takes the keys.
      if (box.current?.querySelector('[role="dialog"]')) return;
      if (event.key === 'Escape') {
        close.current();
        return;
      }
      if (event.key !== 'Tab' || !box.current) return;
      const items = [...box.current.querySelectorAll<HTMLElement>(focusable)];
      if (items.length === 0) return;
      const first = items[0];
      const last = items[items.length - 1];
      const inside = box.current.contains(document.activeElement);
      if (event.shiftKey && (document.activeElement === first || !inside)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (document.activeElement === last || !inside)) {
        event.preventDefault();
        first.focus();
      }
    };
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('keydown', onKey);
      // Back to the button that opened the dialog, if it is still on the page.
      if (opener?.isConnected) opener.focus();
    };
  }, []);

  return (
    <div
      className={`fixed inset-0 z-10 flex justify-center bg-black/70 ${
        sheet ? 'items-end' : 'items-center p-4'
      }`}
    >
      <div
        ref={box}
        role="dialog"
        data-testid={testId}
        aria-modal="true"
        aria-labelledby={titleId}
        className={`flex w-full flex-col gap-4 bg-neutral-900 text-neutral-100 ${
          sheet
            ? 'max-h-[85vh] max-w-2xl overflow-y-auto rounded-t-lg p-5'
            : 'max-w-md rounded-lg p-6'
        }`}
      >
        <h2 id={titleId} className={sheet ? 'sr-only' : 'text-xl font-bold'}>
          {title}
        </h2>
        {children}
      </div>
    </div>
  );
}
