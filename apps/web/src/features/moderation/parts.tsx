import { useState } from 'react';
import {
  buttonStyles,
  filterLabel,
  reportLabel,
  type FilterReason,
  type Load,
  type ReportReason,
} from './data.ts';

/**
 * The content's text as it was reported. Offensive text and spoilers are veiled until a
 * moderator reveals them on purpose (C-SENSITIVE-VEIL). Shown as plain text: links never become
 * clickable.
 */
export function Veil({ text, reason }: { text: string; reason: string | null }) {
  const [shown, setShown] = useState(false);
  if (reason === null || shown) {
    return <p className="break-words whitespace-pre-wrap text-neutral-100">{text}</p>;
  }
  return (
    <p className="flex flex-wrap items-center gap-2 text-neutral-400">
      <span>Hidden: {reason}</span>
      <button type="button" className={buttonStyles.secondary} onClick={() => setShown(true)}>
        Reveal text
      </button>
    </p>
  );
}

/** Report reasons (outlined) and the filter's reasons (amber), in the order they arrived. */
export function ReasonChips({
  reports,
  filter,
}: {
  reports: ReportReason[];
  filter: FilterReason[];
}) {
  return (
    <ul aria-label="Reasons" className="flex flex-wrap gap-1">
      {reports.map((reason) => (
        <li key={`r-${reason}`} className="rounded border border-neutral-600 px-2 py-0.5 text-xs">
          {reportLabel(reason)}
        </li>
      ))}
      {filter.map((reason) => (
        <li
          key={`f-${reason}`}
          className="rounded border border-amber-700 bg-amber-950 px-2 py-0.5 text-xs text-amber-300"
        >
          {filterLabel(reason)}
        </li>
      ))}
    </ul>
  );
}

/**
 * What a staff page shows instead of its data: loading, not signed in as staff, missing, or
 * failed with Try again. `null` when the data is ready.
 */
export function LoadProblem({
  state,
  missing,
  retry,
}: {
  state: Load<unknown>;
  missing: string;
  retry: () => void;
}) {
  switch (state.kind) {
    case 'ready':
      return null;
    case 'loading':
      return <p className="py-6 text-neutral-400">Loading…</p>;
    case 'refused':
      return (
        <section className="py-6">
          <h1 className="text-2xl font-bold">
            {state.signedIn ? 'Moderators only' : 'Sign in to moderate'}
          </h1>
          <p className="mt-2 text-neutral-400">
            {state.signedIn
              ? 'This page is for Moderators and Admins.'
              : 'Sign in with a Moderator or Admin account to see this page.'}
          </p>
        </section>
      );
    case 'missing':
      return <h1 className="py-6 text-2xl font-bold">{missing}</h1>;
    case 'failed':
      return (
        <section className="py-6" role="alert">
          <p>{state.message}</p>
          <button type="button" className={`${buttonStyles.secondary} mt-2`} onClick={retry}>
            Try again
          </button>
        </section>
      );
  }
}
