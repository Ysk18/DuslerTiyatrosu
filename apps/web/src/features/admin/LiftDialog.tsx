import type { Schemas } from '@solaris/api-types';
import { useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import Dialog from '../identity/Dialog.tsx';
import {
  actionError,
  isStale,
  formatLongDay,
  paths,
  REASON_MAX,
  ROLE_LABELS,
  type AdminUser,
} from './data.ts';
import { ActionError, Facts } from './dialogParts.tsx';
import { dialogButtons, reasonStyle } from './styles.ts';

const id = 'W-ADMIN-06';

/**
 * W-ADMIN-06: lift a suspension early (UC-04.2 A1). It shows the current suspension and asks
 * why: the reason is required and kept in the user's history for staff (Emre's decision,
 * 2026-12-03); the user does not see it.
 */
export default function LiftDialog({
  user,
  suspension,
  onClose,
  onStale,
  onLifted,
}: {
  user: AdminUser;
  suspension: Schemas['ActiveSuspension'];
  onClose: () => void;
  /** The page is out of date (`403`, `404`, `409`): read the user again. */
  onStale: () => void;
  onLifted: () => void;
}) {
  const [reason, setReason] = useState('');
  const [missing, setMissing] = useState(false);
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const field = useRef<HTMLTextAreaElement>(null);
  const by = suspension.by
    ? ` · by ${suspension.by.name}${suspension.by.deleted ? ' (deleted)' : ''}${
        suspension.by.role ? ` (${ROLE_LABELS[suspension.by.role]})` : ''
      }`
    : '';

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
      await api(paths.suspension(user.id), { method: 'DELETE', body: { reason: trimmed } });
      onLifted();
    } catch (error) {
      setFailed(actionError(error, 'lift', user.username));
      if (isStale(error)) onStale();
      setSending(false);
    }
  }

  return (
    <Dialog testId={id} title={`Lift the suspension for @${user.username}?`} onClose={onClose}>
      <p className="text-sm text-neutral-300">
        They can use Solaris again from their next request, and their profile, reviews and messages
        become visible again.
      </p>
      <Facts title="CURRENT SUSPENSION">
        <span>
          {suspension.ends_at ? `Until ${formatLongDay(suspension.ends_at)}` : 'Until lifted'}
          {by}
        </span>
        <span>{suspension.reason}</span>
      </Facts>
      <div className="flex flex-col gap-1.5">
        <label
          htmlFor={`${id}-reason`}
          className={`text-xs font-semibold ${missing ? 'text-orange-300' : 'text-neutral-300'}`}
        >
          Reason · required
        </label>
        <textarea
          ref={field}
          id={`${id}-reason`}
          data-testid={`${id}.reason`}
          value={reason}
          maxLength={REASON_MAX}
          placeholder="Why you lift it. Only staff see it, in the history."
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
            Add a reason. It is kept in the user's history.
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
          className={dialogButtons.primary}
        >
          {sending ? 'Lifting' : 'Lift suspension'}
        </button>
      </div>
    </Dialog>
  );
}
