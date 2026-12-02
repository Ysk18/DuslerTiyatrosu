import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { callWithFreshToken } from './bearer.ts';
import Dialog from './Dialog.tsx';
import { useCountdown } from './hooks.ts';
import { Field, PasswordField } from './parts.tsx';
import { copy, formatWait, passwordError, sentence, usernameError } from './rules.ts';
import { buttonStyles } from './styles.ts';

type Me = Schemas['Me'];

function Actions({ children }: { children: React.ReactNode }) {
  return <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">{children}</div>;
}

function CancelButton({ onClick }: { onClick: () => void }) {
  return (
    <button type="button" onClick={onClick} className={buttonStyles.small}>
      Cancel
    </button>
  );
}

/** What to say for a failure that is not about a field. */
function generalFailure(error: unknown): string {
  return error instanceof ApiError && error.status === 0 ? copy.noConnection : copy.failed;
}

/** Change username (the web form of M-ACCOUNT-02): the same rules as at sign-up. */
export function UsernameDialog({
  current,
  onClose,
  onSaved,
}: {
  current: string;
  onClose: () => void;
  onSaved: (me: Me) => void;
}) {
  const [username, setUsername] = useState(current);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function save(event: FormEvent) {
    event.preventDefault();
    const name = username.trim().toLowerCase();
    if (name === current) return onClose();
    const invalid = usernameError(name);
    setError(invalid);
    if (invalid || busy) return;
    setBusy(true);
    try {
      onSaved(
        await api<Me>('/api/users/me/username', { method: 'PATCH', body: { username: name } }),
      );
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === 'conflict') setError(copy.usernameTaken);
      else if (failure instanceof ApiError && failure.code === 'validation') {
        setError(sentence(failure.message));
      } else if (failure instanceof ApiError && failure.code === 'rate_limited') {
        setError(`Too many changes. Try again in ${formatWait(failure.retryAfterSeconds ?? 60)}.`);
      } else setError(generalFailure(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog title="Change username" onClose={onClose}>
      <form noValidate onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
        <Field
          testId="W-ACCOUNT-01.new-username"
          label="New username"
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          prefix="@"
          value={username}
          onChange={(event) => setUsername(event.target.value)}
          error={error}
          help="3–30 characters: a–z, 0–9 and _"
        />
        <Actions>
          <CancelButton onClick={onClose} />
          <button
            type="submit"
            data-testid="W-ACCOUNT-01.save-username"
            disabled={busy}
            className={`${buttonStyles.small} border-0 bg-rose-700 text-white hover:bg-rose-600`}
          >
            Save
          </button>
        </Actions>
      </form>
    </Dialog>
  );
}

/** W-ACCOUNT-02 · Change password. Other sessions end; this one stays (spec section 7.2). */
export function PasswordDialog({
  onClose,
  onChanged,
}: {
  onClose: () => void;
  onChanged: () => void;
}) {
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [errors, setErrors] = useState<{ current?: string; next?: string; general?: string }>({});
  const [busy, setBusy] = useState(false);
  const [wait, startWait] = useCountdown();

  async function change(event: FormEvent) {
    event.preventDefault();
    if (busy || wait > 0) return;
    const invalid = passwordError(next);
    if (invalid || !current) {
      setErrors({ next: invalid ?? undefined, current: current ? undefined : copy.currentMissing });
      return;
    }
    setErrors({});
    setBusy(true);
    try {
      // No retry: a 401 is a wrong password, and every attempt counts (5 per 15 minutes).
      await callWithFreshToken(
        '/api/auth/password/change',
        { method: 'POST', body: { current_password: current, new_password: next } },
        { retry: false },
      );
      onChanged();
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 401) {
        setErrors({ current: copy.currentWrong });
      } else if (failure instanceof ApiError && failure.code === 'validation') {
        setErrors({ next: sentence(failure.message) });
      } else if (failure instanceof ApiError && failure.code === 'rate_limited') {
        startWait(failure.retryAfterSeconds ?? 60);
      } else setErrors({ general: generalFailure(failure) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog testId="W-ACCOUNT-02" title="Change password" onClose={onClose}>
      <p className="text-neutral-300">Changing it logs you out on every other device.</p>
      <form noValidate onSubmit={(event) => void change(event)} className="flex flex-col gap-4">
        <PasswordField
          testId="W-ACCOUNT-02.current-password"
          label="Current password"
          autoComplete="current-password"
          value={current}
          onChange={(event) => setCurrent(event.target.value)}
          error={errors.current}
        />
        <PasswordField
          testId="W-ACCOUNT-02.new-password"
          label="New password"
          autoComplete="new-password"
          value={next}
          onChange={(event) => setNext(event.target.value)}
          error={errors.next}
          help="At least 10 characters."
        />
        {errors.general && (
          <p role="alert" className="text-sm text-orange-300">
            {errors.general}
          </p>
        )}
        <Actions>
          <CancelButton onClick={onClose} />
          <button
            type="submit"
            data-testid="W-ACCOUNT-02.change-password"
            disabled={busy || wait > 0}
            className={`${buttonStyles.small} border-0 bg-rose-700 text-white hover:bg-rose-600`}
          >
            {wait > 0 ? `Try again in ${formatWait(wait)}` : 'Change password'}
          </button>
        </Actions>
      </form>
    </Dialog>
  );
}

/** "Log out of all devices?" (W-ACCOUNT-01.log-out-of-all-devices). */
export function LogOutEverywhereDialog({
  onClose,
  onDone,
}: {
  onClose: () => void;
  onDone: () => void | Promise<void>;
}) {
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function confirm() {
    setBusy(true);
    try {
      await callWithFreshToken('/api/auth/logout-all', { method: 'POST' });
      await onDone();
    } catch (failure) {
      setError(generalFailure(failure));
      setBusy(false);
    }
  }

  return (
    <Dialog title="Log out of all devices?" onClose={onClose}>
      <p className="text-neutral-300">
        You'll be logged out everywhere, including this browser. Log back in with your password.
      </p>
      {error && (
        <p role="alert" className="text-sm text-orange-300">
          {error}
        </p>
      )}
      <Actions>
        <CancelButton onClick={onClose} />
        <button
          type="button"
          data-testid="W-ACCOUNT-01.confirm-log-out-everywhere"
          disabled={busy}
          onClick={() => void confirm()}
          className={buttonStyles.dangerConfirm}
        >
          Log out everywhere
        </button>
      </Actions>
    </Dialog>
  );
}

/**
 * "Delete your account?" (FR-01.19, spec section 6.1): confirmed with the password, or with the
 * username for an account that has none. Deleting is immediate and cannot be undone.
 */
export function DeleteAccountDialog({
  me,
  onClose,
  onDeleted,
}: {
  me: Me;
  onClose: () => void;
  onDeleted: () => void | Promise<void>;
}) {
  const [value, setValue] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function remove(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      await callWithFreshToken('/api/auth/account', {
        method: 'DELETE',
        body: me.has_password ? { password: value } : { username: value.trim() },
      });
      await onDeleted();
    } catch (failure) {
      setError(deleteFailure(failure, me.has_password));
      setBusy(false);
    }
  }

  return (
    <Dialog testId="W-ACCOUNT-01.delete-dialog" title="Delete your account?" onClose={onClose}>
      <p className="text-neutral-300">
        Your cinema, diary, ratings, reviews, lists, matches and messages are deleted now. This
        can't be undone. Rooms you own pass to another member.
      </p>
      <form noValidate onSubmit={(event) => void remove(event)} className="flex flex-col gap-4">
        <p className="text-sm text-neutral-300">
          {me.has_password ? 'Enter your password to confirm.' : 'Type your username to confirm.'}
        </p>
        {me.has_password ? (
          <PasswordField
            testId="W-ACCOUNT-01.delete-confirmation"
            label="Password"
            autoComplete="current-password"
            value={value}
            onChange={(event) => setValue(event.target.value)}
            error={error}
          />
        ) : (
          <Field
            testId="W-ACCOUNT-01.delete-confirmation"
            label="Username"
            autoComplete="off"
            autoCapitalize="none"
            spellCheck={false}
            value={value}
            onChange={(event) => setValue(event.target.value)}
            error={error}
          />
        )}
        <Actions>
          <CancelButton onClick={onClose} />
          <button
            type="submit"
            data-testid="W-ACCOUNT-01.confirm-delete"
            disabled={busy || value.length === 0}
            className={buttonStyles.dangerConfirm}
          >
            Delete account
          </button>
        </Actions>
      </form>
    </Dialog>
  );
}

function deleteFailure(failure: unknown, hasPassword: boolean): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'validation') {
    return hasPassword
      ? 'Your password is incorrect. Nothing was deleted.'
      : "The username doesn't match. Nothing was deleted.";
  }
  if (failure.code === 'rate_limited') {
    const minutes = Math.max(1, Math.ceil((failure.retryAfterSeconds ?? 60) / 60));
    return `Too many attempts. Try again in ${minutes} ${minutes === 1 ? 'minute' : 'minutes'}.`;
  }
  if (failure.code === 'conflict') return copy.adminCannotDelete;
  return generalFailure(failure);
}
