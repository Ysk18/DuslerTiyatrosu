import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useRef, useState } from 'react';
import { Link, Navigate, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { getSession, refreshSession, startSessionWith, useSession } from '../../api/session.ts';
import { useCountdown } from './hooks.ts';
import { safeNext } from './next.ts';
import { GoogleProblemBanner, GoogleSection } from './GoogleSignIn.tsx';
import { useGoogleSignIn, welcomePath } from './googleSignIn.ts';
import { usePasskeySignIn } from './passkeySignIn.ts';
import { AuthFrame, Banner, Field, PasswordField } from './parts.tsx';
import { copy, formatWait } from './rules.ts';
import { buttonStyles, linkStyle } from './styles.ts';

type Problem =
  | { kind: 'wrong' }
  | { kind: 'unverified'; email: string }
  | { kind: 'limited' }
  | { kind: 'offline' }
  | { kind: 'failed' };

/**
 * W-AUTH-02 · Log in. After logging in the user goes to `next` (a same-site path only) or Home;
 * a logged-in user who opens this page goes there at once. Google comes first when configured
 * (`VITE_GOOGLE_CLIENT_ID`); a first Google sign-in goes through W-AUTH-06. Where the browser
 * and the server allow passkeys, "Sign in with a passkey" comes under Google and the e-mail
 * field's autofill offers them too (spec §31); passkeys are added in Account (W-ACCOUNT-03).
 */
export default function LoginPage() {
  const session = useSession();
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);
  const [wait, startWait] = useCountdown();
  const next = safeNext(params.get('next'));
  const google = useGoogleSignIn({ onLimited: startWait });
  const passkey = usePasskeySignIn({ onLimited: startWait });
  const passkeyButton = useRef<HTMLButtonElement>(null);

  if (session.status === 'authenticated') {
    return <Navigate to={google.created ? welcomePath(next) : next} replace />;
  }

  function signInWithGoogle(credential: string) {
    if (busy || passkey.busy || wait > 0) return;
    setProblem(null);
    passkey.clearProblem();
    void google.signIn(credential);
  }

  async function signInWithPasskey() {
    if (busy || google.busy || wait > 0) return;
    setProblem(null);
    google.clearProblem();
    // Cancelled: no banner, and the focus is back on the button (W-AUTH-02 notes).
    if ((await passkey.signIn()) === 'cancelled') passkeyButton.current?.focus();
  }

  async function logIn(event: FormEvent) {
    event.preventDefault();
    if (busy || wait > 0) return;
    setBusy(true);
    setProblem(null);
    google.clearProblem();
    passkey.clearProblem();
    // A startup refresh still in flight must answer first: arriving after the login, it would
    // replace the new session (and its cookie). If it signed the user in, the page goes on.
    if (getSession().status === 'unknown') await refreshSession();
    if (getSession().status === 'authenticated') return;
    try {
      const answer = await api<Schemas['TokenResponse']>('/api/auth/login', {
        method: 'POST',
        body: { email: email.trim(), password },
      });
      // The page re-renders as logged in and goes on to `next`.
      startSessionWith(answer);
    } catch (error) {
      setProblem(problemFrom(error, email.trim()));
      if (error instanceof ApiError && error.code === 'rate_limited') {
        startWait(error.retryAfterSeconds ?? 60);
      }
    } finally {
      setBusy(false);
    }
  }

  async function resend(address: string) {
    try {
      await api('/api/auth/verify-email/resend', { method: 'POST', body: { email: address } });
      navigate('/register/check-inbox', { state: { email: address } });
    } catch (error) {
      setProblem(
        error instanceof ApiError && error.status === 0 ? { kind: 'offline' } : { kind: 'failed' },
      );
    }
  }

  const ended = session.status === 'anonymous' ? session.ended : undefined;
  const limited = wait > 0;
  const otherProblem = google.problem ?? passkey.problem;

  return (
    <AuthFrame testId="W-AUTH-02" eyebrow="WELCOME BACK" title="Log in">
      {next === '/stats' && (
        // Opened from the app for the statistics, and its code did not work
        // (W-STATS-01.opened-from-the-app-log-in-first).
        <p role="note" className="rounded-xl bg-neutral-900 px-4 py-3 text-sm text-neutral-300">
          You're in your browser. Close this tab to return to Solaris.
        </p>
      )}
      {problem?.kind === 'unverified' && (
        <Banner
          testId="W-AUTH-02.banner"
          tone="warn"
          title="Verify your e-mail first"
          action={
            <button
              type="button"
              data-testid="W-AUTH-02.resend-link"
              onClick={() => void resend(problem.email)}
              className={linkStyle}
            >
              Resend link
            </button>
          }
        >
          We sent a link to {problem.email}.
        </Banner>
      )}
      {problem?.kind === 'limited' && limited && (
        <Banner testId="W-AUTH-02.banner" tone="danger" title="Too many attempts">
          For your security, logging in is paused for a moment.
        </Banner>
      )}
      {problem?.kind === 'offline' && (
        <Banner testId="W-AUTH-02.banner" tone="danger" title="No connection">
          {copy.noConnection}
        </Banner>
      )}
      {problem?.kind === 'failed' && (
        <Banner testId="W-AUTH-02.banner" tone="danger" title="Couldn't load this.">
          Check your connection and try again.
        </Banner>
      )}
      <GoogleProblemBanner testId="W-AUTH-02.banner" problem={google.problem} limited={limited} />
      {passkey.problem?.kind === 'not-recognised' && (
        <Banner testId="W-AUTH-02.banner" tone="info" title="That passkey didn't work">
          Log in with your e-mail and password. You can add a passkey for this browser in Settings →
          Account.
        </Banner>
      )}
      {passkey.problem?.kind === 'limited' && limited && (
        <Banner testId="W-AUTH-02.banner" tone="danger" title="Too many attempts">
          For your security, logging in is paused for a moment.
        </Banner>
      )}
      {passkey.problem?.kind === 'offline' && (
        <Banner testId="W-AUTH-02.banner" tone="danger" title="No connection">
          {copy.noConnection}
        </Banner>
      )}
      {passkey.problem?.kind === 'failed' && (
        <Banner testId="W-AUTH-02.banner" tone="danger" title="Couldn't load this.">
          Check your connection and try again.
        </Banner>
      )}
      {!problem && !otherProblem && ended === 'other-tab' && (
        <Banner testId="W-AUTH-02.banner" tone="info" title="You were logged out in another tab.">
          Log in again to continue.
        </Banner>
      )}
      {!problem && !otherProblem && ended === 'elsewhere' && (
        <Banner testId="W-AUTH-02.banner" tone="info" title="You've been logged out">
          Your session ended, or you logged out on another device. Log in again to continue.
        </Banner>
      )}

      <GoogleSection page="W-AUTH-02" text="signin_with" onCredential={signInWithGoogle}>
        {passkey.available && (
          <button
            ref={passkeyButton}
            type="button"
            data-testid="W-AUTH-02.passkey"
            onClick={() => void signInWithPasskey()}
            disabled={busy || google.busy || limited}
            aria-busy={passkey.busy}
            className={buttonStyles.secondary}
          >
            <KeyIcon />
            Sign in with a passkey
          </button>
        )}
      </GoogleSection>
      <form onSubmit={(event) => void logIn(event)} className="flex flex-col gap-4">
        <Field
          testId="W-AUTH-02.email"
          label="E-mail"
          type="email"
          name="email"
          // `webauthn`: the browser offers passkeys in its suggestions (conditional request).
          autoComplete={passkey.autofill ? 'username webauthn' : 'username'}
          required
          value={email}
          onChange={(event) => setEmail(event.target.value)}
        />
        <PasswordField
          testId="W-AUTH-02.password"
          label="Password"
          name="password"
          autoComplete="current-password"
          placeholder="Your password"
          required
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          error={problem?.kind === 'wrong' ? copy.wrongLogin : null}
        />
        <Link
          to="/forgot-password"
          data-testid="W-AUTH-02.forgot-password"
          className={`${linkStyle} self-end text-sm`}
        >
          Forgot password?
        </Link>
        <button
          type="submit"
          data-testid="W-AUTH-02.log-in"
          disabled={busy || google.busy || passkey.busy || limited}
          aria-busy={busy}
          className={buttonStyles.primary}
        >
          {limited ? `Try again in ${formatWait(wait)}` : busy ? 'Logging in' : 'Log in'}
        </button>
      </form>
      <p className="text-center text-sm text-neutral-300">
        New here?{' '}
        <Link to="/register" data-testid="W-AUTH-02.create-account" className={linkStyle}>
          Create account
        </Link>
      </p>
    </AuthFrame>
  );
}

function KeyIcon() {
  return (
    <svg aria-hidden="true" viewBox="0 0 24 24" className="h-5 w-5 fill-current">
      <path d="M7 14a2 2 0 1 1 0-4 2 2 0 0 1 0 4Zm5.65-4A6 6 0 1 0 7 18a6 6 0 0 0 5.65-4H17v4h4v-4h2v-4H12.65Z" />
    </svg>
  );
}

function problemFrom(error: unknown, email: string): Problem | null {
  if (!(error instanceof ApiError)) return { kind: 'failed' };
  if (error.code === 'account_suspended') return null; // the suspended screen takes over
  if (error.code === 'email_not_verified') return { kind: 'unverified', email };
  if (error.code === 'rate_limited') return { kind: 'limited' };
  if (error.status === 401) return { kind: 'wrong' };
  if (error.status === 0) return { kind: 'offline' };
  return { kind: 'failed' };
}
