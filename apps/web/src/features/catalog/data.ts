import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';

/** TMDB's image CDN. The API gives image paths (`/abc.jpg`); posters and photos are never stored by us (NFR-29). */
const TMDB_IMAGES = 'https://image.tmdb.org/t/p';

/** The URL of a TMDB image at a TMDB size (`w185`, `w342`, `w780`, `w1280`), or `null` without a path. */
export function tmdbImage(path: string | null | undefined, size: string): string | null {
  return path ? `${TMDB_IMAGES}/${size}${path}` : null;
}

/** A TMDB id from an address segment: digits only, so `/film/past-lives` is not sent to the API. */
export function parseId(raw: string | undefined): number | null {
  if (!raw || !/^\d{1,15}$/.test(raw)) return null;
  const id = Number(raw);
  return id > 0 ? id : null;
}

export type Loaded<T> =
  { status: 'loading' } | { status: 'ok'; data: T } | { status: 'not-found' } | { status: 'error' };

/**
 * Reads `path` with `api()` and keeps its state; `null` means there is nothing to read
 * (`not-found` at once). The second value loads it again ("Try again").
 */
export function useApi<T>(path: string | null): [Loaded<T>, () => void] {
  const [attempt, setAttempt] = useState(0);
  // The answer is kept with the request it belongs to, so a new path or a retry shows
  // `loading` until its own answer arrives.
  const key = `${path}#${attempt}`;
  const [result, setResult] = useState<{ key: string; state: Loaded<T> } | null>(null);

  useEffect(() => {
    if (path === null) return;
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
  }, [path, key]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);
  if (path === null) return [{ status: 'not-found' }, retry];
  return [result?.key === key ? result.state : { status: 'loading' }, retry];
}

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
  /** `December 2026`, the heading of a month group. */
  monthYear: string;
  /** `Fri 4 Dec 2026` */
  full: string;
}

/**
 * A `YYYY-MM-DD` date from the API as calendar parts. It is read as a calendar day, never as a
 * moment, so the viewer's time zone cannot move it to the day before. `null` when malformed.
 */
export function calendarDate(iso: string): CalendarDate | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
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
    monthYear: `${name} ${year}`,
    full: `${weekday} ${day} ${short} ${year}`,
  };
}

/** `106` → `1 h 46 min`. */
export function formatRuntime(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `${rest} min`;
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}
