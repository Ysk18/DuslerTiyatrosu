import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { callWithFreshToken } from '../../auth/bearer.ts';
import GoogleButton from '../../auth/GoogleButton.tsx';
import { googleClientId } from '../../auth/google.ts';
import { copy, passwordError, sentence, usernameError } from '../../auth/rules.ts';
import { Banner, Button, Confirmation, Dialog, TextField } from '../../design/index.ts';
import { endingSessionHere, useCurrentUser } from '../../api/session.ts';
import { limitEnds, tooManyAttempts, usernameFailure, usernameFrom } from './authState.ts';
import { strengthView, useUsernameCheck, usernameNotes, usePasswordStrength } from './checks.ts';

type Me = Schemas['Me'];

function generalFailure(failure: unknown): string {
  return failure instanceof ApiError && failure.status === 0 ? copy.noConnection : copy.failed;
}

/**
 * Change username (W-ACCOUNT-01.change-username): the same rules and the same availability
 * check as at sign-up (BG-ID-01).
 */
export function UsernameDialog({
  current,
  onClose,
  onSaved,
}: {
  current: string;
  onClose: () => void;
  onSaved: (me: Me) => void;
}) {
  const [value, setValue] = useState(current);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const typed = usernameFrom(value);
  const check = useUsernameCheck(
    typed,
    !typed || typed === current || usernameError(typed) !== null,
  );
  const shownError = error ?? (check.state === 'unavailable' ? check.message : null);

  async function save(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
    const name = usernameFrom(value);
    if (name === current) {
      onClose();
      return;
    }
    const invalid = usernameError(name);
    setError(invalid);
    if (invalid) return;
    setBusy(true);
    try {
      onSaved(
        await api<Me>('/api/users/me/username', { method: 'PATCH', body: { username: name } }),
      );
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === 'rate_limited') {
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else setError(usernameFailure(failure));
      setBusy(false);
    }
  }

  return (
    <Dialog title="Change username" onClose={onClose} testId="W-ACCOUNT-01.username-dialog">
      <form noValidate onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
        <TextField
          testId="W-ACCOUNT-01.new-username"
          label="Username"
          icon="alternate_email"
          name="username"
          autoComplete="username"
          value={value}
          onChange={(next) => {
            setValue(next);
            setError(null);
          }}
          error={shownError}
          notes={shownError ? [] : usernameNotes(check, 'W-ACCOUNT-01')}
          hint="3–30 characters: a–z, 0–9 and _. Your old links stop working."
        />
        <div className="flex flex-col-reverse gap-3 tablet:flex-row tablet:justify-end">
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="primary"
            testId="W-ACCOUNT-01.save-username"
            loading={busy}
            loadingLabel="Saving"
            rateLimitedUntil={limitedUntil}
          >
            Save
          </Button>
        </div>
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
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const me = useCurrentUser();
  // BG-ID-02: the strength preview, with the account's own e-mail and username as hints.
  const meter = strengthView(
    usePasswordStrength(next, { email: me?.email, username: me?.username }),
    'W-ACCOUNT-02',
    !passwordError(next),
  );

  async function change(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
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
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else setErrors({ general: generalFailure(failure) });
      setBusy(false);
    }
  }

  return (
    <Dialog
      testId="W-ACCOUNT-02"
      title="Change password"
      description="Changing it logs you out on every other device."
      onClose={onClose}
    >
      <form noValidate onSubmit={(event) => void change(event)} className="flex flex-col gap-4">
        <TextField
          testId="W-ACCOUNT-02.current-password"
          label="Current password"
          type="password"
          name="current-password"
          autoComplete="current-password"
          value={current}
          onChange={(value) => {
            setCurrent(value);
            setErrors((now) => ({ ...now, current: undefined }));
          }}
          error={errors.current}
        />
        <TextField
          testId="W-ACCOUNT-02.new-password"
          label="New password"
          type="password"
          name="new-password"
          autoComplete="new-password"
          value={next}
          onChange={(value) => {
            setNext(value);
            if (errors.next && !passwordError(value)) {
              setErrors((now) => ({ ...now, next: undefined }));
            }
          }}
          error={errors.next}
          strength={meter.strength}
          notes={errors.next ? [] : meter.notes}
          hint={meter.notes.length ? undefined : 'At least 10 characters.'}
        />
        {errors.general && (
          <Banner variant="inline" tone="danger" icon="error" title="Couldn't change the password">
            {errors.general}
          </Banner>
        )}
        <div className="flex flex-col-reverse gap-3 tablet:flex-row tablet:justify-end">
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="primary"
            testId="W-ACCOUNT-02.change-password"
            loading={busy}
            loadingLabel="Changing"
            rateLimitedUntil={limitedUntil}
          >
            Change password
          </Button>
        </div>
      </form>
    </Dialog>
  );
}

