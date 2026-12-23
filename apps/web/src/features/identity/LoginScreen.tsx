import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { Navigate, useLocation, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { getSession, refreshSession, startSessionWith, useSession } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { GoogleProblemBanner, GoogleSection } from '../../auth/GoogleSignIn.tsx';
import { useGoogleSignIn, welcomePath } from '../../auth/googleSignIn.ts';
import { safeNext, withNext } from '../../auth/next.ts';
import { copy, emailError, formatWait, waitInWords } from '../../auth/rules.ts';
import { Banner, Button, TextField, useSecondsUntil } from '../../design/index.ts';
import { carriedEmail, FIRST_GOOGLE_SIGN_IN, limitEnds } from './authState.ts';
import { AuthLayout, TextButton, TextLink } from './ui.tsx';

/** A login limit: when it ends, and the wait the server named. */
type Limit = { until: number; seconds: number };

/** Login limits are per account (FR-02.9): the key an e-mail's limit is kept under. */
const accountKey = (email: string) => email.trim().toLowerCase();

type Problem =
  | { kind: 'wrong' }
  | { kind: 'unverified'; email: string }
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
  const [limits, setLimits] = useState<Record<string, Limit>>({});
  const [googleLimitedUntil, setGoogleLimitedUntil] = useState<number | null>(null);
  // One wait for every e-mail: the server refuses a resend only for this client's address
  // (`Rule::ResendPerIp`); over an e-mail's own limit it answers as always and sends nothing.
  const [resendAt, setResendAt] = useState<number | null>(null);
  // Checked here before sending: an empty form would spend a limited login attempt (RR-007).
  const [missing, setMissing] = useState<{ email: string | null; password: string | null }>({
    email: null,
    password: null,
  });
  const emailInput = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const passwordInput = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const next = safeNext(params.get('next'));
  // Another account's e-mail is free to log in while this one waits (WID-003).
  const accountLimit = limits[accountKey(email)];
  const accountLimited = useSecondsUntil(accountLimit?.until ?? null) > 0;
  const googleLimited = useSecondsUntil(googleLimitedUntil) > 0;
  const limited = accountLimited || googleLimited;
  const limitedUntil = limited ? Math.max(accountLimit?.until ?? 0, googleLimitedUntil ?? 0) : null;
  const resendWait = useSecondsUntil(resendAt);
  const google = useGoogleSignIn({
    onLimited: (seconds) => {
      setGoogleLimitedUntil(limitEnds(seconds));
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
    if (busy || googleLimited) return;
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
      if (error instanceof ApiError && error.code === 'rate_limited') {
        const seconds = error.retryAfterSeconds ?? 60;
        const limit = { until: limitEnds(seconds), seconds };
        setLimits((now) => ({ ...now, [accountKey(email)]: limit }));
        return;
      }
      const found = problemFrom(error, email.trim());
      setProblem(found);
      if (found?.kind === 'wrong') passwordInput.current?.focus();
    } finally {
      setBusy(false);
    }
  }

  async function resend(address: string) {
    if (resendWait > 0) return;
    try {
      await api('/api/auth/verify-email/resend', { method: 'POST', body: { email: address } });
      await navigate(withNext(paths.checkInbox(), next), { state: { email: address } });
    } catch (error) {
      if (error instanceof ApiError && error.code === 'rate_limited') {
        setResendAt(limitEnds(error.retryAfterSeconds));
        return;
      }
      setProblem(
        error instanceof ApiError && error.status === 0 ? { kind: 'offline' } : { kind: 'failed' },
      );
    }
  }

  const ended = session.status === 'anonymous' ? session.ended : undefined;
  // The typed account's own limit comes before what an earlier attempt said.
  const shown = accountLimited ? null : problem;
  const quiet = !shown && !accountLimited && !google.problem;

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
      {shown?.kind === 'unverified' && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="warning"
          icon="mark_email_unread"
          title="Verify your e-mail first"
          action={
            <TextButton
              testId="W-AUTH-02.resend-link"
              disabled={resendWait > 0}
              onClick={() => void resend(shown.email)}
            >
              {resendWait > 0 ? `Resend in ${formatWait(resendWait)}` : 'Resend link'}
            </TextButton>
          }
        >
          We sent a link to {shown.email}.
        </Banner>
      )}
      {accountLimited && (
        <Banner
          variant="inline"
          testId="W-AUTH-02.banner"
          tone="danger"
          icon="lock_clock"
          title="Too many attempts"
        >
          Try again in {waitInWords(accountLimit?.seconds)}.
        </Banner>
      )}
      {shown?.kind === 'offline' && (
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
      {shown?.kind === 'failed' && (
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
      <GoogleProblemBanner
        testId="W-AUTH-02.banner"
        problem={google.problem}
        limited={googleLimited}
      />
      {quiet && ended === 'other-tab' && (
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
      {quiet && ended === 'elsewhere' && (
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
          error={missing.password ?? (shown?.kind === 'wrong' ? copy.wrongLogin : null)}
        />
        <div className="flex justify-end">
          <TextLink
            to={withNext(paths.forgotPassword(), next)}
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
        <TextLink to={withNext(paths.register(), next)} testId="W-AUTH-02.create-account">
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
  if (error.status === 401) return { kind: 'wrong' };
  if (error.status === 0) return { kind: 'offline' };
  return { kind: 'failed' };
}
