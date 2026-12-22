import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useLive } from '../../api/live.ts';
import { useCurrentUser, useSession } from '../../api/session.ts';

export type Night = Schemas['MovieNight'];
export type FilmEvent = Schemas['FilmEvent'];
export type Candidate = Schemas['Candidate'];
export type ScreeningFilm = Schemas['ScreeningFilm'];
export type ScreeningUser = Schemas['ScreeningUser'];
export type Room = Schemas['RoomDetails'];

/** The most candidates a night holds (C2, FR-13.4). */
export const MAX_CANDIDATES = 10;
/** The furthest a Movie Night may start, and a Film Event (decision 37). */
export const NIGHT_DAYS = 180;
export const EVENT_DAYS = 365;
/** Server limits of the texts (crates/screenings/src/domain.rs). */
export const TITLE_MAX = 80;
export const VENUE_NAME_MAX = 100;
export const VENUE_ADDRESS_MAX = 200;
export const NOTE_MAX = 500;
/** The optional note of a cancel (BG-SCR-06). */
export const CANCEL_NOTE_MAX = 200;

export const nightPath = (id: string) => `/api/movie-nights/${encodeURIComponent(id)}`;
export const eventPath = (id: string) => `/api/film-events/${encodeURIComponent(id)}`;
export const roomPath = (id: string) => `/api/rooms/${encodeURIComponent(id)}`;

/** What a page shows while it loads: a `404` is `missing` (hidden or gone: C-NOT-FOUND). */
export type Load<T> =
  { kind: 'loading' } | { kind: 'ready'; data: T } | { kind: 'missing' } | { kind: 'failed' };

/**
 * Reads `path` (nothing while it is `null`) and reloads it on request; the answer is kept with
 * its request, so a new path shows `loading` until its own answer. `set` shows an answer the
 * page already has (the night a PATCH returned). A reload keeps the shown data until it lands.
 */
export function useLoad<T>(path: string | null) {
  const [state, setState] = useState<{ path: string | null; load: Load<T> }>({
    path,
    load: { kind: 'loading' },
  });
  const [version, setVersion] = useState(0);
  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ path, load: { kind: 'ready', data } }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        const load: Load<T> =
          error instanceof ApiError && error.status === 404
            ? { kind: 'missing' }
            : { kind: 'failed' };
        setState((current) =>
          // A failed reload keeps what is shown; only a hidden thing goes away.
          current.path === path && current.load.kind === 'ready' && load.kind === 'failed'
            ? current
            : { path, load },
        );
      });
    return () => controller.abort();
  }, [path, version]);
  const reload = useCallback(() => setVersion((v) => v + 1), []);
  const set = useCallback((data: T) => setState({ path, load: { kind: 'ready', data } }), [path]);
  const load: Load<T> = state.path === path ? state.load : { kind: 'loading' };
  return [load, reload, set] as const;
}

/**
 * Reloads a night or event when its room says it changed (`screenings.night_updated` /
 * `screenings.event_updated` with `{ id }`, design J3), and when the live connection (re)opens,
 * since a frame may have been missed while it was closed.
 */
export function useLiveReload(
  type: 'screenings.night_updated' | 'screenings.event_updated',
  id: string | null,
  reload: () => void,
) {
  const latest = useRef(reload);
  useEffect(() => {
    latest.current = reload;
  }, [reload]);
  useLive({
    frame: (frame) => {
      if (id !== null && frame.type === type && idOf(frame.data) === id) latest.current();
    },
    resync: () => latest.current(),
  });
}

function idOf(data: unknown): unknown {
  return typeof data === 'object' && data !== null && 'id' in data ? data.id : undefined;
}

/** The current time, refreshed every `everyMs`: "has started", "Voting has closed" read it. */
export function useNow(everyMs = 30_000): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), everyMs);
    return () => clearInterval(timer);
  }, [everyMs]);
  return now;
}

/** The signed-in user's name, or `null` (a guest, or the session is still starting). */
export function useMe(): string | null {
  const session = useSession();
  const me = useCurrentUser();
  return session.status === 'authenticated' ? (me?.username ?? null) : null;
}

/** The viewer's country for "Where to watch" (FR-05.10): the account's, Turkey otherwise. */
export function useCountry(): string {
  return useCurrentUser()?.country ?? 'TR';
}