/** "Log out of all devices?" (W-ACCOUNT-01.log-out-of-all-devices), by the sign-in methods. */
export function LogOutEverywhereDialog({
  me,
  onClose,
  onDone,
}: {
  me: Me;
  onClose: () => void;
  onDone: () => void | Promise<void>;
}) {
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function confirm() {
    setBusy(true);
    setError(null);
    try {
      await endingSessionHere(() => callWithFreshToken('/api/auth/logout-all', { method: 'POST' }));
      await onDone();
    } catch (failure) {
      setError(generalFailure(failure));
      setBusy(false);
    }
  }

  const methods = !me.has_password
    ? 'Google.'
    : me.google_linked
      ? 'your password or Google.'
      : 'your password.';
  return (
    <Confirmation
      testId="W-ACCOUNT-01.log-out-of-all-devices"
      title="Log out of all devices?"
      text={`You'll be logged out everywhere, including this browser. Log back in with ${methods}`}
      confirmLabel="Log out everywhere"
      destructive
      busy={busy}
      onConfirm={() => void confirm()}
      onCancel={onClose}
      confirm={{ variant: 'destructive', testId: 'W-ACCOUNT-01.confirm-log-out-everywhere' }}
    >
      {error && (
        <p role="alert" className="type-body-m text-danger-text">
          {error}
        </p>
      )}
    </Confirmation>
  );
}

/**
 * "Delete your account?" (FR-01.19, spec section 6.1): confirmed with the password, or for an
 * account without one by signing in with its Google account again (a fresh ID token). Deleting is
 * immediate and cannot be undone.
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
  const googleHere = googleClientId() !== null;

  async function remove(event: FormEvent) {
    event.preventDefault();
    if (busy || !value) return;
    setBusy(true);
    setError(null);
    try {
      await endingSessionHere(() =>
        callWithFreshToken('/api/auth/account', {
          method: 'DELETE',
          body: me.has_password ? { password: value } : { google_id_token: value },
        }),
      );
      await onDeleted();
    } catch (failure) {
      setError(deleteFailure(failure, me.has_password));
      // A Google confirmation is used up: the user confirms again.
      if (!me.has_password) setValue('');
      setBusy(false);
    }
  }

  return (
    <Dialog testId="W-ACCOUNT-01.delete-dialog" title="Delete your account?" onClose={onClose}>
      <p className="type-body-l text-text-secondary">
        Your cinema, diary, ratings, reviews, lists, matches and messages are deleted now. This
        can't be undone. Rooms you own pass to another member.
      </p>
      <form noValidate onSubmit={(event) => void remove(event)} className="flex flex-col gap-4">
        {me.has_password ? (
          <TextField
            testId="W-ACCOUNT-01.delete-confirmation"
            label="Enter your password to confirm."
            type="password"
            name="current-password"
            autoComplete="current-password"
            value={value}
            onChange={(next) => {
              setValue(next);
              setError(null);
            }}
            error={error}
          />
        ) : googleHere ? (
          <div className="flex flex-col gap-3">
            <p className="type-body-m text-text-secondary">
              {value ? 'Confirmed with Google.' : 'Sign in with Google again to confirm.'}
            </p>
            {!value && (
              <GoogleButton
                testId="W-ACCOUNT-01.delete-google"
                text="continue_with"
                onCredential={(credential) => {
                  setError(null);
                  setValue(credential);
                }}
                onUnavailable={() => setError(copy.failed)}
              />
            )}
            {error && (
              <p
                role="alert"
                data-testid="W-ACCOUNT-01.delete-confirmation-error"
                className="type-body-m text-danger-text"
              >
                {error}
              </p>
            )}
          </div>
        ) : (
          <p className="type-body-m text-text-secondary">
            Google sign-in is not available here. Set a password first, then confirm with it.
          </p>
        )}
        <div className="flex flex-col-reverse gap-3 tablet:flex-row tablet:justify-end">
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="destructive-confirm"
            testId="W-ACCOUNT-01.confirm-delete"
            loading={busy}
            loadingLabel="Deleting"
            disabled={!value}
          >
            Delete account
          </Button>
        </div>
      </form>
    </Dialog>
  );
}

function deleteFailure(failure: unknown, hasPassword: boolean): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'validation') {
    return hasPassword
      ? 'Your password is incorrect. Nothing was deleted.'
      : "Couldn't confirm with Google. Use the Google account connected to Solaris. Nothing was deleted.";
  }
  if (failure.code === 'rate_limited') return tooManyAttempts(failure.retryAfterSeconds);
  if (failure.code === 'conflict') return copy.adminCannotDelete;
  return generalFailure(failure);
}
