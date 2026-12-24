import { type FormEvent, useEffect, useRef, useState } from 'react';
import { useLocation, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { safeNext, withNext } from '../../auth/next.ts';
import { copy, emailError } from '../../auth/rules.ts';
import { Banner, Button, TextField, useSecondsUntil } from '../../design/index.ts';
import { carriedEmail, limitEnds } from './authState.ts';
import { AuthLayout, TextLink } from './ui.tsx';

/**
 * W-AUTH-05 · Forgot password. The answer is the same for every address (`202`), so the next
 * page never tells whether an account exists. A `429` counts down on the button (UI-131).
 */
export default function ForgotPasswordScreen() {
  const location = useLocation();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  const [email, setEmail] = useState(() => carriedEmail(location.state) ?? '');
  const [error, setError] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const limited = useSecondsUntil(limitedUntil) > 0;
  const input = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  useEffect(() => {
    input.current?.focus();
  }, []);

  async function send(event: FormEvent) {
    event.preventDefault();
    if (busy || limited) return;
    const invalid = emailError(email);
    setError(invalid);
    setProblem(null);
    if (invalid) {
      input.current?.focus();
      return;
    }
    setBusy(true);
    try {
      await api('/api/auth/password/forgot', { method: 'POST', body: { email: email.trim() } });
      await navigate(withNext(paths.resetSent(), next), { state: { email: email.trim() } });
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === 'rate_limited') {
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else {
        setProblem(
          failure instanceof ApiError && failure.status === 0 ? copy.noConnection : copy.failed,
        );
      }
    } finally {
      setBusy(false);
    }
  }

  return (
    <AuthLayout
      testId="W-AUTH-05"
      eyebrow="Password reset"
      title="Forgot password?"
      intro="Enter your e-mail and we'll send you a link to set a new one."
    >
      {problem && (
        <Banner
          variant="inline"
          testId="W-AUTH-05.banner"
          tone="danger"
          icon="error"
          title="Couldn't send the link"
        >
          {problem}
        </Banner>
      )}
      <form noValidate onSubmit={(event) => void send(event)} className="flex flex-col gap-4">
        <TextField
          testId="W-AUTH-05.email"
          label="E-mail"
          type="email"
          name="email"
          autoComplete="email"
          placeholder="name@example.com"
          inputRef={input}
          value={email}
          onChange={(value) => {
            setEmail(value);
            if (error && !emailError(value)) setError(null);
          }}
          error={error}
        />
        <Button
          type="submit"
          variant="primary"
          fullWidth
          testId="W-AUTH-05.send-link"
          loading={busy}
          loadingLabel="Sending"
          rateLimitedUntil={limitedUntil}
        >
          Send link
        </Button>
      </form>
      <p className="text-center type-body-m text-text-secondary">
        Remembered it?{' '}
        <TextLink
          to={withNext(paths.login(), next)}
          state={email.trim() ? { email: email.trim() } : undefined}
          testId="W-AUTH-05.log-in"
        >
          Log in
        </TextLink>
      </p>
    </AuthLayout>
  );
}
