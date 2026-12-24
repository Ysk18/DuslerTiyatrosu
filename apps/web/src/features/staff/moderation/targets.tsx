import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { cx, Icon } from '../../../design/index.ts';
import {
  authorUsername,
  type ContentKind,
  type FilterReason,
  filterLabel,
  KIND_ICONS,
  KIND_LABELS,
  KIND_NOUNS,
  type QueueItem,
  type ReportReason,
  reportLabel,
  targetPath,
} from '../moderationData.ts';

/** "Open the list ↗": the content in Solaris, in a new tab (the queue stays as it is). */
export function TargetLink({
  item,
  children,
  className,
  tabIndex,
  iconOnly = false,
}: {
  item: Pick<QueueItem, 'target' | 'author_name' | 'author_username' | 'room' | 'diary_entry_id'>;
  children?: ReactNode;
  className?: string;
  tabIndex?: number;
  /** Only the arrow, named by its label (a row of the queue). */
  iconOnly?: boolean;
}) {
  const to = targetPath(item);
  const label = linkLabel(item);
  if (!to) return null;
  return (
    <Link
      to={to}
      target="_blank"
      rel="noopener"
      tabIndex={tabIndex}
      aria-label={label}
      title={label}
      onClick={(event) => event.stopPropagation()}
      className={cx(
        'inline-flex shrink-0 items-center gap-1 type-label-m text-accent-text underline-offset-4 hover:underline pointer-coarse:min-h-11',
        iconOnly && 'pointer-coarse:min-w-11 pointer-coarse:justify-center',
        className,
      )}
    >
      {!iconOnly && (children ?? label)}
      <Icon name="open_in_new" size={iconOnly ? 16 : 14} />
    </Link>
  );
}

/** "Open the list", "Open the room" (a message's room), "Open the diary entry of @ece". */
function linkLabel(
  item: Pick<QueueItem, 'target' | 'author_name' | 'author_username' | 'diary_entry_id'>,
): string {
  const username = authorUsername(item);
  switch (item.target.kind) {
    case 'review':
      return item.diary_entry_id
        ? `Open the diary entry of @${username}`
        : `Open the diary of @${username}`;
    case 'message':
      return 'Open the room';
    default:
      return `Open the ${KIND_NOUNS[item.target.kind]}`;
  }
}

/** The kind of an item with its icon: "Movie Night". */
export function KindLabel({ kind }: { kind: ContentKind }) {
  return (
    <span className="inline-flex shrink-0 items-center gap-1.5 type-mono-s text-text-secondary">
      <Icon name={KIND_ICONS[kind]} size={16} />
      {KIND_LABELS[kind]}
    </span>
  );
}

/** A report reason (flag, neutral) or a filter reason (filter, amber). */
export function ReasonTag({
  reason,
  source,
}: {
  reason: ReportReason | FilterReason;
  source: 'report' | 'filter';
}) {
  return (
    <span
      className={cx(
        'inline-flex h-6 shrink-0 items-center gap-1 rounded-xs border px-2 type-label-m whitespace-nowrap',
        source === 'report'
          ? 'border-outline-subtle text-text-primary'
          : 'border-warning-text/30 bg-warning-container text-warning-text',
      )}
    >
      <Icon name={source === 'report' ? 'flag' : 'filter_alt'} size={14} />
      {source === 'report'
        ? reportLabel(reason as ReportReason)
        : filterLabel(reason as FilterReason)}
    </span>
  );
}
