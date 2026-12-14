/** Dates, durations and images of the screenings screens. */

/** TMDB's image CDN; posters are never stored by us (NFR-29). */
const TMDB_IMAGES = 'https://image.tmdb.org/t/p';

/** The URL of a TMDB poster at `size`, or `null` without a path. */
export function posterUrl(path: string | null | undefined, size: 'w92' | 'w185' | 'w342' = 'w185') {
  return path ? `${TMDB_IMAGES}/${size}${path}` : null;
}

/** The viewer's own time zone, shown under every date field (NFR-34). */
export function timeZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

/** A date and time in the viewer's time zone, e.g. "Fri 4 Dec, 21:00". */
export function when(iso: string): string {
  return new Intl.DateTimeFormat('en-GB', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
  }).format(new Date(iso));
}

/**
 * The time until `iso` in the two largest units ("4 d 2 h", "2 h", "35 min"); seconds only in
 * the last minute. `null` once it has passed.
 */
export function timeLeft(iso: string, now = Date.now()): string | null {
  const ms = new Date(iso).getTime() - now;
  if (ms <= 0) return null;
  const minutes = Math.floor(ms / 60_000);
  if (minutes < 1) return `${Math.ceil(ms / 1000)} s`;
  const days = Math.floor(minutes / 1440);
  const hours = Math.floor((minutes % 1440) / 60);
  const mins = minutes % 60;
  const parts: [number, string][] =
    days > 0
      ? [
          [days, 'd'],
          [hours, 'h'],
        ]
      : hours > 0
        ? [
            [hours, 'h'],
            [mins, 'min'],
          ]
        : [[mins, 'min']];
  return parts
    .filter(([value], index) => index === 0 || value > 0)
    .map(([value, unit]) => `${value} ${unit}`)
    .join(' ');
}

/** The value of a `datetime-local` input for `iso`, in the viewer's time zone. */
export function toLocalInput(iso: string): string {
  const date = new Date(iso);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** A `datetime-local` value read in the viewer's time zone, sent as an instant with its offset. */
export function fromLocalInput(value: string): string | null {
  if (!value) return null;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? null : date.toISOString();
}

/** Whether `iso` falls on the same calendar day as `now`, in the viewer's time zone. */
export function isSameLocalDay(iso: string, now = new Date()): boolean {
  const date = new Date(iso);
  return (
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth() &&
    date.getDate() === now.getDate()
  );
}

/** Whether the local calendar day of `iso` has ended (FR-14.4: the ticket card goes then). */
export function dayHasEnded(iso: string, now = new Date()): boolean {
  const date = new Date(iso);
  const endOfDay = new Date(date.getFullYear(), date.getMonth(), date.getDate() + 1);
  return now.getTime() >= endOfDay.getTime();
}

/** "2014 · 196 min", leaving out what is unknown. */
export function filmFacts(year: number | null | undefined, minutes: number | null | undefined) {
  return [year, minutes ? `${minutes} min` : null].filter(Boolean).join(' · ');
}

/** A secure link (FR-15.3): empty is fine, anything else must be `https://`. */
export function isSecureLink(value: string): boolean {
  return value.trim() === '' || /^https:\/\/\S+$/i.test(value.trim());
}
