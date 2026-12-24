import { useState } from 'react';
import { Banner } from '../design/index.ts';
import GoogleButton from './GoogleButton.tsx';
import { googleClientId, type GoogleButtonText } from './google.ts';
import type { GoogleProblem } from './googleSignIn.ts';
import { copy, waitInWords } from './rules.ts';

/**
 * The Google way in on W-AUTH-02 and W-AUTH-03: Google's button, then "or with e-mail". Nothing
 * when Google is not configured or its script cannot load.
 */
export function GoogleSection({
  page,
  text,
  onCredential,
}: {
  page: string;
  text: GoogleButtonText;
  onCredential: (credential: string) => void;
}) {
  const [unavailable, setUnavailable] = useState(false);
  if (!googleClientId() || unavailable) return null;
  return (
    <>
      <GoogleButton
        testId={`${page}.google`}
        text={text}
        onCredential={onCredential}
        onUnavailable={() => setUnavailable(true)}
      />
      <div className="flex items-center gap-3 type-label-m text-text-tertiary" role="separator">
        <span className="h-px flex-1 bg-outline-subtle" />
        or with e-mail
        <span className="h-px flex-1 bg-outline-subtle" />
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
      <Banner variant="inline" tone="danger" testId={testId} title="Too many attempts">
        Try again in {waitInWords(problem.retryAfterSeconds)}.
      </Banner>
    ) : null;
  }
  if (problem.kind === 'offline') {
    return (
      <Banner variant="inline" tone="danger" testId={testId} title="No connection">
        {copy.noConnection}
      </Banner>
    );
  }
  return (
    <Banner variant="inline" tone="danger" testId={testId} title="Couldn't sign in with Google">
      {problem.kind === 'google-other-account'
        ? "Google can't open an account with this e-mail here. Log in or sign up with your e-mail, then connect Google in Account."
        : 'Something went wrong on the way. Try again, or use your e-mail.'}
    </Banner>
  );
}
