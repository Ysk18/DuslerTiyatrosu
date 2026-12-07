/** The editable texts of a Film Event, as the create and change forms hold them. */
export interface EventDraft {
  startsAt: string;
  venueName: string;
  venueAddress: string;
  festivalUrl: string;
  ticketUrl: string;
  note: string;
}

/** Checks a draft before sending; `null` when it may be sent. */
export function draftProblem(
  draft: EventDraft,
  isSecure: (link: string) => boolean,
): string | null {
  if (!draft.startsAt) return 'Pick a time in the future.';
  if (new Date(draft.startsAt).getTime() <= Date.now()) return 'Pick a time in the future.';
  if (!draft.venueName.trim()) return 'Enter the venue name.';
  if (!draft.venueAddress.trim()) return 'Enter the venue address.';
  if (!isSecure(draft.festivalUrl) || !isSecure(draft.ticketUrl)) {
    return 'Use a secure https:// link';
  }
  return null;
}

/** An optional text as the API takes it: trimmed, `null` when empty. */
export const optional = (value: string) => value.trim() || null;
