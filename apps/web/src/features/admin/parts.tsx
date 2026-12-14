import type { ReactNode } from 'react';
import type { UserRole } from './data.ts';
import { ROLE_LABELS } from './data.ts';

/** Status is always a badge with text, never colour alone (design "Projection booth"). */
const BADGE: Record<string, string> = {
  user: 'border border-neutral-700 text-neutral-300',
  moderator: 'border border-amber-800 bg-amber-950 text-amber-300',
  admin: 'border border-rose-900 bg-rose-950 text-rose-300',
  verified: 'border border-sky-900 bg-sky-950 text-sky-200',
  'not-verified': 'text-neutral-400',
  active: 'text-emerald-400',
  suspended: 'border border-orange-900 bg-orange-950 text-orange-300',
};

export function Badge({ kind, children }: { kind: keyof typeof BADGE; children: ReactNode }) {
  return (
    <span
      className={`inline-flex h-6 items-center rounded-md px-2 text-xs font-semibold whitespace-nowrap ${BADGE[kind]}`}
    >
      {children}
    </span>
  );
}

export const RoleBadge = ({ role }: { role: UserRole }) => (
  <Badge kind={role}>{ROLE_LABELS[role]}</Badge>
);

/** The blue tick next to a name. */
export const Tick = () => (
  <span role="img" aria-label="Verified" className="text-sky-400">
    ✔
  </span>
);

/** A page title in the display face (the only place it is used in the staff area). */
export function PageTitle({ children, actions }: { children: ReactNode; actions?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-end gap-3">
      <h1 className="flex-1 text-3xl font-extrabold uppercase">{children}</h1>
      {actions}
    </div>
  );
}

/** One message for a whole page that failed to load, with Reload; no technical detail. */
export function LoadError({
  testId,
  title,
  onReload,
}: {
  testId: string;
  title: string;
  onReload: () => void;
}) {
  return (
    <div
      role="alert"
      data-testid={testId}
      className="flex items-center gap-4 rounded-xl border border-neutral-700 bg-neutral-900 p-7"
    >
      <span className="flex flex-1 flex-col gap-1">
        <span className="font-semibold">{title}</span>
        <span className="text-sm text-neutral-300">
          Nothing has changed. Try again in a moment.
        </span>
      </span>
      <button type="button" onClick={onReload} className={smallButton}>
        Reload
      </button>
    </div>
  );
}

export const smallButton =
  'inline-flex h-10 items-center justify-center gap-2 rounded-lg border border-neutral-700 bg-neutral-900 px-3 text-sm font-semibold hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400 disabled:cursor-not-allowed disabled:text-neutral-500';

export const selectStyle =
  'h-10 rounded-lg border border-neutral-600 bg-neutral-950 px-2 text-sm font-semibold focus-visible:outline-2 focus-visible:outline-rose-400';
