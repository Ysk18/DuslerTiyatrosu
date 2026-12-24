import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { useFragmentValue } from '../../auth/hooks.ts';
import { copy, emailError } from '../../auth/rules.ts';
import { Button, ButtonLink, TextField, useSecondsUntil } from '../../design/index.ts';
import { limitEnds } from './authState.ts';
import { shortDate } from './checks.ts';
import { LinkPage, TextLink } from './ui.tsx';

type Account = Schemas['VerifyCheckResponse'];
type State =
  | { kind: 'checking' }
  | { kind: 'form'; account: Account }
  | { kind: 'verified' }
  | { kind: 'expired' }
  | { kind: 'no-token' }
  | { kind: 'failed' };

const WRONG_PASSWORD = "That password isn't right for this account. Try again.";
const NO_PASSWORD = 'Enter your password.';

/**
 * W-AUTH-07 · `/verify-email#token=…`, opened from the verification e-mail (E-01). The token is
 * read from the fragment and removed from the address. Opening the page verifies nothing (SR-04,
 * ADR 0037): it asks `POST /api/auth/verify-email/check` whose account the link is for, shows the
 * username and when it was created, and verifies only when the user gives the account's password
 * and presses Verify. A wrong password keeps the link usable. A used or expired link offers a new
 * link and Log in (an account already verified, UI-059). The app cannot be opened from here until
 * deep links exist, so the page says to go back to it. Another link pasted into the same tab starts
 * the page anew.
 */
export default function VerifyEmailScreen() {
  const token = useFragmentValue('token');
  return <VerifyEmail key={token} token={token} />;
}

function VerifyEmail({ token }: { token: string | null }) {
  const [state, setState] = useState<State>(token ? { kind: 'checking' } : { kind: 'no-token' });
  const checked = useRef(false);

  const check = useCallback(async () => {
    try {
      const account = await api<Account>('/api/auth/verify-email/check', {
        method: 'POST',
        body: { token: token ?? '' } satisfies Schemas['VerifyCheckRequest'],
      });
      setState({ kind: 'form', account });
    } catch (error) {
      setState(
        error instanceof ApiError && error.code === 'validation'
          ? { kind: 'expired' }
          : { kind: 'failed' },
      );
    }
  }, [token]);

  useEffect(() => {
    if (!token || checked.current) return;
    checked.current = true;
    void check();
  }, [token, check]);

  if (state.kind === 'checking') {
    return (
      <LinkPage testId="W-AUTH-07" busy title="Checking your link">
        <p role="status">One moment…</p>
      </LinkPage>
    );
  }
  if (state.kind === 'form') {
    return (
      <VerifyForm
        token={token ?? ''}
        account={state.account}
        onVerified={() => setState({ kind: 'verified' })}
        onExpired={() => setState({ kind: 'expired' })}
      />
    );
  }
  if (state.kind === 'verified') {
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
  if (state.kind === 'failed') {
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
              setState({ kind: 'checking' });
              void check();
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
  return <DeadLink expired={state.kind === 'expired'} />;
}

/** The account the link is for, the password and Verify (ADR 0037). */
function VerifyForm({
  token,
  account,
  onVerified,
  onExpired,
}: {
  token: string;
  account: Account;
  onVerified: () => void;
  onExpired: () => void;
}) {
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const limited = useSecondsUntil(limitedUntil) > 0;
  const input = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  useEffect(() => {
    input.current?.focus();
  }, []);

  async function verify(event: FormEvent) {
    event.preventDefault();
    if (busy || limited) return;
    if (!password) {
      setError(NO_PASSWORD);
      input.current?.focus();
      return;
    }
    setBusy(true);
    try {
      await api('/api/auth/verify-email', {
        method: 'POST',
        body: { token, password } satisfies Schemas['VerifyEmailRequest'],
      });
      onVerified();
      return;
    } catch (failure) {
      if (!(failure instanceof ApiError)) setError(copy.failed);
      else if (failure.code === 'unauthorized') {
        setError(WRONG_PASSWORD);
        input.current?.focus();
      } else if (failure.code === 'validation') onExpired();
      else if (failure.code === 'rate_limited') {
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else setError(failure.status === 0 ? copy.noConnection : copy.failed);
    }
    setBusy(false);
  }

  const created = shortDate(account.created_at);
  return (
    <LinkPage testId="W-AUTH-07" title="Verify your e-mail" align="start">
      <p>Enter the password you chose for this account to finish verifying your e-mail.</p>
      <div
        data-testid="W-AUTH-07.account"
        className="mt-4 flex flex-col gap-0.5 rounded-m bg-surface-2 p-3"
      >
        <span className="type-label-l [overflow-wrap:anywhere] text-text-primary">
          @{account.username}
        </span>
        {created && <span className="type-body-m text-text-secondary">Created {created}</span>}
      </div>
      <form
        noValidate
        onSubmit={(event) => void verify(event)}
        className="mt-4 flex flex-col gap-4"
      >
        <TextField
          testId="W-AUTH-07.password"
          label="Password"
          type="password"
          name="current-password"
          autoComplete="current-password"
          inputRef={input}
          value={password}
          onChange={(value) => {
            setPassword(value);
            setError(null);
          }}
          error={error}
        />
        <Button
          type="submit"
          variant="primary"
          fullWidth
          testId="W-AUTH-07.verify"
          loading={busy}
          loadingLabel="Verifying"
          rateLimitedUntil={limitedUntil}
        >
          Verify e-mail
        </Button>
      </form>
      <p className="mt-4 type-body-m text-text-secondary">
        <TextLink to={paths.forgotPassword()} testId="W-AUTH-07.forgot-password">
          Forgot your password?
        </TextLink>{' '}
        Resetting it also verifies your e-mail. Didn't create this account? Close this page; it is
        deleted after 7 days.
      </p>
    </LinkPage>
  );
}

/**
 * A used or expired link, or none (the page was reloaded and the token is kept nowhere, WID-002):
 * "Send a new link" asks for the e-mail and sends a new one.
 */
function DeadLink({ expired }: { expired: boolean }) {
  const navigate = useNavigate();
  const [asking, setAsking] = useState(false);
  const [email, setEmail] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const limited = useSecondsUntil(limitedUntil) > 0;
  const input = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  useEffect(() => {
    if (asking) input.current?.focus();
  }, [asking]);

  async function send(event: FormEvent) {
    event.preventDefault();
    if (busy || limited) return;
    const invalid = emailError(email);
    setError(invalid);
    if (invalid) return;
    setBusy(true);
    try {
      await api('/api/auth/verify-email/resend', { method: 'POST', body: { email: email.trim() } });
      await navigate(paths.checkInbox(), { state: { email: email.trim() } });
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === 'rate_limited') {
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else {
        setError(
          failure instanceof ApiError && failure.status === 0 ? copy.noConnection : copy.failed,
        );
      }
      setBusy(false);
    }
  }

  return (
    <LinkPage
      testId="W-AUTH-07"
      icon={expired ? 'link_off' : 'link'}
      title={expired ? 'This link has expired' : 'Open the link again'}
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
              rateLimitedUntil={limitedUntil}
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
      {expired
        ? 'This link has expired or was already used. Verification links work once and for 24 hours. Already verified? Log in.'
        : 'For your security this page forgets the link when it reloads. Open it again from your e-mail, or ask for a new one. Already verified? Log in.'}
    </LinkPage>
  );
}
