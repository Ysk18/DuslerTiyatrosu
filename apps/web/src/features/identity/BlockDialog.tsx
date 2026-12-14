import { useEffect, useRef } from 'react';
import { api } from '../../api/client.ts';
import Dialog from './Dialog.tsx';
import { safetyCopy, useSafetyAction, waitingLabel } from './safety.ts';
import { buttonStyles } from './styles.ts';

/**
 * W-SAFETY-02 · Block dialog (FR-02.6): the confirmation before blocking a user, for any page
 * that offers "Block @name" (a cinema's ⋯ menu, a conversation, the report dialog's "Also
 * block"). Block sends `PUT /api/users/me/blocks/{id}`, then `onBlocked(username)`: the page
 * shows `blockedToast(username)` and leaves content that is now hidden. The answer is `204` for
 * any existing account, so nothing here can tell that the other side blocked the user.
 */
export default function BlockDialog({
  user,
  onClose,
  onBlocked,
  returnFocusTo,
}: {
  user: { id: string; username: string };
  onClose: () => void;
  onBlocked: (username: string) => void;
  /** Where the focus goes on close, when this dialog replaces another one (report → block). */
  returnFocusTo?: HTMLElement | null;
}) {
  const action = useSafetyAction();
  const cancel = useRef<HTMLButtonElement>(null);
  // Block disappears when the account is gone: keep the focus inside the dialog.
  useEffect(() => {
    if (action.gone) cancel.current?.focus();
  }, [action.gone]);

  async function block() {
    const done = await action.run(() =>
      api(`/api/users/me/blocks/${encodeURIComponent(user.id)}`, { method: 'PUT' }),
    );
    if (done) onBlocked(user.username);
  }

  return (
    <Dialog
      testId="W-SAFETY-02"
      title={`Block @${user.username}?`}
      onClose={onClose}
      returnFocusTo={returnFocusTo}
    >
      <p className="text-neutral-300">{safetyCopy.blockText}</p>
      {action.error && (
        <p role="alert" className="text-sm text-orange-300">
          {action.error}
        </p>
      )}
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        <button
          ref={cancel}
          type="button"
          data-testid="W-SAFETY-02.cancel"
          onClick={onClose}
          className={buttonStyles.small}
        >
          Cancel
        </button>
        {!action.gone && (
          <button
            type="button"
            data-testid="W-SAFETY-02.block"
            disabled={action.busy || action.wait > 0}
            onClick={() => void block()}
            className={buttonStyles.dangerConfirm}
          >
            {waitingLabel('Block', action.wait)}
          </button>
        )}
      </div>
    </Dialog>
  );
}
