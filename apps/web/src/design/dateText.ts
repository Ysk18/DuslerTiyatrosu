/** Reading and writing the dates of C-DATE-TIME-FIELD (British style, Monday first). */

/** A day and a time as `datetime-local` writes them: `2026-11-20T21:00`, in local time. */
export type LocalValue = string;

export const WEEKDAYS = [
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
  'Sunday',
];
export const MONTHS = [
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

export const pad = (n: number) => String(n).padStart(2, '0');
export const dayKey = (date: Date) =>
  `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
export const startOfDay = (date: Date) =>
  new Date(date.getFullYear(), date.getMonth(), date.getDate());
/** Monday 0 … Sunday 6. */
export const weekdayIndex = (date: Date) => (date.getDay() + 6) % 7;

export function realDate(year: number, month: number, day: number): Date | null {
  const date = new Date(year, month - 1, day);
  return date.getFullYear() === year && date.getMonth() === month - 1 && date.getDate() === day
    ? date
    : null;
}

function monthOf(word: string): number | null {
  const lower = word.toLowerCase();
  if (lower.length < 3) return null;
  const index = MONTHS.findIndex((month) => month.toLowerCase().startsWith(lower));
  return index < 0 ? null : index + 1;
}

/**
 * A time typed in the time field: `21:00`, `9:05`, `2130`, `21`, `8 PM`, `12:15 am`. Answers
 * `HH:mm`, or `null` when it is not a time.
 */
export function parseTimeText(text: string): string | null {
  const match = /^\s*(\d{1,2})(?:[:.]?(\d{2}))?\s*([ap]\.?m\.?)?\s*$/i.exec(text);
  if (!match) return null;
  let hour = Number(match[1]);
  const minute = match[2] === undefined ? 0 : Number(match[2]);
  const period = match[3]?.toLowerCase().replace(/\./g, '');
  if (period) {
    if (hour < 1 || hour > 12) return null;
    hour = (hour % 12) + (period === 'pm' ? 12 : 0);
  }
  if (hour > 23 || minute > 59) return null;
  return `${pad(hour)}:${pad(minute)}`;
}

/**
 * A date typed in the date field, read British style: `20 Nov`, `Fri 20 Nov 2026`, `20/11/2026`,
 * `2026-11-20`, a weekday (`fri`: the next one, today included), `today`, `tomorrow`. A day
 * without a year that has passed is next year's. A time after it (`15 Jan 2027 20:00`,
 * `2026-11-20T19:30`) comes back too. `null` when it is not a date.
 */
export function parseDateText(
  text: string,
  now: Date = new Date(),
  { past = false }: { past?: boolean } = {},
): { date: string; time?: string } | null {
  const clean = text.trim().replace(/\s+/g, ' ');
  if (!clean) return null;
  const today = startOfDay(now);

  // A time at the end ("… 20:00", "…T19:30", "… 8 PM").
  let rest = clean;
  let time: string | undefined;
  const timeMatch =
    /(?:[T ]|^)(\d{1,2}(?:[:.]\d{2})(?:\s*[ap]\.?m\.?)?|\d{1,2}\s*[ap]\.?m\.?)$/i.exec(clean);
  if (timeMatch && timeMatch.index > 0) {
    const parsed = parseTimeText(timeMatch[1]);
    if (parsed === null) return null;
    time = parsed;
    rest = clean.slice(0, timeMatch.index).trim();
  }
  const answer = (date: Date | null) =>
    date ? (time ? { date: dayKey(date), time } : { date: dayKey(date) }) : null;

  const lower = rest.toLowerCase();
  if (lower === 'today') return answer(today);
  if (lower === 'yesterday')
    return answer(new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1));
  if (lower === 'tomorrow')
    return answer(new Date(today.getFullYear(), today.getMonth(), today.getDate() + 1));

  let match = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(rest);
  if (match) return answer(realDate(Number(match[1]), Number(match[2]), Number(match[3])));

  match = /^(\d{1,2})[/.](\d{1,2})[/.](\d{4})$/.exec(rest);
  if (match) return answer(realDate(Number(match[3]), Number(match[2]), Number(match[1])));

  // "Fri 20 Nov 2026", "20 Nov", "20 November 2026" (a weekday in front is ignored).
  match = /^(?:[a-z]+,? )?(\d{1,2}) ([a-z]+)\.?(?: (\d{4}))?$/i.exec(rest);
  if (match) {
    const month = monthOf(match[2]);
    if (month === null) return null;
    const day = Number(match[1]);
    if (match[3]) return answer(realDate(Number(match[3]), month, day));
    const thisYear = realDate(today.getFullYear(), month, day);
    if (past) {
      if (thisYear && thisYear <= today) return answer(thisYear);
      return answer(realDate(today.getFullYear() - 1, month, day));
    }
    if (thisYear && thisYear >= today) return answer(thisYear);
    return answer(realDate(today.getFullYear() + 1, month, day));
  }

  // A weekday alone: the next one (the last one when looking back), today included.
  if (/^[a-z]{3,}$/i.test(rest)) {
    const index = WEEKDAYS.findIndex((day) => day.toLowerCase().startsWith(lower));
    if (index < 0) return null;
    const ahead = past
      ? -((weekdayIndex(today) - index + 7) % 7)
      : (index - weekdayIndex(today) + 7) % 7;
    return answer(new Date(today.getFullYear(), today.getMonth(), today.getDate() + ahead));
  }
  return null;
}

export function split(value: LocalValue): { date: Date | null; time: string } {
  const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}:\d{2})/.exec(value);
  if (!match) return { date: null, time: '' };
  return {
    date: realDate(Number(match[1]), Number(match[2]), Number(match[3])),
    time: match[4],
  };
}

/** "Fri 20 Nov 2026". */
export function dayText(date: Date): string {
  return `${WEEKDAYS[weekdayIndex(date)].slice(0, 3)} ${date.getDate()} ${MONTHS[date.getMonth()].slice(0, 3)} ${date.getFullYear()}`;
}

/** "Friday 20 November 2026", a day button's name. */
export function dayName(date: Date): string {
  return `${WEEKDAYS[weekdayIndex(date)]} ${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

export const toLocal = (date: Date) =>
  `${dayKey(date)}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
