import type { Schemas } from '@solaris/api-types';
import { ApiError } from '../../api/errors.ts';
import { copy } from './rules.ts';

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
