import { setPageTitle } from '../../app/pageTitle.ts';
import { useEffect } from 'react';
import { ApiError } from '../../api/errors.ts';
import { copy, sentence, waitInWords } from '../../auth/rules.ts';

/**
 * What the sign-in pages hand each other through the router's `state` (never the address: an
 * e-mail address does not belong in a URL, the history or a log). The pages' addresses are in
 * `src/app/paths.ts`.
 */

/** The e-mail a page was given by the one before it (`{ email }`), or `null`. */
export function carriedEmail(state: unknown): string | null {
  if (typeof state !== 'object' || state === null) return null;
  const email = (state as { email?: unknown }).email;
  return typeof email === 'string' && email.trim() ? email.trim() : null;
}

/** The username W-AUTH-03 just signed up with (`{ username }`), for "Change it", or `null`. */
export function carriedUsername(state: unknown): string | null {
  if (typeof state !== 'object' || state === null) return null;
  const username = (state as { username?: unknown }).username;
  return typeof username === 'string' && username ? username : null;
}

/** The state that opens W-AUTH-06: only a first Google sign-in sets it (UI-125). */
export const FIRST_GOOGLE_SIGN_IN = { firstGoogleSignIn: true } as const;

export function isFirstGoogleSignIn(state: unknown): boolean {
  return (
    typeof state === 'object' &&
    state !== null &&
    (state as { firstGoogleSignIn?: unknown }).firstGoogleSignIn === true
  );
}

/** What the user typed as a username, as the server stores it: no "@", lowercase. */
export function usernameFrom(typed: string): string {
  return typed.trim().replace(/^@/, '').toLowerCase();
}

/** The moment a rate limit of `seconds` (from `Retry-After`, a minute when missing) ends. */
export function limitEnds(seconds: number | undefined): number {
  return Date.now() + (seconds ?? 60) * 1000;
}

/** What to say when a username was not saved (`409`: taken; `422`: the server's reason). */
export function usernameFailure(failure: unknown): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  // `409` is a taken name, or a verified account that keeps its name (SR-34): that one says
  // so in the API's message.
  if (failure.code === 'conflict') {
    return /verified/i.test(failure.message) ? sentence(failure.message) : copy.usernameTaken;
  }
  if (failure.code === 'validation') return sentence(failure.message);
  return failure.status === 0 ? copy.noConnection : copy.failed;
}

/** Sets the document title while the page is open ("Log in · Solaris"). */
export function useDocumentTitle(title: string) {
  useEffect(() => setPageTitle(title), [title]);
}

/** "Too many attempts. Try again in {time}." with the wait from `Retry-After` (UI-122). */
export function tooManyAttempts(seconds: number | undefined): string {
  return `Too many attempts. Try again in ${waitInWords(seconds)}.`;
}
