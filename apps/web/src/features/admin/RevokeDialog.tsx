import { useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import Dialog from '../identity/Dialog.tsx';
import { isStale, paths, type AdminUser } from './data.ts';
import { ActionError } from './dialogParts.tsx';
import { dialogButtons } from './styles.ts';

const id = 'W-ADMIN-07';

/**
 * W-ADMIN-07: remove a user's blue tick (FR-03.5, UC-03.2). The design also shows a reason for
 * the user; the API takes none yet, so the dialog asks for none (open question for the product
 * owner).
 */
export default function RevokeDialog({
  user,
  onClose,
  onStale,
  onRevoked,
}: {
  user: AdminUser;
  onClose: () => void;
  /** The page is out of date (`403`, `404`, `409`): read the user again. */
  onStale: () => void;
  onRevoked: () => void;
}) {
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);

  async function confirm() {
    setSending(true);
    setFailed(null);
    try {
      await api(paths.revokeVerification(user.id), { method: 'POST' });
      onRevoked();
    } catch (error) {
      setFailed(
        error instanceof ApiError && error.status === 404
          ? `@${user.username} no longer has a blue tick. Nothing has changed.`
          : error instanceof ApiError && error.status === 403
            ? "You can't do this. Reload the page to see what changed."
            : "The blue tick wasn't removed. Nothing has changed. Try again.",
      );
      if (isStale(error)) onStale();
      setSending(false);
    }
  }

  return (
    <Dialog testId={id} title={`Revoke the blue tick for @${user.username}?`} onClose={onClose}>
      <p className="text-sm text-neutral-300">
        The tick disappears everywhere, and they can no longer create public rooms. Their existing
        rooms stay. They are told in their notifications and can apply again.
      </p>
      {failed && <ActionError testId={`${id}.error`}>{failed}</ActionError>}
      <div className="flex justify-end gap-2">
        <button type="button" onClick={onClose} className={dialogButtons.cancel}>
          Cancel
        </button>
        <button
          type="button"
          data-testid={`${id}.confirm`}
          disabled={sending}
          onClick={() => void confirm()}
          className={dialogButtons.danger}
        >
          {sending ? 'Revoking' : 'Revoke blue tick'}
        </button>
      </div>
    </Dialog>
  );
}
