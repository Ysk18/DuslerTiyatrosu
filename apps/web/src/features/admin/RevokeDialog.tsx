import { useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import Dialog from '../identity/Dialog.tsx';
import { isStale, paths, type AdminUser } from './data.ts';
import { ActionError } from './dialogParts.tsx';
import { dialogButtons, reasonStyle } from './styles.ts';

const id = 'W-ADMIN-07';
/** The API's limit on the reason (`RevokeRequest.reason`). */
const REASON_MAX = 500;

/**
 * W-ADMIN-07: remove a user's blue tick (FR-03.5, UC-03.2) with a reason the user sees on their
 * status card. The reason is required (product owner, 2026-12-06).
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
  const [reason, setReason] = useState('');
  const [missing, setMissing] = useState(false);
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const field = useRef<HTMLTextAreaElement>(null);

  async function confirm() {
    const trimmed = reason.trim();
    if (!trimmed) {
      setMissing(true);
      field.current?.focus();
      return;
    }
    setSending(true);
    setFailed(null);
    try {
      await api(paths.revokeVerification(user.id), { method: 'POST', body: { reason: trimmed } });
      onRevoked();
    } catch (error) {
      setFailed(
        error instanceof ApiError && error.status === 404
          ? `@${user.username} no longer has a blue tick. Nothing has changed.`
          : error instanceof ApiError && error.status === 403
            ? "You can't do this. Reload the page to see what changed."
            : error instanceof ApiError && error.status === 422
              ? 'Check the reason, then try again.'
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
      <div className="flex flex-col gap-1.5">
        <label
          htmlFor={`${id}-reason`}
          className={`text-xs font-semibold ${missing ? 'text-orange-300' : 'text-neutral-300'}`}
        >
          Reason · shown to the user
        </label>
        <textarea
          ref={field}
          id={`${id}-reason`}
          data-testid={`${id}.reason`}
          value={reason}
          maxLength={REASON_MAX}
          aria-invalid={missing || undefined}
          aria-describedby={missing ? `${id}-reason-error` : undefined}
          onChange={(event) => {
            setReason(event.target.value);
            setMissing(false);
          }}
          className={reasonStyle}
        />
        {missing && (
          <span id={`${id}-reason-error`} className="text-xs text-orange-300">
            Add a reason. They see it on their status card.
          </span>
        )}
      </div>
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
