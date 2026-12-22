import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { copy, sentence } from '../../auth/rules.ts';
import type { FieldNote } from '../../design/index.ts';

type Strength = Schemas['PasswordStrength'];

/** "Fri 20 Nov 2026" without the weekday: "20 Nov 2026" (the account's "Last changed"). */
export function shortDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  return date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
}

/**
 * What the server says about a username while it is typed (BG-ID-01): `checking` 400 ms after
 * typing stops until the answer, then `available` or the reason it cannot be taken. `idle` when
 * there is nothing to ask (`skip`: empty, the client's own rule already failed, the current name)
 * or the check could not answer: the server still decides when the form is sent.
 */
export type UsernameCheck =
  | { state: 'idle' }
  | { state: 'checking' }
  | { state: 'available' }
  | { state: 'unavailable'; message: string };

export function useUsernameCheck(name: string, skip: boolean): UsernameCheck {
  const [answer, setAnswer] = useState<{ name: string; check: UsernameCheck } | null>(null);

  useEffect(() => {
    if (skip) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      api<Schemas['UsernameAvailability']>(
        `/api/users/username-available?username=${encodeURIComponent(name)}`,
        { signal: controller.signal },
      )
        .then((result) => setAnswer({ name, check: usernameCheckOf(result) }))
        .catch(() => {
          if (!controller.signal.aborted) setAnswer({ name, check: { state: 'idle' } });
        });
    }, 400);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [name, skip]);

  if (skip) return { state: 'idle' };
  return answer?.name === name ? answer.check : { state: 'checking' };
}

function usernameCheckOf(result: Schemas['UsernameAvailability']): UsernameCheck {
  if (result.available) return { state: 'available' };
  switch (result.reason) {
    case 'taken':
      return { state: 'unavailable', message: copy.usernameTaken };
    case 'invalid_format':
      return { state: 'unavailable', message: copy.usernameInvalid };
    case 'reserved':
      return { state: 'unavailable', message: copy.usernameReserved };
    default:
      return { state: 'idle' };
  }
}

/** The status line of a username check under the field (`<page>.username-checking`, …). */
export function usernameNotes(check: UsernameCheck, page: string): FieldNote[] {
  if (check.state === 'checking') {
    return [
      {
        tone: 'pending',
        text: 'Checking availability…',
        testId: `${page}.username-checking`,
      },
    ];
  }
  if (check.state === 'available') {
    return [{ tone: 'ok', text: 'Available', testId: `${page}.username-available` }];
  }
  return [];
}

/**
 * The server's strength preview of a new password (BG-ID-02), asked 300 ms after typing stops,
 * with the e-mail and username as hints. `null` while there is nothing to show: an empty
 * password, no answer yet, a failed request, or an answer without a verdict (not `ok` and no
 * reason). Save stays enabled whatever it says: the server decides when the form is sent.
 */
export function usePasswordStrength(
  password: string,
  hints: { email?: string; username?: string } = {},
): Strength | null {
  const [answer, setAnswer] = useState<{ key: string; strength: Strength | null } | null>(null);
  const email = hints.email?.trim() || null;
  const username = hints.username?.trim() || null;
  const key = JSON.stringify([password, email, username]);

  useEffect(() => {
    if (!password) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      api<Strength>('/api/auth/password-strength', {
        method: 'POST',
        body: { password, email, username } satisfies Schemas['PasswordStrengthRequest'],
        signal: controller.signal,
      })
        .then((strength) =>
          setAnswer({ key, strength: strength.ok || strength.reason ? strength : null }),
        )
        .catch(() => {
          if (!controller.signal.aborted) setAnswer({ key, strength: null });
        });
    }, 300);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [key, password, email, username]);

  if (!password || answer?.key !== key) return null;
  return answer.strength;
}

const STRENGTH_WORDS = ['Too weak', 'Too weak', 'Fair', 'Good', 'Strong'];

/**
 * The meter and its lines (W-AUTH-03, W-AUTH-08, W-ACCOUNT-02): "STRONG · 4/4" and "Strong
 * password", or the estimator's reason and "Needs to be Good (3 of 4) or stronger". `lengthOk`
 * false: the client's own length message is under the field already, so no second line.
 */
export function strengthView(
  strength: Strength | null,
  page: string,
  lengthOk: boolean,
): { strength: { score: number; label: string } | null; notes: FieldNote[] } {
  if (!strength) return { strength: null, notes: [] };
  const score = Math.min(4, Math.max(0, strength.score));
  const meter = { score, label: STRENGTH_WORDS[score] };
  if (strength.ok) {
    return {
      strength: meter,
      notes: [
        {
          tone: 'ok',
          text: score >= 4 ? 'Strong password' : 'Good password',
          testId: `${page}.password-ok`,
        },
      ],
    };
  }
  if (!lengthOk) return { strength: meter, notes: [] };
  return {
    strength: meter,
    notes: [
      ...(strength.reason
        ? [
            {
              tone: 'warn' as const,
              text: sentence(strength.reason),
              testId: `${page}.password-reason`,
            },
          ]
        : []),
      { tone: 'error', text: 'Needs to be Good (3 of 4) or stronger' },
    ],
  };
}
