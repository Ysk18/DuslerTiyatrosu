import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { flushSync } from 'react-dom';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { getSession, refreshSession, startSessionWith } from '../../api/session.ts';

/** Why a Google sign-in did not go through (W-AUTH-02.google-failed and its kin). */
export type GoogleProblem =
  | { kind: 'google-failed' }
  | { kind: 'google-other-account' }
  | { kind: 'limited'; retryAfterSeconds: number }
  | { kind: 'offline' };

/** Where a user goes after a first Google sign-in: W-AUTH-06, then `next`. */
export function welcomePath(next: string): string {
  return next === '/' ? '/welcome/username' : `/welcome/username?next=${encodeURIComponent(next)}`;
}

/**
 * Signs in with a Google ID token (`POST /api/auth/google`) for Log in and Create account. On
 * success the session starts and the page re-renders as logged in; `created` says whether this
 * sign-in created the account, so the page opens W-AUTH-06 instead of `next`. `onLimited` gets
 * the seconds to wait after `429`.
 */
export function useGoogleSignIn({ onLimited }: { onLimited?: (seconds: number) => void } = {}) {
  const [created, setCreated] = useState(false);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<GoogleProblem | null>(null);

  async function signIn(idToken: string) {
    if (busy) return;
    setBusy(true);
    setProblem(null);
    try {
      // As for Log in: a startup refresh still in flight answers first.
      if (getSession().status === 'unknown') await refreshSession();
      if (getSession().status === 'authenticated') return;
      const answer = await api<Schemas['GoogleTokenResponse']>('/api/auth/google', {
        method: 'POST',
        body: { id_token: idToken },
      });
      // Committed before the session starts: the page's next render already goes to W-AUTH-06.
      flushSync(() => setCreated(answer.created));
      startSessionWith(answer);
    } catch (error) {
      const found = googleProblem(error);
      setProblem(found);
      if (found?.kind === 'limited') onLimited?.(found.retryAfterSeconds);
    } finally {
      setBusy(false);
    }
  }

  return { signIn, busy, problem, clearProblem: () => setProblem(null), created };
}

function googleProblem(error: unknown): GoogleProblem | null {
  if (!(error instanceof ApiError)) return { kind: 'google-failed' };
  if (error.code === 'account_suspended') return null; // the suspended screen takes over
  if (error.code === 'rate_limited') {
    return { kind: 'limited', retryAfterSeconds: error.retryAfterSeconds ?? 60 };
  }
  if (error.code === 'conflict') return { kind: 'google-other-account' };
  if (error.status === 0) return { kind: 'offline' };
  return { kind: 'google-failed' };
}
