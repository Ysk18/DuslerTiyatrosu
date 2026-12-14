import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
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

/**
 * A small confirmation for the lists and the settings (W-MOD-06, W-MOD-07, W-MOD-08): an eyebrow,
 * the question as its title, what happens, then Cancel and the action. Escape cancels; the
 * first button takes the focus.
 */
export function Confirm({
  testId,
  eyebrow,
  title,
  children,
  action,
  danger = false,
  busy = false,
  error = null,
  onConfirm,
  onCancel,
}: {
  testId: string;
  eyebrow: string;
  title: string;
  children: ReactNode;
  action: string;
  danger?: boolean;
  busy?: boolean;
  error?: string | null;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const titleId = useId();
  const cancel = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    cancel.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onCancel();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onCancel]);
  return (
    <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/70 p-4">
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        data-testid={testId}
        className="flex w-full max-w-lg flex-col gap-4 rounded-lg border border-neutral-700 bg-neutral-900 p-5"
      >
        <div>
          <p className="text-xs tracking-wide text-neutral-400 uppercase">{eyebrow}</p>
          <h2 id={titleId} className="text-xl font-bold">
            {title}
          </h2>
        </div>
        <div className="text-sm text-neutral-300">{children}</div>
        {error && (
          <p role="alert" className="text-sm text-orange-300">
            {error}
          </p>
        )}
        <div className="flex justify-end gap-2">
          <button
            ref={cancel}
            type="button"
            data-testid={`${testId}.cancel`}
            className={buttonStyles.secondary}
            onClick={onCancel}
          >
            Cancel
          </button>
          <button
            type="button"
            data-testid={`${testId}.confirm`}
            className={danger ? buttonStyles.danger : buttonStyles.primary}
            disabled={busy}
            onClick={onConfirm}
          >
            {action}
          </button>
        </div>
      </div>
    </div>
  );
}
