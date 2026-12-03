import { type FormEvent, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { AuthFrame, Field } from './parts.tsx';
import { copy, emailError, sentence } from './rules.ts';
import { buttonStyles, linkStyle } from './styles.ts';

/**
 * W-AUTH-05 · Forgot password. The server answers `202` whether or not the account exists, so
 * the next page (W-AUTH-04.reset) reads the same for every e-mail. The e-mails link here as
 * "reset your password" (`reset_url`, spec section 13).
 */
export default function ForgotPasswordPage() {
  const navigate = useNavigate();
  const [email, setEmail] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function send(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
    const invalid = emailError(email);
    setError(invalid);
    if (invalid) return;
    setBusy(true);
    try {
      await api('/api/auth/password/forgot', { method: 'POST', body: { email: email.trim() } });
      navigate('/forgot-password/sent', { state: { email: email.trim() } });
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === 'validation') {
        setError(sentence(failure.message));
      } else {
        setError(
          failure instanceof ApiError && failure.status === 0 ? copy.noConnection : copy.failed,
        );
      }
    } finally {
      setBusy(false);
    }
  }

  return (
    <AuthFrame
      testId="W-AUTH-05"
      eyebrow="PASSWORD RESET"
      title="Forgot password?"
      intro="Enter your e-mail and we'll send you a link to set a new one."
    >
      <form noValidate onSubmit={(event) => void send(event)} className="flex flex-col gap-4">
        <Field
          testId="W-AUTH-05.email"
          label="E-mail"
          type="email"
          name="email"
          autoComplete="email"
          placeholder="name@example.com"
          value={email}
          onChange={(event) => setEmail(event.target.value)}
          error={error}
        />
        <button
          type="submit"
          data-testid="W-AUTH-05.send-link"
          disabled={busy}
          aria-busy={busy}
          className={buttonStyles.primary}
        >
          {busy ? 'Sending' : 'Send link'}
        </button>
      </form>
      <p className="text-center text-sm text-neutral-300">
        Remembered it?{' '}
        <Link to="/login" data-testid="W-AUTH-05.log-in" className={linkStyle}>
          Log in
        </Link>
      </p>
    </AuthFrame>
  );
}
