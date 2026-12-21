import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useRef } from 'react';
import { Link } from 'react-router';
import { paths as appPaths } from '../../../app/paths.ts';
import { Banner, Button, cx, Icon, SensitiveVeil, UserLink } from '../../../design/index.ts';
import type { Load } from '../load.ts';
import {
  age,
  authorUsername,
  contextTitle,
  counts,
  KIND_LABELS,
  type QueueItem,
  veilReason,
  when,
} from '../moderationData.ts';
import { LoadingRows } from '../parts.tsx';
import { staffPaths } from '../staffPaths.ts';
import { AuthorCard } from './AuthorCard.tsx';
import { ItemContext } from './ItemContext.tsx';
import { KindLabel, ReasonTag, TargetLink } from './targets.tsx';

export type Detail = Schemas['QueueItemDetail'];

/** Why an action is refused here, or `null` when it is allowed. */
export interface Guards {
  /** All three: the item is about the moderator's own content. */
  own: boolean;
  /** Suspend author: the author is staff or deleted their account. */
  suspend: string | null;
}

/**
 * The right panel of W-MOD-01: the content and where it is, the author, the reports and flags
 * (staff only), and Dismiss, Remove and Suspend author with their keys. When another moderator
 * closed the item first, it says so instead.
 */
export default function ItemPanel({
  item,
  detail,
  position,
  total,
  now,
  guards,
  isAdmin,
  closed,
  hasNext,
  focusOnOpen,
  narrow,
  onClose,
  onNext,
  onDismiss,
  onRemove,
  onSuspend,
}: {
  item: QueueItem;
  /** The item's detail (reports, flags, author card, context), read by the queue page. */
  detail: Load<Detail>;
  position: number | null;
  total: number;
  now: number;
  guards: Guards;
  isAdmin: boolean;
  /** The server's sentence when another moderator closed the item first. */
  closed: string | null;
  /** Another open item is left for Next item. */
  hasNext: boolean;
  /** The heading takes the focus when the panel opens (after a decision, or on narrow screens). */
  focusOnOpen: boolean;
  narrow: boolean;
  onClose: () => void;
  onNext: () => void;
  onDismiss: () => void;
  onRemove: () => void;
  onSuspend: () => void;
}) {
  const veil = veilReason(item);
  const ready = detail.kind === 'ready' ? detail.data : null;
  const context = ready?.context ?? null;
  // The row's links, completed from the context while the row lacks them (BG-STAFF-06).
  const linked: QueueItem = {
    ...item,
    room: item.room ?? context?.room ?? null,
    diary_entry_id: item.diary_entry_id ?? context?.review?.diary_entry_id ?? null,
  };
  const links = (
    <div className="flex flex-wrap gap-x-4 gap-y-1">
      <TargetLink item={linked} />
      <Link
        to={staffPaths.contentHistory(item.target)}
        className="type-label-m text-accent-text underline-offset-4 hover:underline pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center"
      >
        Content history
      </Link>
    </div>
  );
  const own = 'This is about your own content. Another moderator decides.';
  const heading = useRef<HTMLHeadingElement>(null);
  const focusAtFirst = useRef(focusOnOpen);
  useEffect(() => {
    if (focusAtFirst.current) heading.current?.focus();
  }, []);

  return (
    <aside
      data-testid="W-MOD-01.panel"
      aria-label={`${KIND_LABELS[item.target.kind]} by @${item.author_name}`}
      className={cx(
        'flex min-w-0 flex-col gap-5 rounded-l border border-outline-subtle bg-surface-1 p-5',
        !narrow &&
          'laptop-compact:sticky laptop-compact:top-20 laptop-compact:max-h-[calc(100dvh-6rem)] laptop-compact:self-start laptop-compact:overflow-y-auto',
      )}
    >
      {narrow && (
        <Button variant="ghost" size="s" icon="arrow_back" onClick={onClose} className="self-start">
          Back to the queue
        </Button>
      )}
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-1">
          <p className="type-mono-s text-text-tertiary">
            {position !== null ? `Item ${position} of ${total} · ` : ''}open{' '}
            {age(item.opened_at, now).replace(' ago', '')}
          </p>
          <h2
            ref={heading}
            tabIndex={-1}
            className="type-title-l [overflow-wrap:anywhere] text-text-primary outline-none"
          >
            {contextTitle(item, context) ??
              `${KIND_LABELS[item.target.kind]} by @${authorUsername(item)}`}
          </h2>
        </div>
        {!narrow && (
          <Button variant="ghost" size="s" icon="close" label="Close panel" onClick={onClose} />
        )}
      </div>

      {context && (context.room || context.review) ? (
        <ItemContext item={item} context={context} veil={veil} footer={links} />
      ) : (
        <section className="flex flex-col gap-3 rounded-m border border-outline-subtle bg-surface-0 p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <KindLabel kind={item.target.kind} />
            <span className="type-mono-s text-text-tertiary">Staff view</span>
          </div>
          <div className="type-body-l whitespace-pre-line [overflow-wrap:anywhere] text-text-primary">
            {veil ? (
              <SensitiveVeil key={item.id} reason={veil.replace(/^\w/, (c) => c.toUpperCase())}>
                {item.text}
              </SensitiveVeil>
            ) : (
              item.text
            )}
          </div>
          {links}
        </section>
      )}

      <section className="flex flex-col gap-2">
        <h3 className="type-mono-s text-text-tertiary">Author</h3>
        <AuthorCard
          user={ready?.author ?? null}
          name={authorUsername(item)}
          userId={item.author_id ?? null}
          earlier
          isAdmin={isAdmin}
          historyLink
          testId="W-MOD-01.author"
        />
      </section>

      <section className="flex flex-col gap-2">
        <div className="flex items-center justify-between gap-2">
          <h3 className="type-mono-s text-text-tertiary">Reports and flags</h3>
          <span className="type-mono-s text-text-tertiary">{counts(item)} · staff only</span>
        </div>
        {detail.kind === 'loading' ? (
          <LoadingRows rows={2} />
        ) : detail.kind !== 'ready' ? (
          <p className="type-body-m text-text-secondary">
            The reports couldn't be loaded. Close the item and open it again.
          </p>
        ) : (
          <Reports detail={detail.data} />
        )}
      </section>

      {closed ? (
        <div className="flex flex-col gap-3">
          <Banner
            variant="inline"
            tone="neutral"
            title="Already closed by another moderator"
            testId="W-MOD-01.already-closed"
          >
            {closed}
          </Banner>
          {hasNext && (
            <Button variant="secondary" testId="W-MOD-01.next-item" onClick={onNext}>
              Next item <Kbd>J</Kbd>
            </Button>
          )}
        </div>
      ) : (
        <div className="flex flex-col gap-2">
          {guards.own && (
            <p data-testid="W-MOD-01.own-content" className="type-body-m text-text-secondary">
              {own}
            </p>
          )}
          <div className="flex flex-wrap gap-2">
            <Button
              variant="secondary"
              testId="W-MOD-01.dismiss"
              aria-disabled={guards.own || undefined}
              onClick={() => !guards.own && onDismiss()}
            >
              Dismiss <Kbd>D</Kbd>
            </Button>
            <Button
              variant="destructive"
              testId="W-MOD-01.remove"
              aria-disabled={guards.own || undefined}
              onClick={() => !guards.own && onRemove()}
            >
              Remove <Kbd>R</Kbd>
            </Button>
          </div>
          <Button
            variant="destructive"
            testId="W-MOD-01.suspend-author"
            disabledReason={guards.own ? null : guards.suspend}
            aria-disabled={guards.own || undefined}
            onClick={() => !guards.own && onSuspend()}
          >
            Suspend author <Kbd>S</Kbd>
          </Button>
        </div>
      )}
    </aside>
  );
}

