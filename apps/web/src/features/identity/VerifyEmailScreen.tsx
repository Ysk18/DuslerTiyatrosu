import { type FormEvent, useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { useFragmentValue } from '../../auth/hooks.ts';
import { copy, emailError } from '../../auth/rules.ts';
import { Button, ButtonLink, TextField } from '../../design/index.ts';
import { LinkPage } from './ui.tsx';

type State = 'checking' | 'verified' | 'expired' | 'failed';

/**
 * W-AUTH-07 · `/verify-email#token=…`, opened from the verification e-mail (E-01). The token is
 * read from the fragment, removed from the address, and posted once (also under StrictMode). A
 * used or expired link offers a new link and Log in (an account already verified, UI-059). The
 * app cannot be opened from here until deep links exist, so the page says to go back to it.
 */
export default function VerifyEmailScreen() {
  const token = useFragmentValue('token');
  const [state, setState] = useState<State>(token ? 'checking' : 'expired');
  const sent = useRef(false);

  const verify = useCallback(async () => {
    try {
      await api('/api/auth/verify-email', { method: 'POST', body: { token } });
      setState('verified');
    } catch (error) {
      setState(error instanceof ApiError && error.code === 'validation' ? 'expired' : 'failed');
    }
  }, [token]);

  useEffect(() => {
    if (!token || sent.current) return;
    sent.current = true;
    void verify();
  }, [token, verify]);

  if (state === 'checking') {
    return (
      <LinkPage testId="W-AUTH-07" busy title="Checking your link">
        <p role="status">One moment…</p>
      </LinkPage>
    );
  }
  if (state === 'verified') {
    return (
      <LinkPage
        testId="W-AUTH-07"
        icon="verified"
        iconTone="success"
        title="You're verified"
        actions={
          <ButtonLink to={paths.login()} variant="primary" fullWidth testId="W-AUTH-07.log-in">
            Log in on the web
          </ButtonLink>
        }
      >
        Your e-mail is confirmed. Go back to the app and log in, or log in here.
      </LinkPage>
    );
  }
  if (state === 'failed') {
    return (
      <LinkPage
        testId="W-AUTH-07"
        icon="cloud_off"
        title="Couldn't load this."
        actions={
          <Button
            variant="primary"
            fullWidth
            testId="W-AUTH-07.try-again"
            onClick={() => {
              setState('checking');
              void verify();
            }}
          >
            Try again
          </Button>
        }
      >
        Check your connection and try again.
      </LinkPage>
    );
  }
  return <ExpiredLink />;
}

/** A used or expired link: "Send a new link" asks for the e-mail and sends a new one. */
function ExpiredLink() {
  const navigate = useNavigate();
  const [asking, setAsking] = useState(false);
  const [email, setEmail] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const input = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  useEffect(() => {
    if (asking) input.current?.focus();
  }, [asking]);

  async function send(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
    const invalid = emailError(email);
    setError(invalid);
    if (invalid) return;
    setBusy(true);
    try {
      await api('/api/auth/verify-email/resend', { method: 'POST', body: { email: email.trim() } });
      await navigate(paths.checkInbox(), { state: { email: email.trim() } });
    } catch (failure) {
      setError(
        failure instanceof ApiError && failure.status === 0 ? copy.noConnection : copy.failed,
      );
      setBusy(false);
    }
  }

  return (
    <LinkPage
      testId="W-AUTH-07"
      icon="link_off"
      title="This link has expired"
      actions={
        asking ? (
          <form
            noValidate
            onSubmit={(event) => void send(event)}
            className="flex flex-col gap-3 text-left"
          >
            <TextField
              testId="W-AUTH-07.email"
              label="E-mail"
              type="email"
              name="email"
              autoComplete="email"
              placeholder="name@example.com"
              inputRef={input}
              value={email}
              onChange={setEmail}
              error={error}
            />
            <Button
              type="submit"
              variant="primary"
              fullWidth
              testId="W-AUTH-07.send"
              loading={busy}
              loadingLabel="Sending"
            >
              Send link
            </Button>
          </form>
        ) : (
          <>
            <Button
              variant="primary"
              fullWidth
              testId="W-AUTH-07.send-new-link"
              onClick={() => setAsking(true)}
            >
              Send a new link
            </Button>
            <ButtonLink to={paths.login()} variant="secondary" fullWidth testId="W-AUTH-07.log-in">
              Log in
            </ButtonLink>
          </>
        )
      }
    >
      This link has expired or was already used. Verification links work once and for 24 hours.
      Already verified? Log in.
    </LinkPage>
  );
}
