import { type ReactNode, useState } from 'react';
import GoogleButton from './GoogleButton.tsx';
import { googleClientId, type GoogleButtonText } from './google.ts';
import type { GoogleProblem } from './googleSignIn.ts';
import { Banner } from './parts.tsx';
import { copy } from './rules.ts';

/**
 * The other ways in on W-AUTH-02 and W-AUTH-03: Google's button, then `children` (the passkey
 * button on Log in), then "or with e-mail". Nothing when Google is not configured or its script
 * cannot load and there is no other way.
 */
export function GoogleSection({
  page,
  text,
  onCredential,
  children,
}: {
  page: string;
  text: GoogleButtonText;
  onCredential: (credential: string) => void;
  children?: ReactNode;
}) {
  const [unavailable, setUnavailable] = useState(false);
  const google = Boolean(googleClientId()) && !unavailable;
  if (!google && !children) return null;
  return (
    <>
      {google && (
        <GoogleButton
          testId={`${page}.google`}
          text={text}
          onCredential={onCredential}
          onUnavailable={() => setUnavailable(true)}
        />
      )}
      {children}
      <div className="flex items-center gap-3 text-xs text-neutral-400" role="separator">
        <span className="h-px flex-1 bg-neutral-800" />
        or with e-mail
        <span className="h-px flex-1 bg-neutral-800" />
      </div>
    </>
  );
}

/** The banner for a Google sign-in that did not go through (`.google-failed`). */
export function GoogleProblemBanner({
  testId,
  problem,
  limited,
}: {
  testId: string;
  problem: GoogleProblem | null;
  limited: boolean;
}) {
  if (!problem) return null;
  if (problem.kind === 'limited') {
    return limited ? (
      <Banner testId={testId} tone="danger" title="Too many attempts">
        For your security, logging in is paused for a moment.
      </Banner>
    ) : null;
  }
  if (problem.kind === 'offline') {
    return (
      <Banner testId={testId} tone="danger" title="No connection">
        {copy.noConnection}
      </Banner>
    );
  }
  return (
    <Banner testId={testId} tone="danger" title="Couldn't sign in with Google">
      {problem.kind === 'google-other-account'
        ? "An account with this e-mail exists, and this Google account isn't connected to it. Log in with your e-mail."
        : 'Something went wrong on the way. Try again, or use your e-mail.'}
    </Banner>
  );
}
