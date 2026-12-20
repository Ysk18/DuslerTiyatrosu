/** Dates, durations and links of the screenings screens, in the viewer's time zone (NFR-34). */

/** The viewer's own time zone, shown under every date field ("Europe/Istanbul"). */
export function timeZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

function parts(iso: string) {
  const date = new Date(iso);
  const get = (options: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat('en-GB', options).format(date);
  return {
    weekday: get({ weekday: 'short' }),
    day: get({ day: 'numeric' }),
    month: get({ month: 'short' }),
    year: get({ year: 'numeric' }),
    time: get({ hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }),
  };
}

/** "Fri 20 Nov, 21:00". */
export function dayTime(iso: string): string {
  const p = parts(iso);
  return `${p.weekday} ${p.day} ${p.month}, ${p.time}`;
}

/** "Fri 20 Nov 2026, 21:00" (the Film Event's date, W-EVENT-03). */
export function fullDayTime(iso: string): string {
  const p = parts(iso);
  return `${p.weekday} ${p.day} ${p.month} ${p.year}, ${p.time}`;
}

/** "Fri 20 Nov". */
export function day(iso: string): string {
  const p = parts(iso);
  return `${p.weekday} ${p.day} ${p.month}`;
}

/** "Thu 23:00": a time within the coming week. */
export function weekdayTime(iso: string): string {
  const p = parts(iso);
  return `${p.weekday} ${p.time}`;
}

/** "21:00". */
export function clock(iso: string): string {
  return parts(iso).time;
}

/** The card's mono line: "Fri 20 Nov · 21:00". */
export function eyebrowDate(iso: string, withTime = true): string {
  const p = parts(iso);
  const date = `${p.weekday} ${p.day} ${p.month}`;
  return withTime ? `${date} · ${p.time}` : date;
}

/**
 * The time until `iso` in its two largest units ("4 d 2 h", "2 h 12 min", "35 min"); seconds
 * only in the last minute. `null` once it has passed.
 */
export function timeLeft(iso: string, now = Date.now()): string | null {
  const ms = new Date(iso).getTime() - now;
  if (ms <= 0) return null;
  const minutes = Math.floor(ms / 60_000);
  if (minutes < 1) return `${Math.ceil(ms / 1000)} s`;
  const days = Math.floor(minutes / 1440);
  const hours = Math.floor((minutes % 1440) / 60);
  const mins = minutes % 60;
  if (days > 0) return hours > 0 ? `${days} d ${hours} h` : `${days} d`;
  if (hours > 0) return mins > 0 ? `${hours} h ${mins} min` : `${hours} h`;
  return `${mins} min`;
}

/** "2 h 4 min" for a runtime, `null` when unknown. */
export function runtime(minutes: number | null | undefined): string | null {
  if (!minutes) return null;
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `${rest} min`;
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}

/** The value of a `datetime-local` input for `date`, in the viewer's time zone. */
export function toLocalInput(date: Date | string): string {
  const d = typeof date === 'string' ? new Date(date) : date;
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** A `datetime-local` value read in the viewer's time zone, as an instant; `null` when empty. */
export function fromLocalInput(value: string): string | null {
  if (!value) return null;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? null : date.toISOString();
}

/** `days` days from `now`: the last start a date field offers (decision 37: 180 or 365). */
export function horizon(days: number, now = new Date()): Date {
  const end = new Date(now);
  end.setDate(end.getDate() + days);
  return end;
}

/** The last minute a date field offers: 23:59 on the day `days` days from now. */
export function horizonEnd(days: number, now = new Date()): Date {
  const end = horizon(days, now);
  end.setHours(23, 59, 0, 0);
  return end;
}

/** A secure link (FR-15.3): empty is fine, anything else must be `https://`. */
export function isSecureLink(value: string): boolean {
  return value.trim() === '' || /^https:\/\/\S+$/i.test(value.trim());
}

/** An optional text as the API takes it: trimmed, `null` when empty. */
export const optional = (value: string) => value.trim() || null;

/** "1 film", "8 films". */
export function count(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** The leader countdown's words: "2 d 21 h 12 min", "3 h 5 min", "42 s" (W-NIGHT-05). */
export function leaderLeft(iso: string, now = Date.now()): string | null {
  const ms = new Date(iso).getTime() - now;
  if (ms <= 0) return null;
  if (ms < 60_000) return `${Math.ceil(ms / 1000)} s`;
  const minutes = Math.floor(ms / 60_000);
  const days = Math.floor(minutes / 1440);
  const hours = Math.floor((minutes % 1440) / 60);
  const mins = minutes % 60;
  return [days ? `${days} d` : null, days || hours ? `${hours} h` : null, `${mins} min`]
    .filter(Boolean)
    .join(' ');
}
