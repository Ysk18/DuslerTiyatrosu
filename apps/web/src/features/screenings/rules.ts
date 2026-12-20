import type { Schemas } from '@solaris/api-types';
import {
  EVENT_DAYS,
  type FilmEvent,
  formProblem,
  isPast,
  messageOf,
  type Night,
  NIGHT_DAYS,
} from './data.ts';
import { fromLocalInput, horizon, isSecureLink } from './format.ts';

/** The rules of the screenings forms and lists, without React (they are tested directly). */

type FilmCard = Schemas['FilmCardDto'];
export type EventField =
  'film' | 'start' | 'venueName' | 'venueAddress' | 'ticket' | 'festival' | 'form';
export type EventProblems = Partial<Record<EventField, string>>;
export type { FilmCard };

/** A new night's start: two days ahead at 21:00. */
export function defaultStart(now = new Date()): Date {
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() + 2, 21);
}

/** The default deadline: the evening before the start, 23:00 (W-NIGHT-03). */
export function defaultDeadline(start: Date): Date {
  return new Date(start.getFullYear(), start.getMonth(), start.getDate() - 1, 23);
}

/** The problems of a night's two times before they are sent; the server checks again. */
export function nightTimeProblems(
  startValue: string,
  deadlineValue: string | null,
  now = Date.now(),
): { start?: string; deadline?: string } {
  const start = fromLocalInput(startValue);
  const problems: { start?: string; deadline?: string } = {};
  if (!start) problems.start = 'Pick a date and time.';
  else if (new Date(start).getTime() <= now) problems.start = 'Pick a time in the future.';
  else if (new Date(start).getTime() > horizon(NIGHT_DAYS, new Date(now)).getTime() + 86_400_000) {
    problems.start = 'Pick a start within the next 180 days.';
  }
  if (deadlineValue === null) return problems;
  const deadline = fromLocalInput(deadlineValue);
  if (!deadline) problems.deadline = 'Pick a date and time.';
  else if (new Date(deadline).getTime() <= now) problems.deadline = 'Pick a time in the future.';
  else if (start && new Date(deadline).getTime() >= new Date(start).getTime()) {
    problems.deadline = 'Voting has to close before the night starts.';
  }
  return problems;
}

/** A new event's start: a week ahead at 20:00. */
export function defaultEventStart(now = new Date()): Date {
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() + 7, 20);
}

export interface EventDraft {
  starts: string;
  venueName: string;
  venueAddress: string;
  ticket: string;
  festival: string;
  note: string;
}

/** The problems of an event before it is sent (FR-14.1, FR-15.3); the server checks again. */
export function eventProblems(
  draft: EventDraft,
  hasFilm: boolean,
  now = Date.now(),
): EventProblems {
  const problems: EventProblems = {};
  if (!hasFilm) problems.film = 'Choose a film.';
  const start = fromLocalInput(draft.starts);
  if (!start) problems.start = 'Pick a date and time.';
  else if (new Date(start).getTime() <= now) problems.start = 'Pick a time in the future.';
  else if (new Date(start).getTime() > horizon(EVENT_DAYS, new Date(now)).getTime() + 86_400_000) {
    problems.start = 'Pick a date within the next year.';
  }
  if (!draft.venueName.trim()) problems.venueName = 'Enter the venue name.';
  if (!draft.venueAddress.trim()) problems.venueAddress = 'Enter the venue address.';
  if (!isSecureLink(draft.ticket)) problems.ticket = 'Use a secure https:// link';
  if (!isSecureLink(draft.festival)) problems.festival = 'Use a secure https:// link';
  return problems;
}

/** Where a server refusal of an event form shows (the field it is about, else the form). */
export function serverProblem(failure: unknown, draft: EventDraft): EventProblems {
  const problem = formProblem(messageOf(failure));
  if (problem.field === 'start') return { start: problem.text };
  if (problem.field === 'link') {
    return draft.ticket.trim() ? { ticket: problem.text } : { festival: problem.text };
  }
  return { form: problem.text };
}

const ACTIVE: Night['state'][] = ['voting', 'awaiting_pick', 'scheduled', 'live'];
const time = (iso: string) => new Date(iso).getTime();

/** Open nights first, the soonest first; ended and cancelled after them, the latest first. */
export function sortNights(nights: Night[]): Night[] {
  const open = nights.filter((night) => ACTIVE.includes(night.state));
  const closed = nights.filter((night) => !ACTIVE.includes(night.state));
  return [
    ...open.sort((a, b) => time(a.starts_at) - time(b.starts_at)),
    ...closed.sort((a, b) => time(b.starts_at) - time(a.starts_at)),
  ];
}

/** Upcoming events first, the soonest first; past and cancelled after them. */
export function sortEvents(events: FilmEvent[], now = Date.now()): FilmEvent[] {
  const open = events.filter((event) => !event.cancelled && !isPast(event, now));
  const closed = events.filter((event) => event.cancelled || isPast(event, now));
  return [
    ...open.sort((a, b) => time(a.starts_at) - time(b.starts_at)),
    ...closed.sort((a, b) => time(b.starts_at) - time(a.starts_at)),
  ];
}

const COUNTRIES = new Intl.DisplayNames(['en'], { type: 'region' });

/** "Turkey" for "TR". */
export function countryName(code: string): string {
  // The design writes Turkey (UI language English), not Türkiye.
  if (code.toUpperCase() === 'TR') return 'Turkey';
  try {
    return COUNTRIES.of(code) ?? code;
  } catch {
    return code;
  }
}
