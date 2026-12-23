import { useState } from 'react';
import { useLocation, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { safeNext, withNext } from '../../auth/next.ts';
import { copy, formatWait } from '../../auth/rules.ts';
import { Banner, Button, ButtonLink, TicketCard, useCountdown } from '../../design/index.ts';
import { carriedEmail, carriedUsername } from './authState.ts';
import { AuthLayout, LiveStatus, TextButton, TextLink } from './ui.tsx';

/** How long the resend waits after a link was sent (the server limits sends too). */
export const RESEND_COOLDOWN_SECONDS = 60;

/**
 * W-AUTH-04 · Check your inbox, after creating an account (`/register/check-inbox`) and after
 * asking for a reset link (`/forgot-password/sent`, `.reset`). The e-mail comes from the page
 * before (router state, never the address). Resend waits a minute between sends; the reset
 * answer is the same for every address, so nothing here tells whether an account exists.
 */
export default function CheckInboxScreen({ variant }: { variant: 'signup' | 'reset' }) {
  const location = useLocation();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  const logIn = withNext(paths.login(), next);
  const email = carriedEmail(location.state);
  const username = carriedUsername(location.state) ?? undefined;
  const [wait, startWait] = useCountdown(email ? RESEND_COOLDOWN_SECONDS : 0);
  const [sending, setSending] = useState(false);
  const [sent, setSent] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function resend() {
    if (!email || sending || wait > 0) return;
    setSending(true);
    setProblem(null);
    setSent(false);
    try {
      await api(
        variant === 'signup' ? '/api/auth/verify-email/resend' : '/api/auth/password/forgot',
        {
          method: 'POST',
          body: { email },
        },
      );
      setSent(true);
      startWait(RESEND_COOLDOWN_SECONDS);
    } catch (error) {
      if (error instanceof ApiError && error.code === 'rate_limited') {
        startWait(error.retryAfterSeconds ?? RESEND_COOLDOWN_SECONDS);
      } else {
        setProblem(
          error instanceof ApiError && error.status === 0 ? copy.noConnection : copy.failed,
        );
      }
    } finally {
      setSending(false);
    }
  }

  const reset = variant === 'reset';
  return (
    <AuthLayout
      testId="W-AUTH-04"
      eyebrow={reset ? 'Password reset' : 'One more step'}
      title="Check your inbox"
      intro={
        reset
          ? "If there's an account for this e-mail, we've sent a link to reset your password."
          : 'We sent you a link. Open it to verify your e-mail and activate your account.'
      }
    >
      <TicketCard
        variant="static"
        eyebrow={`Admit one · ${reset ? 'New password' : 'Verify e-mail'}`}
        title={email ?? 'Your e-mail'}
        detail={reset ? 'Link valid for 30 minutes' : 'Link valid for 24 hours'}
        stub={{ value: reset ? 30 : 24, label: reset ? 'Minutes' : 'Hours' }}
      />
      <p className="type-body-m text-text-tertiary">
        {reset
          ? 'It works for 30 minutes and opens in your browser.'
          : "If you don't verify within 7 days, the account is removed. Can't find it? Check spam or promotions."}
      </p>
      {problem && (
        <Banner
          variant="inline"
          testId="W-AUTH-04.banner"
          tone="danger"
          icon="error"
          title="Couldn't send the link"
        >
          {problem}
        </Banner>
      )}
      {sent && <LiveStatus>We sent a new link.</LiveStatus>}
      {reset ? (
        <>
          <ButtonLink
            to={logIn}
            variant="secondary"
            fullWidth
            testId="W-AUTH-04.back-to-log-in"
          >
            Back to log in
          </ButtonLink>
          {email && (
            <p className="text-center type-body-m text-text-secondary">
              No e-mail?{' '}
              <TextButton
                testId="W-AUTH-04.resend-link"
                disabled={wait > 0 || sending}
                onClick={() => void resend()}
              >
                {wait > 0 ? `Resend in ${formatWait(wait)}` : 'Resend link'}
              </TextButton>
            </p>
          )}
        </>
      ) : (
        <>
          {email && (
            <Button
              variant="secondary"
              fullWidth
              testId="W-AUTH-04.resend-link"
              loading={sending}
              aria-disabled={wait > 0 || undefined}
              onClick={() => void resend()}
            >
              {wait > 0 ? `Resend in ${formatWait(wait)}` : 'Resend link'}
            </Button>
          )}
          <p className="text-center type-body-m text-text-secondary">
            Wrong e-mail?{' '}
            <TextLink
              to={withNext(paths.register(), next)}
              state={email ? { email, username } : undefined}
              testId="W-AUTH-04.change-email"
            >
              Change it
            </TextLink>
          </p>
          <p className="text-center type-body-m text-text-secondary">
            Already verified?{' '}
            <TextLink
              to={logIn}
              state={email ? { email } : undefined}
              testId="W-AUTH-04.back-to-log-in"
            >
              Log in
            </TextLink>
          </p>
        </>
      )}
    </AuthLayout>
  );
}
