import { type ReactNode, useEffect, useRef } from 'react';
import { Button, type ButtonProps } from './Button.tsx';
import { Dialog } from './Dialog.tsx';

/**
 * C-CONFIRMATION: one pattern for every confirmation, a dialog (a sheet on phones). The title is
 * a question ("Block @deniz?"), the text says the consequence plainly, Cancel comes first and has
 * the focus, the verb is destructive-confirm when it destroys or hides something.
 *
 * `children` go under the text (an error with `role="alert"`). `confirm` adds props to the verb
 * button (`rateLimitedUntil`, `testId`); `hideConfirm` drops it (the target is gone).
 */
export function Confirmation({
  title,
  text,
  confirmLabel,
  cancelLabel = 'Cancel',
  destructive = false,
  busy = false,
  busyLabel,
  onConfirm,
  onCancel,
  testId,
  cancelTestId,
  confirm,
  hideConfirm = false,
  returnFocusTo,
  titleStyle,
  children,
}: {
  title: string;
  text?: ReactNode;
  confirmLabel: string;
  cancelLabel?: string;
  destructive?: boolean;
  busy?: boolean;
  busyLabel?: string;
  onConfirm: () => void;
  onCancel: () => void;
  testId?: string;
  cancelTestId?: string;
  confirm?: Partial<ButtonProps>;
  hideConfirm?: boolean;
  returnFocusTo?: HTMLElement | null;
  /** The staff pages' plain title (see `Dialog`). */
  titleStyle?: 'display' | 'plain';
  children?: ReactNode;
}) {
  const cancel = useRef<HTMLButtonElement>(null);
  // The verb went away (the target is gone): Cancel is the way out, so it gets the focus.
  useEffect(() => {
    if (hideConfirm) cancel.current?.focus();
  }, [hideConfirm]);
  return (
    <Dialog
      title={title}
      onClose={onCancel}
      testId={testId}
      initialFocus={cancel}
      returnFocusTo={returnFocusTo}
      titleStyle={titleStyle}
      actions={
        <>
          <Button ref={cancel} variant="secondary" testId={cancelTestId} onClick={onCancel}>
            {cancelLabel}
          </Button>
          {!hideConfirm && (
            <Button
              variant={destructive ? 'destructive-confirm' : 'primary'}
              loading={busy}
              loadingLabel={busyLabel}
              onClick={onConfirm}
              {...confirm}
            >
              {confirmLabel}
            </Button>
          )}
        </>
      }
    >
      {text && <div className="type-body-l text-text-secondary">{text}</div>}
      {children}
    </Dialog>
  );
}
