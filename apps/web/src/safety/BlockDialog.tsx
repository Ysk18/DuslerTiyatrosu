import { api } from '../api/client.ts';
import { Confirmation } from '../design/index.ts';
import { safetyCopy, useSafetyAction } from './safety.ts';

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

  async function block() {
    const done = await action.run(() =>
      api(`/api/users/me/blocks/${encodeURIComponent(user.id)}`, { method: 'PUT' }),
    );
    if (done) onBlocked(user.username);
  }

  return (
    <Confirmation
      testId="W-SAFETY-02"
      title={`Block @${user.username}?`}
      text={safetyCopy.blockText}
      confirmLabel="Block"
      destructive
      busy={action.busy}
      busyLabel="Blocking"
      hideConfirm={action.gone}
      cancelTestId="W-SAFETY-02.cancel"
      confirm={{
        testId: 'W-SAFETY-02.block',
        // The frame outlines it (W-SAFETY-02), unlike the filled verb of other confirmations.
        variant: 'destructive',
        rateLimitedUntil: action.waitUntil,
      }}
      onConfirm={() => void block()}
      onCancel={onClose}
      returnFocusTo={returnFocusTo}
    >
      {action.error && (
        <p role="alert" className="type-body-m text-danger-text">
          {action.error}
        </p>
      )}
    </Confirmation>
  );
}
