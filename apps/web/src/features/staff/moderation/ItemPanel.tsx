import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useRef } from 'react';
import { Link } from 'react-router';
import { paths as appPaths } from '../../../app/paths.ts';
import { Button, Icon, SensitiveVeil, UserLink } from '../../../design/index.ts';
import type { Load } from '../load.ts';
import {
  age,
  authorUsername,
  contextTitle,
  counts,
  KIND_LABELS,
  placeOf,
  profileParts,
  type QueueItem,
  veilReason,
  when,
} from '../moderationData.ts';
import { BlockedButton, LoadingRows, StateBox } from '../parts.tsx';
import { panelClasses } from '../panelClasses.ts';
import { staffPaths } from '../staffPaths.ts';
import { AuthorCard } from './AuthorCard.tsx';
import { ItemContext } from './ItemContext.tsx';
import { KindLabel, ReasonTag, TargetLink } from './targets.tsx';

export type Detail = Schemas['QueueItemDetail'];

/** The 44 px buttons at the foot of the panel. */
const ACT = 'h-11! px-3.5!';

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
  gone,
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
  /** That moderator removed it: its links would open nothing. */
  gone: boolean;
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
  // The API hides removed content, and what a suspended author wrote, from staff too: a link to
  // it would only open "Nothing here" (WST-018).
  const hiddenFromStaff =
    gone ||
    (!!ready?.author?.suspended_now && ['user', 'review', 'list'].includes(item.target.kind));
  const profile = profileParts(item);
  const links = (
    <div className="flex flex-wrap gap-x-4 gap-y-1">
      {!hiddenFromStaff && <TargetLink item={linked} />}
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
  // The notice stands under the item, maybe out of sight: the focus brings it into view.
  const notice = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (closed !== null) notice.current?.focus();
  }, [closed]);
  useEffect(() => {
    if (focusAtFirst.current) heading.current?.focus();
  }, []);

  return (
    <aside
      data-testid="W-MOD-01.panel"
      aria-label={`${KIND_LABELS[item.target.kind]} by @${item.author_name}`}
      className={panelClasses(!narrow)}
    >
      {narrow && (
        <Button variant="ghost" size="s" icon="arrow_back" onClick={onClose} className="self-start">
          Back to the queue
        </Button>
      )}
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-1">
          <p className="type-mono-s text-text-secondary">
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
            <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
              <KindLabel kind={item.target.kind} />
              {placeOf(item) && (
                <span className="type-label-m font-regular text-text-tertiary">
                  {placeOf(item)}
                </span>
              )}
            </span>
            <span className="type-mono-s text-text-tertiary">Staff view</span>
          </div>
          <div className="type-body-l whitespace-pre-line [overflow-wrap:anywhere] text-text-primary">
            {veil ? (
              <SensitiveVeil key={item.id} reason={veil.replace(/^\w/, (c) => c.toUpperCase())}>
                {profile ? <Profile {...profile} /> : item.text}
              </SensitiveVeil>
            ) : profile ? (
              <Profile {...profile} />
            ) : (
              item.text
            )}
          </div>
          {links}
        </section>
      )}

      <section className={SECTION}>
        <h3 className="type-mono-s text-text-secondary">Author</h3>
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

      <section className={SECTION}>
        <div className="flex items-center justify-between gap-2">
          <h3 className="type-mono-s text-text-secondary">Reports and flags</h3>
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
        <div className="flex flex-col items-start gap-3">
          <div className="w-full">
            <StateBox
              ref={notice}
              tone="info"
              title="Already closed by another moderator"
              testId="W-MOD-01.already-closed"
            >
              {closed}
            </StateBox>
          </div>
          {hasNext && (
            <Button
              variant="secondary"
              testId="W-MOD-01.next-item"
              className={ACT}
              onClick={onNext}
            >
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
          <div className="flex flex-wrap items-start gap-2">
            <Button
              variant="secondary"
              testId="W-MOD-01.dismiss"
              aria-disabled={guards.own || undefined}
              className={ACT}
              onClick={() => !guards.own && onDismiss()}
            >
              Dismiss <Kbd>D</Kbd>
            </Button>
            <Button
              variant="destructive"
              testId="W-MOD-01.remove"
              aria-disabled={guards.own || undefined}
              className={ACT}
              onClick={() => !guards.own && onRemove()}
            >
              Remove <Kbd>R</Kbd>
            </Button>
            {guards.suspend && !guards.own ? (
              <BlockedButton
                testId="W-MOD-01.suspend-author"
                reason={guards.suspend}
                className={ACT}
              >
                Suspend author <Kbd>S</Kbd>
              </BlockedButton>
            ) : (
              <Button
                variant="destructive"
                testId="W-MOD-01.suspend-author"
                aria-disabled={guards.own || undefined}
                className={ACT}
                onClick={() => !guards.own && onSuspend()}
              >
                Suspend author <Kbd>S</Kbd>
              </Button>
            )}
          </div>
        </div>
      )}
    </aside>
  );
}

const SECTION = 'flex flex-col gap-2 border-t border-surface-3 pt-3';

/** A reported profile: what the person wrote, not the stored field names (WST-063). */
function Profile({ name, bio, photo }: NonNullable<ReturnType<typeof profileParts>>) {
  return (
    <span className="flex flex-col gap-2">
      {bio ?? <span className="text-text-tertiary">No bio</span>}
      <span className="type-body-m text-text-secondary">
        {name ? `Display name: ${name}` : 'No display name'} · {photo ? 'has a photo' : 'no photo'}
      </span>
    </span>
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
          {flag.matches.map((match) => (
            <p
              key={`${match.list ?? ''}-${match.entry}`}
              data-testid="W-MOD-01.flag-match"
              className="pl-7 type-body-m [overflow-wrap:anywhere] text-text-secondary"
            >
              {matchLine(match)}
            </p>
          ))}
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

type FlagMatch = Detail['flags'][number]['matches'][number];

const LIST_NAMES: Record<NonNullable<FlagMatch['list']>, string> = {
  en: 'English list',
  tr: 'Turkish list',
};

/** `English list · matched “i***t” (whole word) · Flag` (W-MOD-01.item-open, #467). */
function matchLine(match: FlagMatch): string {
  const how = match.how === 'phrase' ? 'phrase' : 'whole word';
  const action = match.action === 'block' ? 'Block' : 'Flag';
  const parts = [`matched “${maskEntry(match.entry)}” (${how})`, action];
  if (match.list) parts.unshift(LIST_NAMES[match.list]);
  return parts.join(' · ');
}

/** Each word keeps its first and last letter, the rest are stars, as the frame shows. */
function maskEntry(entry: string): string {
  return entry
    .split(' ')
    .map((word) => {
      const letters = Array.from(word);
      if (letters.length <= 2) return `${letters[0] ?? ''}${'*'.repeat(letters.length - 1)}`;
      return `${letters[0]}${'*'.repeat(letters.length - 2)}${letters[letters.length - 1]}`;
    })
    .join(' ');
}
