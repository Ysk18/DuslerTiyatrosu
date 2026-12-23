import type { Schemas } from '@solaris/api-types';
import { useEffect, useMemo, useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { useCurrentUser } from '../../../api/session.ts';
import { Button, EmptyState, NotFound, SensitiveVeil, useToast } from '../../../design/index.ts';
import { formatDateTime, formatLongDay } from '../adminData.ts';
import { useCrumbs } from '../crumbs.ts';
import { messageOf, useLoad } from '../load.ts';
import {
  type ContentKind,
  counts,
  type Decision,
  decidedBy,
  decisionReason,
  filterLabel,
  KIND_LABELS,
  KINDS,
  paths,
  reportLabel,
  veilReason,
} from '../moderationData.ts';
import { LoadingRows, StaffError, StaffPage, Timeline, type TimelineEntry } from '../parts.tsx';
import { staffPaths } from '../staffPaths.ts';
import { AuthorCard } from './AuthorCard.tsx';
import { KindLabel, TargetLink } from './targets.tsx';

type DecisionPage = Schemas['DecisionPage'];
type DecisionEntry = Schemas['DecisionEntry'];
type ItemHistory = Schemas['ItemHistory'];

const verb = (decision: Decision) => (decision.action === 'remove' ? 'removed' : 'dismissed');

/** The decision's own timeline entry. */
function decisionEntry(
  decision: Decision,
  title: TimelineEntry['title'],
  lines: TimelineEntry['lines'],
  testId: string,
): TimelineEntry {
  const suspended = decision.suspended_until;
  return {
    key: `d-${decision.id}`,
    at: formatDateTime(decision.decided_at),
    icon: suspended ? 'block' : decision.action === 'remove' ? 'delete' : 'check',
    tone: decision.action === 'remove' ? 'danger' : 'success',
    title,
    lines: [
      ...(suspended ? [`Suspended until ${formatLongDay(suspended)}`] : []),
      ...(lines ?? []),
      `by ${decidedBy(decision)}`,
      // SR-19: an Admin undid the removal.
      ...(decision.restored_at
        ? [
            `Restored by @${decision.restored_by_name ?? ''} · ${formatDateTime(decision.restored_at)}`,
          ]
        : []),
    ],
    reason: decisionReason(decision) ?? decision.details ?? undefined,
    testId,
  };
}

/** W-MOD-04: the decisions about one user's content and account, newest first (FR-15.8). */
export function UserHistoryPage() {
  const { userId = '' } = useParams();
  const me = useCurrentUser();
  const isAdmin = me?.role === 'admin';
  const [first, reload] = useLoad<DecisionPage>(paths.userHistory(userId, null));
  // The page names the user (BG-STAFF-07); an empty username is the contract placeholder.
  const user = first.kind === 'ready' && first.data.user?.username ? first.data.user : null;
  // Without it the decisions carry the author's name; with none yet an Admin can read it.
  const [account] = useLoad<Schemas['AdminUserDetail']>(
    isAdmin && first.kind !== 'loading' && !user
      ? `/api/admin/users/${encodeURIComponent(userId)}`
      : null,
  );
  const [more, setMore] = useState<DecisionPage | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const [moreFailed, setMoreFailed] = useState(false);

  const decisions =
    first.kind === 'ready' ? [...first.data.decisions, ...(more?.decisions ?? [])] : [];
  const next = more ? more.next : first.kind === 'ready' ? first.data.next : null;
  const name =
    user?.username ??
    (account.kind === 'ready' ? account.data.user.username : (decisions[0]?.author_name ?? null));
  const title = user?.display_name
    ? `${user.display_name} · @${user.username}`
    : name && `@${name}`;
  useCrumbs('Users', name ? `@${name}` : 'User history');

  if (first.kind === 'not-found') return <NotFound />;

  async function loadMore() {
    if (!next) return;
    setLoadingMore(true);
    setMoreFailed(false);
    try {
      const page = await api<DecisionPage>(paths.userHistory(userId, next));
      setMore((now) => ({
        ...page,
        decisions: [...(now?.decisions ?? []), ...page.decisions],
      }));
    } catch {
      setMoreFailed(true);
    } finally {
      setLoadingMore(false);
    }
  }

  const entries = decisions.map((entry: DecisionEntry) => {
    const title = `${KIND_LABELS[entry.target.kind]} ${verb(entry.decision)}`;
    return decisionEntry(
      entry.decision,
      <Link
        to={staffPaths.contentHistory(entry.target)}
        className="text-text-primary underline-offset-4 hover:underline"
      >
        {title}
      </Link>,
      [
        <span key="text" className="line-clamp-3">
          {entry.decision.action === 'remove' ? (
            <SensitiveVeil reason="Removed content">{entry.text}</SensitiveVeil>
          ) : (
            entry.text
          )}
        </span>,
      ],
      `W-MOD-04.decision-${entry.decision.id}`,
    );
  });

  return (
    <StaffPage
      id="W-MOD-04"
      title={title ?? 'User history'}
      busy={first.kind === 'loading'}
      subtitle="Decisions about their content and account, newest first"
    >
      {name && (
        <AuthorCard
          user={user}
          name={name}
          userId={userId}
          earlier={false}
          isAdmin={isAdmin}
          historyLink={false}
          testId="W-MOD-04.user"
        />
      )}
      {first.kind === 'failed' ? (
        <StaffError
          testId="W-MOD-04.error"
          title="This history couldn't be loaded"
          onReload={() => reload()}
        />
      ) : first.kind === 'loading' ? (
        <LoadingRows rows={3} />
      ) : entries.length === 0 ? (
        <EmptyState
          icon="history"
          title="No decisions yet"
          text="Decisions about this user's content appear here."
          testId="W-MOD-04.empty"
        />
      ) : (
        <>
          <Timeline label="Decisions" entries={entries} />
          {next && (
            <div className="flex flex-col items-start gap-2">
              <Button
                variant="secondary"
                size="s"
                testId="W-MOD-04.load-more"
                loading={loadingMore}
                loadingLabel="Loading"
                onClick={() => void loadMore()}
              >
                Load more
              </Button>
              {moreFailed && (
                <p role="alert" className="type-body-m text-danger-text">
                  Older decisions couldn't be loaded. Try again.
                </p>
              )}
            </div>
          )}
        </>
      )}
    </StaffPage>
  );
}

/** "Reported · 2 reports (Spam, Harassment)" or "Flagged by the content filter · Flagged word". */
function openedEntry(history: ItemHistory, again: boolean): TimelineEntry {
  const item = history.item;
  const reported = item.report_count > 0;
  const reasons = [
    ...item.report_reasons.map(reportLabel),
    ...item.filter_reasons.map(filterLabel),
  ].join(', ');
  return {
    key: `o-${item.id}`,
    at: formatDateTime(item.opened_at),
    icon: reported ? 'flag' : 'filter_alt',
    tone: reported ? 'neutral' : 'warning',
    title: reported ? (again ? 'Reported again' : 'Reported') : 'Flagged by the content filter',
    lines: [
      `${counts(item)}${reasons ? ` (${reasons})` : ''}`,
      again ? 'Item reopened' : 'Item opened',
    ],
    testId: `W-MOD-05.item-${item.id}`,
  };
}

type Detail = Schemas['QueueItemDetail'];

/**
 * One entry per report ("Reported · Zeynep Arslan · Harassment") and per filter flag, each with
 * its own time (W-MOD-05.content-item). Without the item's detail, or without a report or flag
 * in it, the one entry of `openedEntry`.
 */
function openingEntries(
  history: ItemHistory,
  detail: Detail | undefined,
  again: boolean,
): { raw: string; entry: TimelineEntry }[] {
  const opened = [
    ...(detail?.reports ?? []).map((report) => ({
      raw: report.created_at,
      icon: 'flag',
      tone: 'neutral' as const,
      title: again ? 'Reported again' : 'Reported',
      line: `${report.reporter_name} · ${reportLabel(report.reason)}`,
    })),
    ...(detail?.flags ?? []).map((flag) => ({
      raw: flag.created_at,
      icon: 'filter_alt',
      tone: 'warning' as const,
      title: 'Flagged by the content filter',
      line: flag.reasons.map(filterLabel).join(', '),
    })),
  ].sort((a, b) => new Date(a.raw).getTime() - new Date(b.raw).getTime());
  if (opened.length === 0) {
    return [{ entry: openedEntry(history, again), raw: history.item.opened_at }];
  }
  return opened.map(({ raw, icon, tone, title, line }, index) => ({
    raw,
    entry: {
      key: `o-${history.item.id}-${index}`,
      at: formatDateTime(raw),
      icon,
      tone,
      title,
      lines: [line, ...(index === 0 ? [again ? 'Item reopened' : 'Item opened'] : [])],
      testId:
        index === 0
          ? `W-MOD-05.item-${history.item.id}`
          : `W-MOD-05.item-${history.item.id}-${index}`,
    },
  }));
}

/** The items' details (their reports and flags), each as soon as it is there. */
function useDetails(histories: ItemHistory[] | null) {
  const [details, setDetails] = useState<Record<string, Detail>>({});
  const ids = useMemo(() => histories?.map((history) => history.item.id) ?? [], [histories]);
  useEffect(() => {
    const controller = new AbortController();
    for (const id of ids) {
      api<Detail>(paths.item(id), { signal: controller.signal })
        .then((detail) => setDetails((now) => ({ ...now, [id]: detail })))
        .catch(() => {});
    }
    return () => controller.abort();
  }, [ids]);
  return details;
}

/** W-MOD-05: every report, flag and decision about one piece of content (FR-15.8). */
export function ContentHistoryPage() {
  const { kind = '', contentId = '' } = useParams();
  const known = KINDS.includes(kind as ContentKind);
  if (!known) return <NotFound />;
  return <ContentHistory kind={kind as ContentKind} contentId={contentId} />;
}

function ContentHistory({ kind, contentId }: { kind: ContentKind; contentId: string }) {
  const [state, reload] = useLoad<ItemHistory[]>(paths.contentHistory(kind, contentId));
  const me = useCurrentUser();
  const toast = useToast();
  const [restoring, setRestoring] = useState(false);
  const histories = state.kind === 'ready' ? state.data : [];
  const details = useDetails(state.kind === 'ready' ? state.data : null);
  // Oldest first from the API or not, the page shows the newest first.
  const ordered = [...histories].sort(
    (a, b) => new Date(a.item.opened_at).getTime() - new Date(b.item.opened_at).getTime(),
  );
  const latest = ordered[ordered.length - 1]?.item;
  const title = latest ? `${KIND_LABELS[kind]} by @${latest.author_name}` : KIND_LABELS[kind];
  useCrumbs('Queue', title);

  if (state.kind === 'not-found') return <NotFound />;

  const entries: TimelineEntry[] = ordered
    .flatMap((history, index) => {
      const list = openingEntries(history, details[history.item.id], index > 0);
      if (history.decision) {
        list.push({
          raw: history.decision.decided_at,
          entry: decisionEntry(
            history.decision,
            history.decision.action === 'remove' ? 'Removed' : 'Dismissed',
            ['Item closed'],
            `W-MOD-05.decision-${history.decision.id}`,
          ),
        });
      }
      return list;
    })
    .sort((a, b) => new Date(b.raw).getTime() - new Date(a.raw).getTime())
    .map(({ entry }) => entry);

  // The newest removal: content can be restored and removed again.
  const removal = ordered.filter((h) => h.decision?.action === 'remove').at(-1)?.decision;
  const removed = !!removal && !removal.restored_at;
  const open = ordered.some((h) => !h.decision);
  const veil = latest ? veilReason(latest) : null;
  // SR-19: only an Admin undoes a removal; the server checks the role too.
  const restorable = me?.role === 'admin' && removed ? removal : undefined;
  const restore = async () => {
    if (!restorable) return;
    setRestoring(true);
    try {
      await api(paths.restore(restorable.id), { method: 'POST' });
      toast.show({
        message: 'The content was restored.',
        tone: 'success',
        testId: 'W-MOD-05.restored-toast',
      });
      reload();
    } catch (error) {
      toast.show({
        message: `The content wasn't restored: ${messageOf(error)}`,
        tone: 'error',
        testId: 'W-MOD-05.restore-failed-toast',
      });
    } finally {
      setRestoring(false);
    }
  };

  return (
    <StaffPage
      id="W-MOD-05"
      title={title}
      busy={state.kind === 'loading'}
      subtitle="Item history · reports, flags and decisions"
    >
      {state.kind === 'failed' ? (
        <StaffError
          testId="W-MOD-05.error"
          title="This history couldn't be loaded"
          onReload={() => reload()}
        />
      ) : state.kind === 'loading' ? (
        <LoadingRows rows={3} />
      ) : !latest ? (
        <EmptyState
          icon="history"
          title="No history yet"
          text="Reports, flags and decisions about this content appear here."
          testId="W-MOD-05.empty"
        />
      ) : (
        <>
          <section className="flex flex-col gap-3 rounded-l border border-outline-subtle bg-surface-1 p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <KindLabel kind={kind} />
              <span className="flex flex-wrap items-center gap-3">
                <span className="type-mono-s text-text-tertiary">
                  {removed
                    ? 'Removed · visible to staff'
                    : removal
                      ? 'Restored · visible to everyone'
                      : open
                        ? 'Open'
                        : 'Closed'}
                </span>
                {restorable && (
                  <Button
                    variant="secondary"
                    size="s"
                    testId="W-MOD-05.restore"
                    loading={restoring}
                    onClick={() => void restore()}
                  >
                    Restore content
                  </Button>
                )}
              </span>
            </div>
            <div className="type-body-l whitespace-pre-line [overflow-wrap:anywhere] text-text-primary">
              {veil ? (
                <SensitiveVeil reason={veil.replace(/^\w/, (c) => c.toUpperCase())}>
                  {latest.text}
                </SensitiveVeil>
              ) : (
                latest.text
              )}
            </div>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
              {/* The API hides removed content from staff too (WST-018). */}
              {!removed && <TargetLink item={latest} />}
              {latest.author_id && (
                <Link
                  to={staffPaths.userHistory(latest.author_id)}
                  className="type-label-m text-accent-text underline-offset-4 hover:underline pointer-coarse:inline-flex pointer-coarse:min-h-11 pointer-coarse:items-center"
                >
                  Moderation history of @{latest.author_name}
                </Link>
              )}
            </div>
          </section>
          <Timeline label="History" entries={entries} />
        </>
      )}
    </StaffPage>
  );
}
