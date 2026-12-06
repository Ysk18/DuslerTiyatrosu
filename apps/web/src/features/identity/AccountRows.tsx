import type { ReactNode } from 'react';

/** A titled group of rows on the Settings pages (W-ACCOUNT-01). */
export function Group({
  testId,
  title,
  children,
}: {
  testId?: string;
  title: string;
  children: ReactNode;
}) {
  return (
    <section data-testid={testId} className="flex flex-col gap-2">
      <h2 className="font-mono text-xs tracking-widest text-neutral-400">{title}</h2>
      <ul className="divide-y divide-neutral-950 overflow-hidden rounded-2xl bg-neutral-900">
        {children}
      </ul>
    </section>
  );
}

/** One row of a `Group`: a label, a value, an action button and a line of help. */
export function Row({
  testId,
  label,
  value,
  help,
  action,
  danger = false,
}: {
  testId?: string;
  label: string;
  value?: ReactNode;
  help?: ReactNode;
  action?: ReactNode;
  danger?: boolean;
}) {
  return (
    <li data-testid={testId} className="flex flex-col gap-2 px-4 py-3">
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex min-w-0 flex-1 flex-col">
          <span className={`font-medium ${danger ? 'text-orange-300' : ''}`}>{label}</span>
          {value && <span className="text-sm text-neutral-400">{value}</span>}
        </div>
        {action}
      </div>
      {help && <p className="text-xs text-neutral-400">{help}</p>}
    </li>
  );
}
