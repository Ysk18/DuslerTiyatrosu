import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useCurrentUser, useSession } from '../../api/session.ts';
import { useKept } from '../../app/kept.ts';

/** A TMDB id from an address segment: digits only, so `/film/past-lives` is not sent to the API. */
export function parseId(raw: string | null | undefined): number | null {
  if (!raw || !/^\d{1,15}$/.test(raw)) return null;
  const id = Number(raw);
  return id > 0 ? id : null;
}

export type Loaded<T> =
  { status: 'loading' } | { status: 'ok'; data: T } | { status: 'not-found' } | { status: 'error' };

/**
 * Reads `path` with `api()` and keeps its state; `null` means there is nothing to read
 * (`not-found` at once). The second value loads it again ("Try again"). A `404` is
 * `not-found`: the page shows C-NOT-FOUND, whether the thing is missing or hidden. With
 * `keep`, Back shows the answer the page had, without asking again.
 */
export function useApi<T>(
  path: string | null,
  { keep: keeps = false }: { keep?: boolean } = {},
): [Loaded<T>, () => void] {
  const { read, keep } = useKept();
  const [attempt, setAttempt] = useState(0);
  // The answer is kept with the request it belongs to, so a new path or a retry shows
  // `loading` until its own answer arrives.
  const key = `${path}#${attempt}`;
  const [result, setResult] = useState<{ key: string; state: Loaded<T> } | null>(null);
  const answered = result?.key === key;
  const kept = keeps && path !== null && !answered ? read<Loaded<T>>(path) : undefined;
  if (kept) setResult({ key, state: kept });

  useEffect(() => {
    if (path === null || answered) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setResult({ key, state: { status: 'ok', data } }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        const state: Loaded<T> =
          error instanceof ApiError && error.status === 404
            ? { status: 'not-found' }
            : { status: 'error' };
        setResult({ key, state });
      });
    return () => controller.abort();
  }, [path, key, answered]);

  useEffect(() => {
    if (keeps && path !== null && result?.key === key && result.state.status === 'ok') {
      keep(path, result.state);
    }
  }, [keeps, path, key, result, keep]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  if (path === null) return [{ status: 'not-found' }, retry];
  return [answered ? result.state : { status: 'loading' }, retry];
}

/** The signed-in user's name, `null` for a guest (and while the session is still unknown). */
export function useMember(): string | null {
  const session = useSession();
  const me = useCurrentUser();
  return session.status === 'authenticated' ? (me?.username ?? null) : null;
}

/** The viewer's country for "Where to watch" (FR-05.10): the account's, Turkey for guests. */
export function useCountry(): string {
  const me = useCurrentUser();
  return me?.country ?? 'TR';
}

/** "Turkey" for `TR`, in English (the UI language; the design writes Turkey, not Türkiye). */
export function countryName(code: string): string {
  if (code.toUpperCase() === 'TR') return 'Turkey';
  try {
    return new Intl.DisplayNames(['en'], { type: 'region' }).of(code.toUpperCase()) ?? code;
  } catch {
    return code;
  }
}

export type FilmState = Schemas['FilmStateDto'];

/** `GET /api/profiles/me/films/{id}`: whether I logged it, my rating, my watchlist. */
export const filmStatePath = (filmId: number) => `/api/profiles/me/films/${filmId}`;

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

export interface CalendarDate {
  /** `Fri` */
  weekday: string;
  /** `4` */
  day: number;
  /** `Dec` */
  month: string;
  year: number;
  /** `December 2026`, the heading of a month group. */
  monthYear: string;
  /** `Fri 4 Dec 2026` */
  full: string;
  /** `4 Dec 2026` */
  short: string;
}

/**
 * A `YYYY-MM-DD` date from the API as calendar parts. It is read as a calendar day, never as a
 * moment, so the viewer's time zone cannot move it to the day before. `null` when malformed.
 */
export function calendarDate(iso: string | null | undefined): CalendarDate | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso ?? '');
  if (!match) return null;
  const [year, month, day] = [Number(match[1]), Number(match[2]), Number(match[3])];
  const weekday = WEEKDAYS[new Date(Date.UTC(year, month - 1, day)).getUTCDay()];
  const name = MONTHS[month - 1];
  if (!weekday || !name || day < 1 || day > 31) return null;
  const short = name.slice(0, 3);
  return {
    weekday,
    day,
    month: short,
    year,
    monthYear: `${name} ${year}`,
    full: `${weekday} ${day} ${short} ${year}`,
    short: `${day} ${short} ${year}`,
  };
}

/** `106` → `1 h 46 min`. */
export function formatRuntime(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `${rest} min`;
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}

/** `4.25` → `4.3`, `4` → `4`: a rating as people write it. */
export function formatStars(stars: number): string {
  return Number.isInteger(stars) ? String(stars) : stars.toFixed(1).replace(/\.0$/, '');
}

/** A toast's words for a failed change: the wait for a `429`, the fallback otherwise. */
export function failureText(error: unknown, fallback: string): string {
  if (error instanceof ApiError && error.status === 429) {
    const wait = error.retryAfterSeconds;
    return wait
      ? `Too many changes. Try again in ${Math.floor(wait / 60)}:${String(wait % 60).padStart(2, '0')}.`
      : 'Too many changes. Try again in a moment.';
  }
  return fallback;
}

/** The first letters of up to two words of a name ("Maria Dominguez" → "MD"). */
export function personInitials(name: string) {
  const words = name.split(/\s+/).filter(Boolean);
  const letters = words.length > 1 ? words[0][0] + words[words.length - 1][0] : name.slice(0, 2);
  return letters.toUpperCase();
}
