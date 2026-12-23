/**
 * The account rules the server checks (identity spec, section 6), checked here first so the
 * user sees the reason before sending. The server stays the judge: it also scores the password
 * (zxcvbn), which the client does not repeat.
 */

/** Texts from `design/copy.md` (AUTH, ACCOUNT / SETTINGS). */
export const copy = {
  emailInvalid: 'Enter an e-mail like name@example.com',
  usernameInvalid: 'Use 3–30 lowercase letters, numbers or _.',
  usernameTaken: 'That username is taken.',
  /** SR-34: answered as `403 forbidden` (#407); copy.md M-ACCOUNT-02, W-ACCOUNT-01. */
  verifiedKeepsUsername:
    'A verified account keeps its username. Ask an admin if it needs to change.',
  usernameReserved: 'That username is not available.',
  passwordShort: 'Use at least 10 characters.',
  passwordLong: 'Use at most 128 characters.',
  wrongLogin: 'E-mail or password is incorrect.',
  noConnection: "We couldn't reach Solaris. Check your network and try again.",
  failed: "Couldn't load this. Check your connection and try again.",
  currentWrong: 'Your current password is incorrect.',
  currentMissing: 'Enter your current password.',
  adminCannotDelete: "You're an Admin. Another Admin has to remove your Admin role first.",
  saveFailed: "Couldn't save. Your changes are still here.",
};

/**
 * A `Retry-After` wait in words, for "Try again in {time}." (UI-122): "42 seconds", "1 minute",
 * "15 minutes" (whole minutes, rounded up, from a minute on; a minute when the server sent none).
 */
export function waitInWords(seconds: number | undefined): string {
  const wait = Math.max(1, Math.ceil(seconds ?? 60));
  if (wait < 60) return wait === 1 ? '1 second' : `${wait} seconds`;
  const minutes = Math.ceil(wait / 60);
  return minutes === 1 ? '1 minute' : `${minutes} minutes`;
}

/** `null` when `raw` looks like an e-mail the server accepts, else the message. */
export function emailError(raw: string): string | null {
  const email = raw.trim();
  const parts = email.split('@');
  const valid =
    email.length > 0 &&
    email.length <= 254 &&
    !/\s/.test(email) &&
    parts.length === 2 &&
    parts[0].length > 0 &&
    parts[1].includes('.');
  return valid ? null : copy.emailInvalid;
}

/** Usernames are 3–30 of `a–z`, `0–9`, `_`; the server stores them lowercase. */
export function usernameError(name: string): string | null {
  return /^[a-z0-9_]{3,30}$/.test(name) ? null : copy.usernameInvalid;
}

/** Length only (10–128 characters, as the server counts them). */
export function passwordError(password: string): string | null {
  const length = [...password].length;
  if (length < 10) return copy.passwordShort;
  if (length > 128) return copy.passwordLong;
  return null;
}

/** A server message as a sentence: capital first letter, full stop at the end. */
export function sentence(message: string): string {
  const text = message.trim();
  if (!text) return text;
  const capital = text[0].toUpperCase() + text.slice(1);
  return /[.!?]$/.test(capital) ? capital : `${capital}.`;
}

/** Seconds as `m:ss` ("Try again in 0:42"). */
export function formatWait(seconds: number): string {
  const whole = Math.max(0, Math.ceil(seconds));
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}

/** The answer the server gives for a verify or reset link it does not accept. */
export const EXPIRED_LINK = 'invalid or expired link';
