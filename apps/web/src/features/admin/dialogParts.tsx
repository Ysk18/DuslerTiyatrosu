import type { ReactNode } from 'react';
import { formatDay, initials, ROLE_LABELS, type AdminUser } from './data.ts';

/** Who the dialog is about. */
export function Who({ user, withRole = false }: { user: AdminUser; withRole?: boolean }) {
  return (
    <div className="flex items-center gap-3 rounded-lg bg-neutral-800 px-3 py-2">
      <span
        aria-hidden="true"
        className="grid h-8 w-8 place-items-center rounded-full bg-sky-800 text-xs font-bold"
      >
        {initials(user.username)}
      </span>
      <span className="flex flex-col leading-tight">
        <span className="text-sm font-semibold">@{user.username}</span>
        <span className="text-xs text-neutral-400">
          {withRole ? `${ROLE_LABELS[user.role]} · ` : ''}registered {formatDay(user.registered_at)}
        </span>
      </span>
    </div>
  );
}

/** A labelled box of facts ("What happens", "Current suspension"). */
export function Facts({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5 rounded-lg bg-neutral-800 px-3 py-3 text-sm">
      <span className="font-mono text-[10px] tracking-widest text-neutral-400">{title}</span>
      {children}
    </div>
  );
}

export function ActionError({ testId, children }: { testId: string; children: ReactNode }) {
  return (
    <p
      role="alert"
      data-testid={testId}
      className="rounded-lg border border-orange-400 px-3 py-2 text-sm"
    >
      {children}
    </p>
  );
}