/** The message of a failed call: the server's own sentence, or a general one. */
export function messageOf(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.code === 'rate_limited') return 'Too many changes. Try again in a minute.';
    if (error.code === 'network') return "Couldn't reach Solaris. Check your connection.";
    if (error.status >= 500) return 'Something went wrong. Try again.';
    return error.message;
  }
  return 'Something went wrong. Try again.';
}

/** The `Date.now()` time a `429` lets the user try again, for a rate-limited button. */
export function retryAt(error: unknown): number | null {
  return error instanceof ApiError && error.status === 429
    ? Date.now() + (error.retryAfterSeconds ?? 60) * 1000
    : null;
}

/** Whether the night's vote is still open for votes, joins and new candidates. */
export function votingOpen(night: Night, now = Date.now()): boolean {
  return night.state === 'voting' && new Date(night.voting_deadline).getTime() > now;
}

/** Whether a Film Event has started (E6: upcoming, started and past come from the date). */
export function hasStarted(event: FilmEvent, now = Date.now()): boolean {
  return new Date(event.starts_at).getTime() <= now;
}

/** A Film Event is past once its day has ended in the viewer's time zone. */
export function isPast(event: FilmEvent, now = Date.now()): boolean {
  const start = new Date(event.starts_at);
  const endOfDay = new Date(start.getFullYear(), start.getMonth(), start.getDate() + 1);
  return now >= endOfDay.getTime();
}

/** "Wim Wenders", "Joel Coen, Ethan Coen"; `null` until catalog stored the film's details. */
export function directorNames(film: ScreeningFilm): string | null {
  return film.directors.map((director) => director.name).join(', ') || null;
}

/**
 * How the winner won, in the words of W-NIGHT-05 and the W-NIGHT-01 card (BG-SCR-04): the stored
 * yes count for `votes` and `tie_break`, "picked" for a pick (never "the votes are in"); `null`
 * while the server does not say (no winner yet, or the contract placeholder).
 */
export function winnerWords(night: Night): { result: string; card: string } | null {
  if (night.decision === 'pick') {
    return { result: 'Picked after nobody said yes', card: 'picked, nobody said yes' };
  }
  if (night.decision && night.winner_yes !== null && night.winner_yes !== undefined) {
    return {
      result: `${night.winner_yes} of ${night.participant_count} said yes`,
      card: `${night.winner_yes} yes ${night.winner_yes === 1 ? 'vote' : 'votes'}`,
    };
  }
  return null;
}

/** The cancel body: `{}` without a note, `{ note }` trimmed otherwise (decision 10). */
export function cancelBody(note: string): Schemas['CancelInput'] {
  const trimmed = note.trim();
  return trimmed ? { note: trimmed } : {};
}

/** A night's name: its title, or "Movie Night" (an untitled night). */
export function nightName(night: Night): string {
  return night.title?.trim() || 'Movie Night';
}

/**
 * Who cancelled a night or event, as the server names them (BG-SCR-06): the canceller, their
 * stored name after they deleted their account, or for `creator` the creator; `null` for a room
 * moderator the server hides from me (blocked, suspended) or one cancelled before names were kept.
 */
export function cancellerName(item: Night | FilmEvent): string | null {
  return (
    item.cancelled_by?.username ??
    item.cancelled_by_name ??
    (item.cancelled === 'creator' ? (item.created_by?.username ?? item.created_by_name) : null)
  );
}

/** Who cancelled a night, in the card's words ("Cancelled by Deniz", FR-13.10). */
export function nightCancelText(night: Night): string {
  switch (night.cancelled) {
    case 'creator':
    case 'room_moderator': {
      const name = cancellerName(night);
      return name ? `Cancelled by ${name}` : 'Cancelled by a room moderator';
    }
    case 'no_participants':
      return 'Cancelled: everyone left';
    case 'no_film':
      return 'Cancelled: no film was picked in time';
    case 'room_closed':
      return 'Cancelled: the room was closed';
    case 'moderation':
      return 'Removed by a moderator';
    default:
      return 'Cancelled';
  }
}

/** Who cancelled an event ("Cancelled by Kadıköy Film Club"). */
export function eventCancelText(event: FilmEvent): string {
  switch (event.cancelled) {
    case 'creator':
    case 'room_moderator': {
      const name = cancellerName(event);
      return name ? `Cancelled by ${name}` : 'Cancelled by a room moderator';
    }
    case 'room_closed':
      return 'Cancelled: the room was closed';
    case 'moderation':
      return 'Removed by a moderator';
    default:
      return 'Cancelled';
  }
}

