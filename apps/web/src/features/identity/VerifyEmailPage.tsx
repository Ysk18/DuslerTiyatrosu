import { type FormEvent, useCallback, useEffect, useRef, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useFragmentValue } from './hooks.ts';
import { Field, LinkCard } from './parts.tsx';
import { emailError } from './rules.ts';
import { buttonStyles } from './styles.ts';

type State = 'checking' | 'verified' | 'expired' | 'failed';

/**
 * W-AUTH-07 · `/verify-email#token=…`, opened from the verification e-mail (E-01). The token is
 * read from the fragment, removed from the address, and posted once (also under StrictMode).
 */
export default function VerifyEmailPage() {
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

  return (
    <LinkCard testId="W-AUTH-07">
      {state === 'checking' && (
        <div role="status" className="flex flex-col gap-2">
          <h1 className="text-4xl font-extrabold uppercase">Checking your link</h1>
          <p className="text-neutral-300">One moment…</p>
        </div>
      )}
      {state === 'verified' && (
        <>
          <h1 className="text-4xl font-extrabold uppercase">You're verified</h1>
          <p className="text-neutral-300">
            Your e-mail is confirmed. Go back to the app and log in.
          </p>
          <Link to="/login" data-testid="W-AUTH-07.log-in" className={buttonStyles.primary}>
            Log in on the web
          </Link>
        </>
      )}
      {state === 'failed' && (
        <>
          <h1 className="text-4xl font-extrabold uppercase">Couldn't load this.</h1>
          <p className="text-neutral-300">Check your connection and try again.</p>
          <button
            type="button"
            data-testid="W-AUTH-07.try-again"
            onClick={() => {
              setState('checking');
              void verify();
            }}
            className={buttonStyles.primary}
          >
            Try again
          </button>
        </>
      )}
      {state === 'expired' && <ExpiredLink />}
    </LinkCard>
  );
}

/** A used or expired link: "Send a new link" asks for the e-mail and sends a new one. */
function ExpiredLink() {
  const navigate = useNavigate();
  const [asking, setAsking] = useState(false);
  const [email, setEmail] = useState('');
  const [error, setError] = useState<string | null>(null);

  async function send(event: FormEvent) {
    event.preventDefault();
    const invalid = emailError(email);
    setError(invalid);
    if (invalid) return;
    try {
      await api('/api/auth/verify-email/resend', { method: 'POST', body: { email: email.trim() } });
      navigate('/register/check-inbox', { state: { email: email.trim() } });
    } catch {
      setError("Couldn't load this. Check your connection and try again.");
    }
  }

  return (
    <>
      <h1 className="text-3xl font-extrabold uppercase">
        This link has expired or was already used.
      </h1>
      <p className="text-neutral-300">
        Verification links work once and for 24 hours. We'll send you a new one.
      </p>
      {asking ? (
        <form noValidate onSubmit={(event) => void send(event)} className="flex flex-col gap-4">
          <Field
            testId="W-AUTH-07.email"
            label="E-mail"
            type="email"
            autoComplete="email"
            placeholder="name@example.com"
            value={email}
            onChange={(event) => setEmail(event.target.value)}
            error={error}
            autoFocus
          />
          <button type="submit" data-testid="W-AUTH-07.send" className={buttonStyles.primary}>
            Send link
          </button>
        </form>
      ) : (
        <button
          type="button"
          data-testid="W-AUTH-07.send-new-link"
          onClick={() => setAsking(true)}
          className={buttonStyles.primary}
        >
          Send a new link
        </button>
      )}
    </>
  );
}
