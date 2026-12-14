import { type FormEvent, useRef, useState } from 'react';
import { Link, Navigate, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import { useCountdown } from './hooks.ts';
import { GoogleProblemBanner, GoogleSection } from './GoogleSignIn.tsx';
import { useGoogleSignIn, welcomePath } from './googleSignIn.ts';
import { AuthFrame, Banner, Field, PasswordField } from './parts.tsx';
import { copy, emailError, formatWait, passwordError, sentence, usernameError } from './rules.ts';
import { buttonStyles, linkStyle } from './styles.ts';

type Errors = { email?: string; username?: string; password?: string };

/**
 * W-AUTH-03 · Create account. The rules the client can check are checked before sending; the
 * server's answer goes under the field it is about (`409`: username taken; `422`: by its
 * message, the password strength otherwise). Then W-AUTH-04 asks to open the e-mail. Google
 * comes first when configured; a first Google sign-up goes on to W-AUTH-06.
 */
export default function RegisterPage() {
  const session = useSession();
  const navigate = useNavigate();
  const [email, setEmail] = useState('');
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [errors, setErrors] = useState<Errors>({});
  const [failure, setFailure] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [wait, startWait] = useCountdown();
  const form = useRef<HTMLFormElement>(null);
  const google = useGoogleSignIn({ onLimited: startWait });

  if (session.status === 'authenticated') {
    return <Navigate to={google.created ? welcomePath('/') : '/'} replace />;
  }

  function signUpWithGoogle(credential: string) {
    if (busy || wait > 0) return;
    setFailure(null);
    void google.signIn(credential);
  }

  async function register(event: FormEvent) {
    event.preventDefault();
    if (busy || wait > 0) return;
    const name = username.trim().toLowerCase();
    const found: Errors = {
      email: emailError(email) ?? undefined,
      username: usernameError(name) ?? undefined,
      password: passwordError(password) ?? undefined,
    };
    setFailure(null);
    google.clearProblem();
    if (found.email || found.username || found.password) {
      setErrors(found);
      focusFirstInvalid(form.current);
      return;
    }
    setErrors({});
    setBusy(true);
    try {
      await api('/api/auth/register', {
        method: 'POST',
        body: { email: email.trim(), username: name, password },
      });
      navigate('/register/check-inbox', { state: { email: email.trim() } });
    } catch (error) {
      if (!(error instanceof ApiError)) setFailure(copy.failed);
      else if (error.code === 'conflict') setErrors({ username: copy.usernameTaken });
      else if (error.code === 'validation') setErrors(fieldOf(error.message));
      else if (error.code === 'rate_limited') startWait(error.retryAfterSeconds ?? 60);
      else setFailure(error.status === 0 ? copy.noConnection : copy.failed);
    } finally {
      setBusy(false);
    }
  }

  const limited = wait > 0;
  return (
    <AuthFrame testId="W-AUTH-03" eyebrow="OPEN YOUR CINEMA" title="Create account">
      {failure && (
        <Banner testId="W-AUTH-03.banner" tone="danger" title="Couldn't create the account">
          {failure}
        </Banner>
      )}
      <GoogleProblemBanner testId="W-AUTH-03.banner" problem={google.problem} limited={limited} />
      <GoogleSection page="W-AUTH-03" text="signup_with" onCredential={signUpWithGoogle} />
      <form
        ref={form}
        noValidate
        onSubmit={(event) => void register(event)}
        className="flex flex-col gap-4"
      >
        <Field
          testId="W-AUTH-03.email"
          label="E-mail"
          type="email"
          name="email"
          autoComplete="email"
          value={email}
          onChange={(event) => setEmail(event.target.value)}
          error={errors.email}
        />
        <Field
          testId="W-AUTH-03.username"
          label="Username"
          name="username"
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          prefix="@"
          value={username}
          onChange={(event) => setUsername(event.target.value)}
          error={errors.username}
          help="3–30 characters: a–z, 0–9 and _"
        />
        <PasswordField
          testId="W-AUTH-03.password"
          label="Password"
          name="new-password"
          autoComplete="new-password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          error={errors.password}
          help="At least 10 characters."
        />
        <button
          type="submit"
          data-testid="W-AUTH-03.create-account"
          disabled={busy || google.busy || limited}
          aria-busy={busy}
          className={buttonStyles.primary}
        >
          {limited
            ? `Try again in ${formatWait(wait)}`
            : busy
              ? 'Creating account'
              : 'Create account'}
        </button>
      </form>
      <p className="text-center text-sm text-neutral-300">
        Already have an account?{' '}
        <Link to="/login" data-testid="W-AUTH-03.log-in" className={linkStyle}>
          Log in
        </Link>
      </p>
    </AuthFrame>
  );
}

/** Which field a `422` from register is about. Format errors are caught before sending. */
function fieldOf(message: string): Errors {
  const text = sentence(message);
  if (/^enter an e-mail/i.test(message)) return { email: text };
  if (/username|3–30/i.test(message)) return { username: text };
  return { password: text };
}

function focusFirstInvalid(form: HTMLFormElement | null) {
  // After React has rendered the errors.
  setTimeout(() => form?.querySelector<HTMLInputElement>('[aria-invalid="true"]')?.focus());
}