/** "{name} cancelled it." for the live cancellation banner (copy.md). */
export function eventCanceller(event: FilmEvent): string {
  switch (event.cancelled) {
    case 'creator':
    case 'room_moderator':
      return cancellerName(event) ?? 'A room moderator';
    case 'moderation':
      return 'A moderator';
    default:
      return 'The room';
  }
}

/**
 * Whether the signed-in user created the night or event: only the creator may add a note when
 * cancelling (BG-SCR-06); the server refuses a room moderator's note on someone else's.
 */
export function useIsCreator(item: Night | FilmEvent): boolean {
  const me = useCurrentUser();
  return me !== null && item.created_by?.id === me.id;
}

/** "Deniz, Selin and 10 more" / "you, Deniz and 11 more" for who is going. */
export function goingNames(
  people: ScreeningUser[],
  total: number,
  me: string | null,
  meGoing: boolean,
): string {
  const others = people.filter((user) => user.username !== me).map((user) => user.username);
  const named = [...(meGoing ? ['you'] : []), ...others].slice(0, 2);
  const rest = total - named.length;
  if (named.length === 0) return '';
  if (rest <= 0) return named.join(' and ');
  return `${named.join(', ')} and ${rest} more`;
}

/** The voting-stage address of a night (`?vote`): the Vote buttons open it. */
export const votePath = (nightPagePath: string) => `${nightPagePath}?vote=1`;

/** The candidate source line: "Picked for this group" / "Added by @deniz". */
export function sourceOf(candidate: Candidate): { text: string; username: string | null } {
  if (candidate.source === 'suggested') return { text: 'Picked for this group', username: null };
  if (candidate.added_by) return { text: 'Added by', username: candidate.added_by.username };
  if (candidate.added_by_name)
    return { text: `Added by ${candidate.added_by_name}`, username: null };
  return { text: 'Added by a participant', username: null };
}

/**
 * The field a server refusal of a night or event form belongs to, and the words the design
 * gives it (copy.md NIGHT / EVENT); anything else stays a form-level message.
 */
export function formProblem(message: string): {
  field: 'start' | 'deadline' | 'link' | 'form';
  text: string;
} {
  if (/at most 180 days/.test(message)) {
    return { field: 'start', text: 'Pick a start within the next 180 days.' };
  }
  if (/at most 365 days/.test(message)) {
    return { field: 'start', text: 'Pick a date within the next year.' };
  }
  if (/deadline must be before/.test(message)) {
    return { field: 'deadline', text: 'Voting has to close before the night starts.' };
  }
  if (/deadline must be in the future/.test(message)) {
    return { field: 'deadline', text: 'Pick a time in the future.' };
  }
  if (/must be in the future/.test(message)) {
    return { field: 'start', text: 'Pick a time in the future.' };
  }
  if (/blocked site/.test(message)) return { field: 'link', text: 'This site is blocked' };
  if (/https/.test(message)) return { field: 'link', text: 'Use a secure https:// link' };
  return { field: 'form', text: message };
}

/** The room a page belongs to, and the line that names it ("In Slow Cinema Club", "With deniz"). */
export interface RoomContext {
  room: Room;
  /** "In Slow Cinema Club", or "With deniz" in a private conversation. */
  label: string;
  /** A private conversation: only Movie Nights, for the two of them (decision 3). */
  direct: boolean;
  /** The other person of a private conversation, once known. */
  other: string | null;
}

/**
 * Reads the room (`404` = not a member or gone: the page is not found, UI-144) and, for a
 * private conversation, who the other person is: the room's `other` (BG-CHAT-06), or the
 * members while the server leaves it out.
 */
export function useRoomContext(roomId: string | null): [Load<RoomContext>, () => void] {
  const [room, reload] = useLoad<Room>(roomId === null ? null : roomPath(roomId));
  const me = useMe();
  const direct = room.kind === 'ready' && room.data.kind === 'direct';
  const named = room.kind === 'ready' ? (room.data.other?.username ?? null) : null;
  const [members] = useLoad<Schemas['MemberView'][]>(
    direct && named === null && roomId !== null ? `${roomPath(roomId)}/members` : null,
  );
  if (room.kind !== 'ready') return [room, reload];
  const other =
    named ??
    (members.kind === 'ready'
      ? (members.data.find((member) => member.user.username !== me)?.user.username ?? null)
      : null);
  const label = direct
    ? other
      ? `With ${other}`
      : 'Private conversation'
    : `In ${room.data.name ?? 'the room'}`;
  return [{ kind: 'ready', data: { room: room.data, label, direct, other } }, reload];
}
