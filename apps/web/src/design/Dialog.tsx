import { type ReactNode, type RefObject, useEffect, useId, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { useMediaQuery } from './hooks.ts';

const FOCUSABLE =
  'input:not([disabled]), select:not([disabled]), textarea:not([disabled]), button:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';

/** Open modals, newest last: only the top one answers Escape and Tab. */
const stack: symbol[] = [];
/**
 * The page's own `overflow`, saved when the first dialog opens and put back when the last one
 * closes. Each dialog saving and restoring its own left the page locked when two dialogs closed
 * in the order they opened (the second put back the first's `hidden`).
 */
let pageOverflow = '';

export interface DialogProps {
  title: string;
  onClose: () => void;
  children?: ReactNode;
  /** The buttons at the bottom: Cancel first, then the verb. */
  actions?: ReactNode;
  /** Keeps the actions side by side on a phone too, instead of one above the other. */
  actionsInRow?: boolean;
  testId?: string;
  /** `m` 480 px wide (forms, confirmations), `l` 640 px (pickers, longer forms). */
  size?: 'm' | 'l';
  /** `auto`: a bottom sheet under 768 px, a centred dialog from 768 px (C-DIALOG). */
  presentation?: 'auto' | 'dialog' | 'sheet';
  /** Where the focus goes on close, when this dialog replaces another one (report → block). */
  returnFocusTo?: HTMLElement | null;
  /** The element focused on open; the first field or button when not given. */
  initialFocus?: RefObject<HTMLElement | null>;
  /** Hides the ✕ (a dialog that must be answered). The ✕ is `<testId>.close`. */
  showClose?: boolean;
  /** A line under the title, read as the dialog's description. */
  description?: ReactNode;
  /**
   * `display` (default): the condensed display title. `plain`: a sans title-l, as the staff
   * dialogs draw it (W-ADMIN-04..07, W-MOD-02..03).
   */
  titleStyle?: 'display' | 'plain';
  /** A small mono label above the title ("REMOVE"), part of the dialog's look, not its name. */
  eyebrow?: string;
  /** The title names the dialog for screen readers only (the content shows it another way). */
  hideTitle?: boolean;
}

/**
 * C-DIALOG (web secondary surfaces; a C-BOTTOM-SHEET under 768 px). A modal named by its title:
 * the focus moves in (the first field or button, or `initialFocus`) and stays in; Escape and ✕
 * close it; the focus goes back to the element that opened it.
 */
export function Dialog({
  title,
  onClose,
  children,
  actions,
  actionsInRow = false,
  testId,
  size = 'm',
  presentation = 'auto',
  returnFocusTo,
  initialFocus,
  showClose = true,
  description,
  titleStyle = 'display',
  eyebrow,
  hideTitle = false,
}: DialogProps) {
  const titleId = useId();
  const descriptionId = useId();
  const box = useRef<HTMLDivElement>(null);
  const wide = useMediaQuery('(min-width: 768px)');
  const sheet = presentation === 'sheet' || (presentation === 'auto' && !wide);
  const [opener] = useState(() =>
    returnFocusTo !== undefined
      ? returnFocusTo
      : typeof document === 'undefined'
        ? null
        : (document.activeElement as HTMLElement | null),
  );
  const close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  }, [onClose]);

  useEffect(() => {
    const me = Symbol('dialog');
    if (stack.length === 0) pageOverflow = document.body.style.overflow;
    stack.push(me);
    const root = box.current;
    (initialFocus?.current ?? root?.querySelector<HTMLElement>(FOCUSABLE))?.focus();
    document.body.style.overflow = 'hidden';

    function onKey(event: KeyboardEvent) {
      if (stack[stack.length - 1] !== me) return;
      if (event.key === 'Escape') {
        event.stopPropagation();
        event.preventDefault();
        close.current();
        return;
      }
      if (event.key !== 'Tab' || !root) return;
      const items = [...root.querySelectorAll<HTMLElement>(FOCUSABLE)];
      if (items.length === 0) return;
      const first = items[0];
      const last = items[items.length - 1];
      const inside = root.contains(document.activeElement);
      if (event.shiftKey && (document.activeElement === first || !inside)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (document.activeElement === last || !inside)) {
        event.preventDefault();
        first.focus();
      }
    }
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('keydown', onKey);
      stack.splice(stack.indexOf(me), 1);
      if (stack.length === 0) document.body.style.overflow = pageOverflow;
      if (opener?.isConnected) opener.focus();
    };
    // `initialFocus` is read once, on open.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [opener]);

  return createPortal(
    <div
      className={cx(
        'fixed inset-0 z-50 flex justify-center',
        // The dark layer. In a staff area it covers only the content: the sidebar and the staff
        // bar stay bright and the dialog is centred beside them (W-ADMIN, W-MOD; `--layer-*` is
        // set by the shell). This element still covers the window, so nothing else is clickable.
        'pt-(--layer-top,0px) pl-(--layer-left,0px) before:pointer-events-none before:absolute before:top-(--layer-top,0px) before:right-0 before:bottom-0 before:left-(--layer-left,0px) before:enter-fade before:bg-scrim-default before:content-[""]',
        sheet ? 'items-end' : 'items-center',
      )}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) close.current();
      }}
    >
      <div
        ref={box}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={description ? descriptionId : undefined}
        data-testid={testId}
        data-presentation={sheet ? 'sheet' : 'dialog'}
        className={cx(
          !sheet && 'mx-6 my-3',
          'relative flex w-full flex-col gap-4 overflow-y-auto bg-surface-3 text-text-primary shadow-4',
          sheet
            ? 'enter-sheet max-h-[92dvh] rounded-t-sheet px-5 pt-3 pb-[calc(var(--spacing-5)+env(safe-area-inset-bottom))]'
            : cx(
                'enter-dialog max-h-[calc(100dvh-var(--layer-top,0px)-var(--spacing-6))] rounded-sheet p-6',
                size === 'l' ? 'max-w-160' : 'max-w-120',
              ),
        )}
      >
        {sheet && (
          <span
            aria-hidden="true"
            className="-order-2 mx-auto h-1 w-9 shrink-0 rounded-full bg-outline-strong"
          />
        )}
        <div className={cx('flex flex-col gap-1', showClose && 'pr-10')}>
          {eyebrow && (
            <span
              aria-hidden="true"
              className="type-mono-s tracking-widest text-text-secondary uppercase"
            >
              {eyebrow}
            </span>
          )}
          <h2
            id={titleId}
            className={cx(
              '[overflow-wrap:anywhere]',
              titleStyle === 'plain' ? 'type-title-l' : 'type-display-m',
              hideTitle && 'sr-only',
            )}
          >
            {title}
          </h2>
          {description && (
            <div id={descriptionId} className="type-body-m text-text-secondary">
              {description}
            </div>
          )}
        </div>
        {children}
        {actions && (
          <div
            className={cx(
              'flex gap-3 tablet:flex-row tablet:justify-end',
              actionsInRow ? 'flex-row' : 'flex-col-reverse',
            )}
          >
            {actions}
          </div>
        )}
        {showClose && (
          <Button
            variant="ghost"
            size="s"
            icon="close"
            label="Close"
            testId={testId ? `${testId}.close` : undefined}
            onClick={() => close.current()}
            className={cx('absolute right-3', sheet ? 'top-4' : 'top-3')}
          />
        )}
      </div>
    </div>,
    document.body,
  );
}
