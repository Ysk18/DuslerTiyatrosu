import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { useFragmentValue } from '../../auth/hooks.ts';
import { copy, EXPIRED_LINK, passwordError, sentence } from '../../auth/rules.ts';
import { Button, ButtonLink, TextField, useSecondsUntil } from '../../design/index.ts';
import { limitEnds } from './authState.ts';
import { strengthView, usePasswordStrength } from './checks.ts';
import { LinkPage } from './ui.tsx';

type State = 'checking' | 'form' | 'saved' | 'expired' | 'no-token';

/**
 * W-AUTH-08 · `/reset-password#token=…`, opened from the reset e-mail (E-03). The token is read
 * from the fragment and removed from the address at once; it is sent only with the new password.
 * A weak password keeps the link usable, so the user tries again on the same page. Without a
 * token (a reload: it is kept nowhere, so nobody finds it later) the page asks to open the mail
 * link again, which still works (WID-002); with one, the link is checked on open without
 * using it (BG-ID-03, UI-060), so a used or expired link says so before the form. A check that
 * cannot answer shows the form: Save still decides. The strength meter follows the typing
 * (BG-ID-02). Another link pasted into the same tab starts the page anew.
 */
export default function ResetPasswordScreen() {
  const token = useFragmentValue('token');
  return <ResetPassword key={token} token={token} />;
}

function ResetPassword({ token }: { token: string | null }) {
  const [state, setState] = useState<State>(token ? 'checking' : 'no-token');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const limited = useSecondsUntil(limitedUntil) > 0;
  const input = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const checked = useRef(false);
  const meter = strengthView(usePasswordStrength(password), 'W-AUTH-08', !passwordError(password));

  useEffect(() => {
    if (!token || checked.current) return;
    checked.current = true;
    api('/api/auth/password/reset/check', {
      method: 'POST',
      body: { token } satisfies Schemas['ResetCheckRequest'],
    })
      .then(() => setState('form'))
      .catch((failure) =>
        setState(failure instanceof ApiError && failure.code === 'validation' ? 'expired' : 'form'),
      );
  }, [token]);

  useEffect(() => {
    if (state === 'form') input.current?.focus();
  }, [state]);

  async function save(event: FormEvent) {
    event.preventDefault();
    if (busy || limited) return;
    const invalid = passwordError(password);
    setError(invalid);
    if (invalid) {
      input.current?.focus();
      return;
    }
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
      else if (failure.code === 'rate_limited') {
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else setError(failure.status === 0 ? copy.noConnection : copy.failed);
    } finally {
      setBusy(false);
    }
  }

  if (state === 'checking') {
    return (
      <LinkPage testId="W-AUTH-08" busy title="Checking your link">
        <p role="status">One moment…</p>
      </LinkPage>
    );
  }
  if (state === 'saved') {
    return (
      <LinkPage
        testId="W-AUTH-08"
        icon="check_circle"
        iconTone="success"
        title="Password saved"
        actions={
          <ButtonLink to={paths.login()} variant="primary" fullWidth testId="W-AUTH-08.log-in">
            Log in
          </ButtonLink>
        }
      >
        <p role="status">
          Password changed. Other devices were logged out. Go back to the app and log in with your
          new password, or log in here.
        </p>
      </LinkPage>
    );
  }
  if (state === 'expired' || state === 'no-token') {
    const expired = state === 'expired';
    return (
      <LinkPage
        testId="W-AUTH-08"
        icon={expired ? 'schedule' : 'link'}
        title={expired ? 'This link has expired' : 'Open the link again'}
        actions={
          <ButtonLink
            to={paths.forgotPassword()}
            variant="primary"
            fullWidth
            testId="W-AUTH-08.send-new-reset-link"
          >
            Send a new reset link
          </ButtonLink>
        }
      >
        {expired
          ? 'This link has expired. Ask for a new one. Reset links work for 30 minutes.'
          : 'For your security this page forgets the link when it reloads. Open it again from your e-mail, or ask for a new one. Reset links work for 30 minutes.'}
      </LinkPage>
    );
  }
  return (
    <LinkPage testId="W-AUTH-08" title="Set a new password" align="start">
      <p>At least 10 characters. After saving, other devices are logged out.</p>
      <form noValidate onSubmit={(event) => void save(event)} className="mt-4 flex flex-col gap-4">
        <TextField
          testId="W-AUTH-08.new-password"
          label="New password"
          type="password"
          name="new-password"
          autoComplete="new-password"
          inputRef={input}
          value={password}
          onChange={(value) => {
            setPassword(value);
            if (error && !passwordError(value)) setError(null);
          }}
          error={error}
          strength={meter.strength}
          notes={error ? [] : meter.notes}
        />
        <Button
          type="submit"
          variant="primary"
          fullWidth
          testId="W-AUTH-08.save-password"
          loading={busy}
          loadingLabel="Saving"
          rateLimitedUntil={limitedUntil}
        >
          Save password
        </Button>
      </form>
    </LinkPage>
  );
}
