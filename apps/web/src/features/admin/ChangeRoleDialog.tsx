import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import Dialog from '../identity/Dialog.tsx';
import {
  actionError,
  isStale,
  paths,
  ROLE_LABELS,
  ROLES,
  type AdminUser,
  type UserRole,
} from './data.ts';
import { ActionError, Who } from './dialogParts.tsx';
import { dialogButtons } from './styles.ts';

const id = 'W-ADMIN-04';

const DESCRIPTIONS: Record<UserRole, string> = {
  user: 'Uses Solaris as usual. No staff tools.',
  moderator:
    'Works the moderation queue: hides content, handles reports and can suspend for up to 30 days.',
  admin:
    'Everything a moderator can do, plus users, roles, suspensions, verification and statistics.',
};

/**
 * W-ADMIN-04: change a user's role (FR-04.3), always confirmed. The confirm button names the
 * result and stays disabled on the current role. The new role applies from their next request.
 */
export default function ChangeRoleDialog({
  user,
  preselect,
  onClose,
  onStale,
  onChanged,
}: {
  user: AdminUser;
  /** The role chosen when the dialog opens (Undo opens it on the previous role). */
  preselect?: UserRole;
  onClose: () => void;
  /** The page is out of date (`403`, `404`, `409`): read the user again. */
  onStale: () => void;
  onChanged: (role: UserRole) => void;
}) {
  const [role, setRole] = useState<UserRole>(preselect ?? user.role);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const chosen = useRef<HTMLInputElement>(null);

  // Open on the chosen role rather than the first one (C-DIALOG focuses the first field).
  useEffect(() => chosen.current?.focus(), []);

  async function confirm() {
    setSending(true);
    setError(null);
    try {
      await api(paths.role(user.id), { method: 'PUT', body: { role } });
      onChanged(role);
    } catch (failure) {
      setError(actionError(failure, 'role', user.username));
      if (isStale(failure)) onStale();
      setSending(false);
    }
  }

  return (
    <Dialog testId={id} title={`Change role for @${user.username}`} onClose={onClose}>
      <Who user={user} />
      <fieldset className="flex flex-col gap-2">
        <legend className="sr-only">Role</legend>
        {ROLES.map((option) => (
          <label
            key={option}
            className={`flex cursor-pointer items-start gap-3 rounded-lg px-3 py-3 ${
              option === role
                ? 'border-2 border-rose-400 bg-rose-950'
                : 'border border-neutral-700 bg-neutral-800'
            }`}
          >
            <input
              type="radio"
              name="role"
              value={option}
              checked={option === role}
              ref={option === role ? chosen : undefined}
              onChange={() => setRole(option)}
              data-testid={`${id}.role-${option}`}
              aria-describedby={`${id}-${option}`}
              className="mt-1 accent-rose-500"
            />
            <span className="flex flex-col gap-0.5">
              <span className="flex items-center gap-2 font-semibold">
                {ROLE_LABELS[option]}
                {option === user.role && (
                  <span className="rounded border border-neutral-500 px-1.5 font-mono text-[10px] text-neutral-300">
                    CURRENT
                  </span>
                )}
              </span>
              <span id={`${id}-${option}`} className="text-sm text-neutral-300">
                {DESCRIPTIONS[option]}
              </span>
            </span>
          </label>
        ))}
      </fieldset>
      <p className="text-sm text-neutral-300">The new role applies from their next request.</p>
      {error && <ActionError testId={`${id}.error`}>{error}</ActionError>}
      <div className="flex justify-end gap-2">
        <button type="button" onClick={onClose} className={dialogButtons.cancel}>
          Cancel
        </button>
        <button
          type="button"
          data-testid={`${id}.confirm`}
          disabled={role === user.role || sending}
          onClick={() => void confirm()}
          className={dialogButtons.primary}
        >
          Make {ROLE_LABELS[role]}
        </button>
      </div>
    </Dialog>
  );
}
