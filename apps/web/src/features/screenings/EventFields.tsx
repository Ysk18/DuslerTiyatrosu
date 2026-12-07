import { useId } from 'react';
import { timeZone } from './format.ts';
import type { EventDraft } from './eventDraft.ts';
import { fieldStyle } from './ui.ts';

/** The date, venue, links and note fields shared by `W-EVENT-01` and the change form. */
export function EventFields({
  draft,
  onChange,
  testId,
}: {
  draft: EventDraft;
  onChange: (next: EventDraft) => void;
  testId: string;
}) {
  const ids = {
    startsAt: useId(),
    venueName: useId(),
    venueAddress: useId(),
    festivalUrl: useId(),
    ticketUrl: useId(),
    note: useId(),
  };
  const field = (
    key: keyof EventDraft,
    label: string,
    options: { type?: string; maxLength?: number; element: string },
  ) => (
    <>
      <label htmlFor={ids[key]} className="text-sm text-neutral-300">
        {label}
      </label>
      {key === 'note' ? (
        <textarea
          id={ids[key]}
          className={fieldStyle}
          rows={3}
          maxLength={options.maxLength}
          value={draft[key]}
          data-testid={`${testId}.${options.element}`}
          onChange={(event) => onChange({ ...draft, [key]: event.target.value })}
        />
      ) : (
        <input
          id={ids[key]}
          type={options.type ?? 'text'}
          className={fieldStyle}
          maxLength={options.maxLength}
          value={draft[key]}
          data-testid={`${testId}.${options.element}`}
          onChange={(event) => onChange({ ...draft, [key]: event.target.value })}
        />
      )}
    </>
  );
  return (
    <>
      {field('startsAt', 'Date and time', { type: 'datetime-local', element: 'starts' })}
      <p className="text-xs text-neutral-400">{`Your time zone: ${timeZone()}`}</p>
      {field('venueName', 'Venue name', { maxLength: 100, element: 'venue-name' })}
      {field('venueAddress', 'Venue address', { maxLength: 200, element: 'venue-address' })}
      {field('festivalUrl', 'Festival link (optional)', { type: 'url', element: 'festival-url' })}
      {field('ticketUrl', 'Ticket link (optional)', { type: 'url', element: 'ticket-url' })}
      {field('note', 'Note (optional)', { maxLength: 500, element: 'note' })}
    </>
  );
}
