import { type FormEvent, useEffect, useRef, useState } from 'react';
import { Navigate, useLocation, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { GoogleProblemBanner, GoogleSection } from '../../auth/GoogleSignIn.tsx';
import { useGoogleSignIn, welcomePath } from '../../auth/googleSignIn.ts';
import { safeNext, withNext } from '../../auth/next.ts';
import { copy, emailError, passwordError, sentence, usernameError } from '../../auth/rules.ts';
import { Banner, Button, TextField, useSecondsUntil } from '../../design/index.ts';
import {
  carriedEmail,
  carriedUsername,
  FIRST_GOOGLE_SIGN_IN,
  limitEnds,
  usernameFrom,
} from './authState.ts';
import { strengthView, useUsernameCheck, usernameNotes, usePasswordStrength } from './checks.ts';
import { AuthLayout, TextLink } from './ui.tsx';

type Errors = { email?: string; username?: string; password?: string };
type Name = keyof Errors;

/**
 * W-AUTH-03 · Create account. Each field is checked against the rules the client knows once it
 * was left or the form was sent, and its message clears as soon as the value is fine (UI-058);
 * the server's answer goes under the field it is about (`409`: username taken; `422`: by its
 * message, the password strength otherwise). Then W-AUTH-04 asks to open the e-mail. Google
 * comes first when configured; a first Google sign-up goes on to W-AUTH-06. `next` (a same-site
 * path only) is handed on to every page after this one (WID-005).
 */
export default function RegisterScreen() {
  const session = useSession();
  const location = useLocation();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  // "Change it" on W-AUTH-04: the name of the sign-up that was just made, which still holds it.
  const heldName = carriedUsername(location.state);
  const [values, setValues] = useState({
    email: carriedEmail(location.state) ?? '',
    username: heldName ?? '',
    password: '',
  });
  const [checked, setChecked] = useState<Record<Name, boolean>>({
    email: false,
    username: false,
    password: false,
  });
  const [serverErrors, setServerErrors] = useState<Errors>({});
  const [failure, setFailure] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const limited = useSecondsUntil(limitedUntil) > 0;
  const form = useRef<HTMLFormElement>(null);
  const first = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const google = useGoogleSignIn({
    onLimited: (seconds) => setLimitedUntil(limitEnds(seconds)),
  });

  useEffect(() => {
    first.current?.focus();
  }, []);

  const name = usernameFrom(values.username);
  const ruleErrors: Errors = {
    email: emailError(values.email) ?? undefined,
    username: usernameError(name) ?? undefined,
    password: passwordError(values.password) ?? undefined,
  };
  // BG-ID-01, BG-ID-02: the server's availability check and strength preview while typing.
  const usernameCheck = useUsernameCheck(name, !values.username || Boolean(ruleErrors.username));
  const passwordStrength = usePasswordStrength(values.password, {
    email: values.email,
    username: name,
  });
  const meter = strengthView(passwordStrength, 'W-AUTH-03', !ruleErrors.password);

  if (session.status === 'authenticated') {
    return google.created ? (
      <Navigate to={welcomePath(next)} replace state={FIRST_GOOGLE_SIGN_IN} />
    ) : (
      <Navigate to={next} replace />
    );
  }

  const errorOf = (field: Name) => {
    const error = plainErrorOf(field);
    return error === copy.usernameTaken && name === heldName
      ? `${error} Your first sign-up holds it for up to 7 days. Pick another for now.`
      : error;
  };

  const plainErrorOf = (field: Name) =>
    serverErrors[field] ??
    (checked[field] ? ruleErrors[field] : undefined) ??
    (field === 'username' && usernameCheck.state === 'unavailable'
      ? usernameCheck.message
      : undefined) ??
    null;

  function change(field: Name, value: string) {
    setValues((now) => ({ ...now, [field]: value }));
    setServerErrors((now) => ({ ...now, [field]: undefined }));
  }

  function check(field: Name) {
    if (values[field]) setChecked((now) => ({ ...now, [field]: true }));
  }

  function signUpWithGoogle(credential: string) {
    if (busy || limited) return;
    setFailure(null);
    void google.signIn(credential);
  }

  async function register(event: FormEvent) {
    event.preventDefault();
    if (busy || limited) return;
    setChecked({ email: true, username: true, password: true });
    setFailure(null);
    google.clearProblem();
    if (ruleErrors.email || ruleErrors.username || ruleErrors.password) {
      focusFirstInvalid(form.current);
      return;
    }
    setBusy(true);
    try {
      await api('/api/auth/register', {
        method: 'POST',
        body: { email: values.email.trim(), username: name, password: values.password },
      });
      await navigate(withNext(paths.checkInbox(), next), {
        state: { email: values.email.trim(), username: name },
      });
    } catch (error) {
      if (!(error instanceof ApiError)) setFailure(copy.failed);
      else if (error.code === 'conflict') setServerErrors({ username: copy.usernameTaken });
      else if (error.code === 'validation') setServerErrors(fieldOf(error.message));
      else if (error.code === 'rate_limited') {
        setLimitedUntil(limitEnds(error.retryAfterSeconds));
      } else setFailure(error.status === 0 ? copy.noConnection : copy.failed);
      focusFirstInvalid(form.current);
    } finally {
      setBusy(false);
    }
  }

  return (
    <AuthLayout testId="W-AUTH-03" eyebrow="Open your cinema" title="Create account">
      {failure && (
        <Banner
          variant="inline"
          testId="W-AUTH-03.banner"
          tone="danger"
          icon="error"
          title="Couldn't create the account"
        >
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
        <TextField
          testId="W-AUTH-03.email"
          label="E-mail"
          type="email"
          name="email"
          autoComplete="email"
          placeholder="name@example.com"
          inputRef={first}
          value={values.email}
          onChange={(value) => change('email', value)}
          onBlur={() => check('email')}
          error={errorOf('email')}
        />
        <TextField
          testId="W-AUTH-03.username"
          label="Username"
          icon="alternate_email"
          name="username"
          autoComplete="username"
          placeholder="yourname"
          value={values.username}
          onChange={(value) => change('username', value)}
          onBlur={() => check('username')}
          error={errorOf('username')}
          notes={errorOf('username') ? [] : usernameNotes(usernameCheck, 'W-AUTH-03')}
          hint="3–30 characters: a–z, 0–9 and _"
        />
        <TextField
          testId="W-AUTH-03.password"
          label="Password"
          type="password"
          name="new-password"
          autoComplete="new-password"
          value={values.password}
          onChange={(value) => change('password', value)}
          onBlur={() => check('password')}
          error={errorOf('password')}
          strength={meter.strength}
          notes={errorOf('password') ? [] : meter.notes}
          hint={meter.notes.length ? undefined : 'At least 10 characters.'}
        />
        <p className="type-body-m text-text-tertiary">
          By creating an account you agree to our Terms and Privacy Policy.
        </p>
        <Button
          type="submit"
          variant="primary"
          fullWidth
          testId="W-AUTH-03.create-account"
          loading={busy || google.busy}
          loadingLabel="Creating account"
          rateLimitedUntil={limitedUntil}
        >
          Create account
        </Button>
      </form>
      <p className="text-center type-body-m text-text-secondary">
        Already have an account?{' '}
        <TextLink to={withNext(paths.login(), next)} testId="W-AUTH-03.log-in">
          Log in
        </TextLink>
      </p>
    </AuthLayout>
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
  // After React has drawn the errors.
  setTimeout(() => form?.querySelector<HTMLInputElement>('[aria-invalid="true"]')?.focus());
}
