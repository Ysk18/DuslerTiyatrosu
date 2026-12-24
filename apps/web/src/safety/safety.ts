import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { ApiError } from '../api/errors.ts';
import { useSecondsUntil } from '../design/hooks.ts';
import { copy, formatWait, sentence } from '../auth/rules.ts';

export type PrivacyLevel = Schemas['PrivacyLevel'];

/** Texts of the privacy and safety screens, from `design/copy.md` (PRIVACY / SAFETY). */
export const safetyCopy = {
  privacySaved: 'Privacy settings saved',
  privacyFailed: "Couldn't save. Your previous levels are kept.",
  levels: { public: 'Public', matches_only: 'Matches only', private: 'Private' } satisfies Record<
    PrivacyLevel,
    string
  >,
  gone: 'This content is no longer available.',
  goneDetail: "It may have been removed already, so there's nothing left to report.",
  sendFailed: "Couldn't send. Try again.",
  chooseReason: 'Choose a reason to send.',
  blockText:
    "They can't contact you or see your cinema while signed in, and you won't see theirs. In a group room, its owner and room moderators still see your messages there. They won't be told. You can unblock them later in Settings → Blocked users.",
  /**
   * The unblock confirmation without the design's last sentence ("Earlier matches,
   * conversations and match requests won't come back."): decision 6 (spec section 25) brings
   * them back on unblock.
   */
  unblockText:
    "They'll be able to find your cinema and contact you again, as your privacy settings allow.",
  noBlocks: "You haven't blocked anyone.",
};

/** Toasts after a block or an unblock (W-SAFETY-02, W-SAFETY-01). */
export const blockedToast = (username: string) => `@${username} is blocked.`;
export const unblockedToast = (username: string) => `@${username} is unblocked.`;

/** The levels from the most open to the strictest; the stricter of two wins (spec §11.2). */
export const LEVELS: PrivacyLevel[] = ['public', 'matches_only', 'private'];

export const stricter = (a: PrivacyLevel, b: PrivacyLevel): boolean =>
  LEVELS.indexOf(a) > LEVELS.indexOf(b);

/** What to say when an action (block, unblock, report) fails for a reason the user can't fix. */
export function actionFailure(error: unknown): string {
  return error instanceof ApiError && error.status === 0
    ? copy.noConnection
    : safetyCopy.sendFailed;
}

/** The wait a `429` asks for, in seconds (`Retry-After`), or `null` for any other failure. */
export function rateLimitWait(error: unknown): number | null {
  if (!(error instanceof ApiError) || error.status !== 429) return null;
  return error.retryAfterSeconds ?? 60;
}

/**
 * One action of a safety dialog (block, unblock, report): `run` resolves to `true` when it
 * worked. A `404` sets `gone` (the target is hidden or no longer exists; the dialog shows
 * "no longer available" and drops its action), a `429` starts `wait` (seconds, from
 * `Retry-After`; `waitUntil` is its end, for a button's `rateLimitedUntil`), a `422` sets `error` to the server's reason, any other failure a general one.
 */
export function useSafetyAction() {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [gone, setGone] = useState(false);
  const [waitUntil, setWaitUntil] = useState<number | null>(null);
  const wait = useSecondsUntil(waitUntil);

  async function run(action: () => Promise<unknown>): Promise<boolean> {
    if (busy) return false;
    setBusy(true);
    setError(null);
    try {
      await action();
      return true;
    } catch (failure) {
      const seconds = rateLimitWait(failure);
      if (seconds !== null) setWaitUntil(Date.now() + seconds * 1000);
      else if (failure instanceof ApiError && failure.status === 404) {
        setGone(true);
        setError(safetyCopy.gone);
      } else if (failure instanceof ApiError && failure.status === 422) {
        // Refused for a reason the user can act on (own content, a comment with an unsafe link).
        setError(sentence(failure.message));
      } else setError(actionFailure(failure));
      return false;
    } finally {
      setBusy(false);
    }
  }

  return { busy, error, gone, wait, waitUntil, run, setError };
}

/** The label of an action button that may be waiting for `Retry-After`. */
export const waitingLabel = (label: string, wait: number) =>
  wait > 0 ? `Try again in ${formatWait(wait)}` : label;