function Kbd({ children }: { children: ReactNode }) {
  return (
    <kbd
      aria-hidden="true"
      className="ml-1 hidden h-5 min-w-5 place-items-center rounded-xs border border-current px-1 type-mono-s opacity-70 laptop-compact:inline-grid"
    >
      {children}
    </kbd>
  );
}

function Reports({ detail }: { detail: Detail }) {
  return (
    <ul className="flex flex-col divide-y divide-outline-subtle">
      {detail.reports.map((report, index) => (
        <li key={`r-${index}`} className="flex flex-col gap-1 py-3">
          <div className="flex flex-wrap items-center gap-2">
            <Icon name="flag" size={18} className="text-text-secondary" />
            {report.reporter_id ? (
              <UserLink
                username={report.reporter_name}
                className="type-label-l text-text-primary hover:underline pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center"
              >
                {report.reporter_name}
              </UserLink>
            ) : (
              <span className="type-label-l text-text-primary">{report.reporter_name}</span>
            )}
            <ReasonTag reason={report.reason} source="report" />
            <span className="type-body-m text-text-tertiary">{when(report.created_at)}</span>
          </div>
          {report.comment && (
            <p className="pl-7 type-body-m [overflow-wrap:anywhere] text-text-secondary">
              {report.comment}
            </p>
          )}
        </li>
      ))}
      {detail.flags.map((flag, index) => (
        <li key={`f-${index}`} className="flex flex-col gap-1 py-3">
          <div className="flex flex-wrap items-center gap-2">
            <Icon name="filter_alt" size={18} className="text-warning-text" />
            <span className="type-label-l text-text-primary">Content filter</span>
            {flag.reasons.map((reason) => (
              <ReasonTag key={reason} reason={reason} source="filter" />
            ))}
            <span className="type-body-m text-text-tertiary">{when(flag.created_at)}</span>
          </div>
        </li>
      ))}
      {detail.spoiler_marks.length > 0 && (
        <li data-testid="W-MOD-01.spoiler-marks" className="flex flex-col gap-2 py-3">
          <p className="type-label-l text-text-primary">Spoiler marks by room moderators</p>
          {detail.spoiler_marks.map((mark) => (
            <div key={mark.message_id} className="flex flex-col gap-0.5 pl-7">
              <p className="type-body-m text-text-secondary">
                {mark.marked_by_name} ·{' '}
                <Link
                  to={appPaths.room(mark.room_id)}
                  className="text-accent-text underline-offset-4 hover:underline"
                >
                  {mark.room_name}
                </Link>{' '}
                · {when(mark.marked_at)}
              </p>
              <div className="type-body-m [overflow-wrap:anywhere] text-text-primary">
                <SensitiveVeil reason="Spoiler">{mark.text}</SensitiveVeil>
              </div>
            </div>
          ))}
        </li>
      )}
    </ul>
  );
}
