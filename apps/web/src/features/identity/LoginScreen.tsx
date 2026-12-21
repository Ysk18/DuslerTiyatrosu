import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { Navigate, useLocation, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { getSession, refreshSession, startSessionWith, useSession } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { GoogleProblemBanner, GoogleSection } from '../../auth/GoogleSignIn.tsx';
import { useGoogleSignIn, welcomePath } from '../../auth/googleSignIn.ts';
import { safeNext } from '../../auth/next.ts';
import { copy, emailError, waitInWords } from '../../auth/rules.ts';
import { Banner, Button, TextField, useSecondsUntil } from '../../design/index.ts';
import { carriedEmail, FIRST_GOOGLE_SIGN_IN, limitEnds } from './authState.ts';
import { AuthLayout, TextButton, TextLink } from './ui.tsx';

type Problem =
  | { kind: 'wrong' }
  | { kind: 'unverified'; email: string }
  | { kind: 'limited'; seconds: number }
  | { kind: 'offline' }
  | { kind: 'failed' };

/**
 * W-AUTH-02 · Log in. After logging in the user goes to `next` (a same-site path only) or Home;
 * a logged-in user who opens this page goes there at once. Google comes first when configured;
 * a first Google sign-in goes through W-AUTH-06. Passkeys are not built (ADR 0032).
 */
export default function LoginScreen() {
  const session = useSession();
  const location = useLocation();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const [email, setEmail] = useState(() => carriedEmail(location.state) ?? '');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const [resent, setResent] = useState(false);
  // Checked here before sending: an empty form would spend a limited login attempt (RR-007).
  const [missing, setMissing] = useState<{ email: string | null; password: string | null }>({
    email: null,
    password: null,
  });
  const emailInput = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const passwordInput = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const next = safeNext(params.get('next'));
  const limited = useSecondsUntil(limitedUntil) > 0;
  const google = useGoogleSignIn({
    onLimited: (seconds) => {
      setLimitedUntil(limitEnds(seconds));
    },
  });

  // The first empty field gets the focus (UI-121).
  useEffect(() => {
    (email ? passwordInput : emailInput).current?.focus();
    // Only when the page opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (session.status === 'authenticated') {
    return google.created ? (
      <Navigate to={welcomePath(next)} replace state={FIRST_GOOGLE_SIGN_IN} />
    ) : (
      <Navigate to={next} replace />
    );
  }

  function signInWithGoogle(credential: string) {
    if (busy || limited) return;
    setProblem(null);
    void google.signIn(credential);
  }

  async function logIn(event: FormEvent) {
    event.preventDefault();
    if (busy || limited) return;
    const check = {
      email: emailError(email),
      password: password ? null : 'Enter your password.',
    };
    setMissing(check);
    if (check.email || check.password) {
      setProblem(null);
      (check.email ? emailInput : passwordInput).current?.focus();
      return;
    }
    setBusy(true);
    setProblem(null);
    setResent(false);
    google.clearProblem();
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
      const found = problemFrom(error, email.trim());
      setProblem(found);
      if (found?.kind === 'limited') setLimitedUntil(limitEnds(found.seconds));
      if (found?.kind === 'wrong') passwordInput.current?.focus();
    } finally {
      setBusy(false);
    }
  }

  async function resend(address: string) {
    try {
      await api('/api/auth/verify-email/resend', { method: 'POST', body: { email: address } });
      setResent(true);
      await navigate('/register/check-inbox', { state: { email: address } });
    } catch (error) {
      setProblem(
        error instanceof ApiError && error.status === 0 ? { kind: 'offline' } : { kind: 'failed' },
      );
    }
  }

  const ended = session.status === 'anonymous' ? session.ended : undefined;

  return (
    <AuthLayout testId="W-AUTH-02" eyebrow="Welcome back" title="Log in">
      {next === '/stats' && (
        // Opened from the app for the statistics, and its code did not work
        // (W-STATS-01.opened-from-the-app-log-in-first).
        <Banner
          variant="inline"
          tone="neutral"
          icon="open_in_browser"
          title="You're in your browser."
        >
          Close this tab to return to Solaris.
        </Banner>
      )}
      {problem?.kind === 'unverified' && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="warning"
          icon="mark_email_unread"
          title="Verify your e-mail first"
          action={
            <TextButton
              testId="W-AUTH-02.resend-link"
              disabled={resent}
              onClick={() => void resend(problem.email)}
            >
              Resend link
            </TextButton>
          }
        >
          We sent a link to {problem.email}.
        </Banner>
      )}
      {problem?.kind === 'limited' && limited && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="danger"
          icon="lock_clock"
          title="Too many attempts"
        >
          Try again in {waitInWords(problem.seconds)}.
        </Banner>
      )}
      {problem?.kind === 'offline' && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="danger"
          icon="wifi_off"
          title="No connection"
        >
          {copy.noConnection}
        </Banner>
      )}
      {problem?.kind === 'failed' && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="danger"
          icon="error"
          title="Couldn't load this."
        >
          Check your connection and try again.
        </Banner>
      )}
      <GoogleProblemBanner testId="W-AUTH-02.banner" problem={google.problem} limited={limited} />
      {!problem && !google.problem && ended === 'other-tab' && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="neutral"
          icon="tab_close"
          title="You were logged out in another tab."
        >
          Log in again to continue.
        </Banner>
      )}
      {!problem && !google.problem && ended === 'elsewhere' && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="neutral"
          icon="devices"
          title="You've been logged out"
        >
          Your session ended, or you logged out on another device. Log in again to continue.
        </Banner>
      )}

      <GoogleSection page="W-AUTH-02" text="signin_with" onCredential={signInWithGoogle} />
      <form noValidate onSubmit={(event) => void logIn(event)} className="flex flex-col gap-4">
        <TextField
          testId="W-AUTH-02.email"
          label="E-mail"
          type="email"
          name="email"
          autoComplete="username"
          placeholder="name@example.com"
          inputRef={emailInput}
          value={email}
          onChange={(value) => {
            setEmail(value);
            if (missing.email && !emailError(value)) setMissing({ ...missing, email: null });
          }}
          error={missing.email}
        />
        <TextField
          testId="W-AUTH-02.password"
          label="Password"
          type="password"
          name="password"
          autoComplete="current-password"
          placeholder="Your password"
          inputRef={passwordInput}
          value={password}
          onChange={(value) => {
            setPassword(value);
            if (missing.password && value) setMissing({ ...missing, password: null });
          }}
          error={missing.password ?? (problem?.kind === 'wrong' ? copy.wrongLogin : null)}
        />
        <div className="flex justify-end">
          <TextLink
            to={paths.forgotPassword()}
            state={email.trim() ? { email: email.trim() } : undefined}
            testId="W-AUTH-02.forgot-password"
          >
            Forgot password?
          </TextLink>
        </div>
        <Button
          type="submit"
          variant="primary"
          fullWidth
          testId="W-AUTH-02.log-in"
          loading={busy || google.busy}
          loadingLabel="Logging in"
          rateLimitedUntil={limitedUntil}
        >
          Log in
        </Button>
      </form>
      <p className="text-center type-body-m text-text-secondary">
        New here?{' '}
        <TextLink to={paths.register()} testId="W-AUTH-02.create-account">
          Create account
        </TextLink>
      </p>
    </AuthLayout>
  );
}

function problemFrom(error: unknown, email: string): Problem | null {
  if (!(error instanceof ApiError)) return { kind: 'failed' };
  if (error.code === 'account_suspended') return null; // the suspended screen takes over
  if (error.code === 'email_not_verified') return { kind: 'unverified', email };
  if (error.code === 'rate_limited') {
    return { kind: 'limited', seconds: error.retryAfterSeconds ?? 60 };
  }
  if (error.status === 401) return { kind: 'wrong' };
  if (error.status === 0) return { kind: 'offline' };
  return { kind: 'failed' };
}
