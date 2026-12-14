import { type FormEvent, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useCountdown, useFragmentValue } from './hooks.ts';
import { LinkCard, PasswordField } from './parts.tsx';
import { copy, EXPIRED_LINK, formatWait, passwordError, sentence } from './rules.ts';
import { buttonStyles } from './styles.ts';

type State = 'form' | 'saved' | 'expired';

/**
 * W-AUTH-08 · `/reset-password#token=…`, opened from the reset e-mail (E-03). The token is read
 * from the fragment and removed from the address at once; it is sent only with the new password.
 * A weak password keeps the link usable, so the user tries again on the same page.
 */
export default function ResetPasswordPage() {
  const token = useFragmentValue('token');
  const [state, setState] = useState<State>(token ? 'form' : 'expired');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [wait, startWait] = useCountdown();

  async function save(event: FormEvent) {
    event.preventDefault();
    if (busy || wait > 0) return;
    const invalid = passwordError(password);
    setError(invalid);
    if (invalid) return;
    setBusy(true);
    try {
      await api('/api/auth/password/reset', {
        method: 'POST',
        body: { token, new_password: password },
      });
      setState('saved');
    } catch (failure) {
      if (!(failure instanceof ApiError)) setError(copy.failed);
      else if (failure.code === 'validation' && failure.message === EXPIRED_LINK)
        setState('expired');
      else if (failure.code === 'validation') setError(sentence(failure.message));
      else if (failure.code === 'rate_limited') startWait(failure.retryAfterSeconds ?? 60);
      else setError(failure.status === 0 ? copy.noConnection : copy.failed);
    } finally {
      setBusy(false);
    }
  }

  return (
    <LinkCard testId="W-AUTH-08">
      {state === 'form' && (
        <>
          <h1 className="text-4xl font-extrabold uppercase">Set a new password</h1>
          <p className="text-neutral-300">
            At least 10 characters. After saving, other devices are logged out.
          </p>
          <form noValidate onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
            <PasswordField
              testId="W-AUTH-08.new-password"
              label="New password"
              autoComplete="new-password"
              value={password}
              onChange={(event) => setPassword(event.target.value)}
              error={error}
            />
            <button
              type="submit"
              data-testid="W-AUTH-08.save-password"
              disabled={busy || wait > 0}
              aria-busy={busy}
              className={buttonStyles.primary}
            >
              {wait > 0 ? `Try again in ${formatWait(wait)}` : busy ? 'Saving' : 'Save password'}
            </button>
          </form>
        </>
      )}
      {state === 'saved' && (
        <>
          <h1 className="text-4xl font-extrabold uppercase">Password saved</h1>
          <p role="status" className="text-emerald-300">
            Password changed. Other devices were logged out.
          </p>
          <p className="text-neutral-300">Go back to the app and log in with your new password.</p>
          <Link to="/login" data-testid="W-AUTH-08.log-in" className={buttonStyles.primary}>
            Log in
          </Link>
        </>
      )}
      {state === 'expired' && (
        <>
          <h1 className="text-4xl font-extrabold uppercase">This link has expired</h1>
          <p className="text-neutral-300">
            Reset links work for 30 minutes. Ask for a new one from the app or here.
          </p>
          <Link
            to="/forgot-password"
            data-testid="W-AUTH-08.send-new-reset-link"
            className={buttonStyles.primary}
          >
            Send a new reset link
          </Link>
        </>
      )}
    </LinkCard>
  );
}
