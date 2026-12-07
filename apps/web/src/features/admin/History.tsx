import type { ReactNode } from 'react';
import {
  deciderLine,
  formatDateTime,
  formatDay,
  formatLongDay,
  ROLE_LABELS,
  type HistoryEntry,
} from './data.ts';
import { smallButton } from './parts.tsx';
import { accountTypeLabel } from '../identity/verification.ts';

/** What an entry says (W-ADMIN-03 history). */
function describe(entry: HistoryEntry): { title: string; by: string; icon: string } {
  switch (entry.kind) {
    case 'role_changed':
      return {
        title: `Role changed: ${entry.old_role ? ROLE_LABELS[entry.old_role] : '?'} → ${
          entry.new_role ? ROLE_LABELS[entry.new_role] : '?'
        }`,
        // A role change without a decider is the operator's `grant_admin` (FR-04.9).
        by: entry.by ? deciderLine(entry.by) : 'by the server operator',
        icon: '⇅',
      };
    case 'suspended':
      return {
        title: entry.ends_at
          ? `Suspended until ${formatLongDay(entry.ends_at)}`
          : 'Suspended until lifted',
        by: deciderLine(entry.by, entry.origin),
        icon: '⊘',
      };
    case 'suspension_lifted':
      return { title: 'Suspension lifted', by: deciderLine(entry.by), icon: '⊙' };
    case 'verification_approved':
      return {
        title: `Verified as ${entry.account_type ? accountTypeLabel(entry.account_type).toLowerCase() : 'an account'}`,
        by: deciderLine(entry.by),
        icon: '✔',
      };
    case 'verification_rejected':
      return { title: 'Verification application rejected', by: deciderLine(entry.by), icon: '✕' };
    case 'verification_revoked':
      return { title: 'Blue tick revoked', by: deciderLine(entry.by), icon: '⊘' };
  }
}

/**
 * The user's history (FR-04.5): every role change, suspension, lift and verification decision with
 * who, when and why,
 * newest first; "Account created" closes it once the oldest page is shown.
 */
export default function History({
  entries,
  registeredAt,
  complete,
  loadingMore,
  moreFailed,
  onMore,
}: {
  entries: HistoryEntry[];
  registeredAt: string;
  complete: boolean;
  loadingMore: boolean;
  moreFailed: boolean;
  onMore: () => void;
}) {
  return (
    <section
      aria-labelledby="admin-history"
      data-testid="W-ADMIN-03.history"
      className="flex flex-col gap-3"
    >
      <div className="flex items-baseline gap-2">
        <h2 id="admin-history" className="font-bold">
          History
        </h2>
        <span className="font-mono text-[11px] text-neutral-400">
          NEWEST FIRST · ALL STAFF ACTIONS
        </span>
      </div>
      <ol className="flex flex-col">
        {entries.map((entry, index) => {
          const { title, by, icon } = describe(entry);
          return (
            <Item
              key={`${entry.at}-${entry.kind}-${index}`}
              testId={`W-ADMIN-03.history.${entry.kind.replaceAll('_', '-')}`}
              date={formatDateTime(entry.at)}
              icon={icon}
            >
              <span className="text-sm font-semibold">{title}</span>
              {by && <span className="text-sm text-neutral-300">{by}</span>}
              {entry.reason && (
                <span className="text-sm text-neutral-300">
                  <span className="text-neutral-400">Reason:</span> {entry.reason}
                </span>
              )}
            </Item>
          );
        })}
        {complete && (
          <Item testId="W-ADMIN-03.history.account-created" date={formatDay(registeredAt)} icon="+">
            <span className="text-sm font-semibold">Account created</span>
          </Item>
        )}
      </ol>
      {!complete && (
        <div className="flex items-center gap-3">
          <button type="button" onClick={onMore} disabled={loadingMore} className={smallButton}>
            Show older
          </button>
          {moreFailed && (
            <span role="alert" className="text-sm text-orange-300">
              Older entries couldn't be loaded. Try again.
            </span>
          )}
        </div>
      )}
    </section>
  );
}

/** One entry; `testId` is `W-ADMIN-03.history.<kind>` (acceptance tests, FR-04.5). */
function Item({
  testId,
  date,
  icon,
  children,
}: {
  testId: string;
  date: string;
  icon: string;
  children: ReactNode;
}) {
  return (
    <li data-testid={testId} className="grid min-h-14 grid-cols-[150px_28px_1fr] gap-x-3">
      <span className="pt-1 font-mono text-xs text-neutral-300">{date}</span>
      <span
        aria-hidden="true"
        className="grid h-7 w-7 place-items-center rounded-full border border-neutral-700 bg-neutral-900 text-xs"
      >
        {icon}
      </span>
      <span className="flex flex-col gap-0.5 pt-1 pb-3">{children}</span>
    </li>
  );
}
