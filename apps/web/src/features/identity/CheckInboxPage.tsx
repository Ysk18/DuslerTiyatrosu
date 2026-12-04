import { useState } from 'react';
import { Link, useLocation } from 'react-router';
import { api } from '../../api/client.ts';
import { useCountdown } from './hooks.ts';
import { AuthFrame, Ticket } from './parts.tsx';
import { copy, formatWait } from './rules.ts';
import { buttonStyles, linkStyle } from './styles.ts';

/** How long to wait between two mails, so a double click does not spend the hourly budget. */
const RESEND_COOLDOWN_SECONDS = 60;

/**
 * W-AUTH-04 · Check your inbox, after Create account (`verify`) or Forgot password (`reset`,
 * state `.reset`). The e-mail comes with the navigation; after a reload it is gone, so the page
 * explains without it and offers no resend.
 */
export default function CheckInboxPage({ kind }: { kind: 'verify' | 'reset' }) {
  const location = useLocation();
  const state = location.state as { email?: unknown } | null;
  const email = typeof state?.email === 'string' ? state.email : null;
  const [wait, startWait] = useCountdown(email ? RESEND_COOLDOWN_SECONDS : 0);
  const [failure, setFailure] = useState<string | null>(null);

  async function resend() {
    if (!email || wait > 0) return;
    setFailure(null);
    startWait(RESEND_COOLDOWN_SECONDS);
    try {
      await api(kind === 'verify' ? '/api/auth/verify-email/resend' : '/api/auth/password/forgot', {
        method: 'POST',
        body: { email },
      });
    } catch {
      setFailure(copy.failed);
    }
  }

  const resendButton = email && (
    <div aria-live="polite">
      <button
        type="button"
        data-testid="W-AUTH-04.resend-link"
        disabled={wait > 0}
        onClick={() => void resend()}
        className={kind === 'verify' ? `${buttonStyles.primary} w-full` : linkStyle}
      >
        {wait > 0 ? `Resend in ${formatWait(wait)}` : 'Resend link'}
      </button>
    </div>
  );

  if (kind === 'reset') {
    return (
      <AuthFrame
        testId="W-AUTH-04"
        eyebrow="PASSWORD RESET"
        title="Check your inbox"
        intro={
          email
            ? `If there's an account for ${email}, we sent a link. It works for 30 minutes and opens in your browser.`
            : "If there's an account for this e-mail, we've sent a link to reset your password."
        }
      >
        <Ticket
          kind="ADMIT ONE · NEW PASSWORD"
          valid="Link valid for 30 minutes"
          amount="30"
          unit="MINUTES"
        />
        <p className="text-sm text-neutral-400">Can't find it? Check spam or promotions.</p>
        <Link to="/login" data-testid="W-AUTH-04.back-to-log-in" className={buttonStyles.secondary}>
          Back to log in
        </Link>
        {resendButton && (
          <div className="flex items-center justify-center gap-1 text-sm text-neutral-300">
            No e-mail? {resendButton}
          </div>
        )}
        {failure && (
          <p role="alert" className="text-sm text-orange-300">
            {failure}
          </p>
        )}
      </AuthFrame>
    );
  }

  return (
    <AuthFrame
      testId="W-AUTH-04"
      eyebrow="ONE MORE STEP"
      title="Check your inbox"
      intro={
        email
          ? `We sent a link to ${email}. It works for 24 hours. If you don't verify within 7 days, the account is removed.`
          : 'We sent you a link. Open it to verify your e-mail and activate your account.'
      }
    >
      <Ticket
        kind="ADMIT ONE · VERIFY E-MAIL"
        valid="Link valid for 24 hours"
        amount="24"
        unit="HOURS"
      />
      <p className="text-sm text-neutral-400">Can't find it? Check spam or promotions.</p>
      {resendButton}
      {failure && (
        <p role="alert" className="text-sm text-orange-300">
          {failure}
        </p>
      )}
      <p className="text-center text-sm text-neutral-300">
        Wrong e-mail?{' '}
        <Link to="/register" data-testid="W-AUTH-04.change-email" className={linkStyle}>
          Change it
        </Link>
      </p>
    </AuthFrame>
  );
}
