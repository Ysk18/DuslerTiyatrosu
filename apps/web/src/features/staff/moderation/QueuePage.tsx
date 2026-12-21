import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { useCurrentUser } from '../../../api/session.ts';
import {
  Button,
  type Column,
  DataTable,
  EmptyState,
  NotFound,
  SensitiveVeil,
  UserLink,
  useLayout,
  useToast,
} from '../../../design/index.ts';
import { useCrumbs } from '../crumbs.ts';
import { messageOf, useLoad, useNow } from '../load.ts';
import {
  age,
  authorUsername,
  type ContentKind,
  counts,
  type Decision,
  FILTER_REASONS,
  type FilterReason,
  filterLabel,
  filterParams,
  KIND_LABELS,
  KIND_NOUNS,
  KINDS,
  knownTotal,
  matches,
  paths,
  type QueueFilters,
  type QueueItem,
  readFilters,
  REPORT_REASONS,
  reportLabel,
  type ReportReason,
  SOURCES,
  veilReason,
} from '../moderationData.ts';
import { useModerationSettings } from '../moderationSettings.ts';
import { ClearFilters, FilterMenu, KeyHints, StaffError, StaffPage } from '../parts.tsx';
import { staffPaths } from '../staffPaths.ts';
import { RemoveDialog, SuspendAuthorDialog } from './DecisionDialogs.tsx';
import ItemPanel, { type Detail, type Guards } from './ItemPanel.tsx';
import { KindLabel, ReasonTag, TargetLink } from './targets.tsx';

type Page = Schemas['QueuePage'];
type Reason = ReportReason | FilterReason;

/** How long the Undo toast of a dismissal stays: the dismissal is sent when it ends. */
export const UNDO_MS = 6000;

const NO_FILTERS: QueueFilters = { kind: null, source: null, reason: null };

const capital = (text: string) => text.replace(/^\w/, (c) => c.toUpperCase());

/** "The author and 3 reporters were told." */
function told(item: QueueItem): string {
  const n = item.report_count;
  if (n === 0) return 'The author was told.';
  return `The author and ${n} ${n === 1 ? 'reporter' : 'reporters'} were told.`;
}

/**
 * W-MOD-01: the moderation queue (FR-15.5, FR-15.10, FR-15.11). Reports and filter flags on the
 * same content are one item, oldest first; the Type, Source and Reason filters ask the API
 * (BG-STAFF-03) and are kept in the address. The open item is in the right panel (the whole
 * page on a phone).
 */
export default function QueuePage() {
  useCrumbs('Queue');
  const [params, setParams] = useSearchParams();
  const filters = readFilters(params);
  const key = new URLSearchParams(filterParams(filters)).toString();
  return (
    <Queue
      key={key || 'all'}
      filters={filters}
      onFilters={(next) => setParams(filterParams(next))}
    />
  );
}

function Queue({
  filters,
  onFilters,
}: {
  filters: QueueFilters;
  onFilters: (filters: QueueFilters) => void;
}) {
  const { kind, source, reason } = filters;
  const me = useCurrentUser();
  const isAdmin = me?.role === 'admin';
  const navigate = useNavigate();
  const toast = useToast();
  const now = useNow();
  const layout = useLayout();
  const narrow = layout === 'phone' || layout === 'tablet';
  const { shown: settings } = useModerationSettings();
  const [first, reload] = useLoad<Page>(paths.queue(filters, null));
  const [more, setMore] = useState<Page | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const [moreFailed, setMoreFailed] = useState(false);
  const [hidden, setHidden] = useState<Set<string>>(() => new Set());
  const [selected, setSelected] = useState<string | null>(null);
  const [closed, setClosed] = useState<{ item: QueueItem; message: string } | null>(null);
  const [focusPanel, setFocusPanel] = useState(false);
  const [dialog, setDialog] = useState<'remove' | 'suspend' | null>(null);
  const [status, setStatus] = useState('');
  const pending = useRef<{ item: QueueItem; timer: ReturnType<typeof setTimeout> } | null>(null);

  const loaded = first.kind === 'ready' ? [...first.data.items, ...(more?.items ?? [])] : [];
  const next = more ? more.next : first.kind === 'ready' ? first.data.next : null;
  const open = loaded.filter((item) => !hidden.has(item.id));
  const visible = open.filter((item) => matches(item, filters));
  // The server's total of every page, less what was decided here (BG-STAFF-03).
  const total = first.kind === 'ready' ? knownTotal(first.data) : null;
  const shownTotal = total === null ? null : Math.max(0, total - (loaded.length - open.length));
  const current =
    closed?.item.id === selected ? closed.item : loaded.find((i) => i.id === selected);
  const position = current ? visible.findIndex((item) => item.id === current.id) : -1;

  const [detail] = useLoad<Detail>(current ? paths.item(current.id) : null);
  const card = detail.kind === 'ready' ? (detail.data.author ?? null) : null;
  // Staff cannot be suspended from the queue. The author card has the role (BG-STAFF-04);
  // without it (the contract placeholder) an Admin can still read it on the admin user page.
  const [author] = useLoad<Schemas['AdminUserDetail']>(
    isAdmin && current?.author_id && detail.kind !== 'loading' && !card
      ? `/api/admin/users/${encodeURIComponent(current.author_id)}`
      : null,
  );
  const authorRole = card?.role ?? (author.kind === 'ready' ? author.data.user.role : null);
  const guards: Guards = {
    own: !!current && !!me && current.author_id === me.id,
    suspend: !current?.author_id
      ? 'The author deleted their account.'
      : authorRole && authorRole !== 'user'
        ? "Moderators and Admins can't be suspended from the queue. Ask an Admin."
        : null,
  };

  const hide = useCallback((id: string, gone: boolean) => {
    setHidden((now) => {
      const copy = new Set(now);
      if (gone) copy.add(id);
      else copy.delete(id);
      return copy;
    });
  }, []);

  /**
   * Sends the dismissal waiting for its toast to end (now, when another decision comes).
   * `keepalive` when the tab is being hidden or closed: the request outlives the page.
   */
  const flush = useCallback(
    (keepalive = false) => {
      const waiting = pending.current;
      if (!waiting) return;
      clearTimeout(waiting.timer);
      pending.current = null;
      api<Decision>(paths.decision(waiting.item.id), {
        method: 'POST',
        body: { action: 'dismiss' },
        keepalive,
      }).catch((error: unknown) => {
        if (error instanceof ApiError && error.status === 409) {
          setStatus(error.message);
          return;
        }
        hide(waiting.item.id, false);
        const message = `The dismissal wasn't saved: ${messageOf(error)}`;
        setStatus(message);
        toast.show({ message, tone: 'error', testId: 'W-MOD-01.dismiss-failed-toast' });
      });
    },
    [hide, toast],
  );

  // Leaving the page sends a dismissal still waiting for its toast. There is no API to reopen
  // an item, so Undo has to wait; closing, reloading or hiding the tab sends it at once instead
  // of losing a decision the page already showed as done (RR-019).
  useEffect(() => {
    const now = () => flush(true);
    const hidden = () => {
      if (document.visibilityState === 'hidden') flush(true);
    };
    window.addEventListener('pagehide', now);
    document.addEventListener('visibilitychange', hidden);
    return () => {
      window.removeEventListener('pagehide', now);
      document.removeEventListener('visibilitychange', hidden);
      flush();
    };
  }, [flush]);

  /**
   * Opens the item after `item` in the list (or before it, at the end), or closes the panel.
   * The next item takes the focus (W-MOD-02.removed-next-item, RR-068).
   */
  function openNextAfter(item: QueueItem) {
    const at = visible.findIndex((i) => i.id === item.id);
    const rest = visible.filter((i) => i.id !== item.id);
    const following = rest[Math.min(at < 0 ? 0 : at, rest.length - 1)];
    setClosed(null);
    setFocusPanel(true);
    setSelected(following?.id ?? null);
  }

  /** Opens an item from the list: it takes the focus only where it replaces the list. */
  function openItem(id: string) {
    setClosed(null);
    setFocusPanel(false);
    setSelected(id);
  }

  function dismiss(item: QueueItem) {
    flush();
    hide(item.id, true);
    const message = `Dismissed. The ${KIND_NOUNS[item.target.kind]} stays.`;
    setStatus(message);
    const timer = setTimeout(() => flush(), UNDO_MS);
    pending.current = { item, timer };
    toast.show({
      message,
      testId: 'W-MOD-01.dismiss-toast',
      action: {
        label: 'Undo',
        onClick: () => {
          if (pending.current?.item.id !== item.id) {
            // Already sent (the tab was hidden or another decision came): it stays dismissed.
            toast.show({ message: 'The dismissal was already saved.' });
            return;
          }
          clearTimeout(pending.current.timer);
          pending.current = null;
          hide(item.id, false);
          setStatus('');
          setSelected(item.id);
        },
      },
    });
    openNextAfter(item);
  }

  function removed(item: QueueItem, text: string) {
    setDialog(null);
    hide(item.id, true);
    setStatus(text);
    toast.show({
      message: text,
      tone: 'success',
      testId: 'W-MOD-01.removed-toast',
      action: {
        label: 'View history',
        onClick: () => void navigate(staffPaths.contentHistory(item.target)),
      },
    });
    openNextAfter(item);
  }

  /**
   * Another moderator closed the item first (409). The server's sentence names the action as a
   * code, so it is said in words, and the content history adds the time and the reason
   * (W-MOD-01.already-closed-by-another-moderator, RR-071).
   */
  function conflict(item: QueueItem, message: string) {
    setDialog(null);
    hide(item.id, true);
    setClosed({ item, message: closedText(item, message) });
    api<Schemas['ItemHistory'][]>(paths.contentHistory(item.target.kind, item.target.id))
      .then((history) => {
        const decision = history.find((entry) => entry.item.id === item.id)?.decision;
        if (!decision) return;
        const text = decidedText(item, decision);
        setClosed((now) => (now?.item.id === item.id ? { item, message: text } : now));
      })
      .catch(() => {});
  }

  async function loadMore() {
    if (!next) return;
    setLoadingMore(true);
    setMoreFailed(false);
    try {
      const page = await api<Page>(paths.queue(filters, next));
      setMore((now) => ({ ...page, items: [...(now?.items ?? []), ...page.items] }));
    } catch {
      setMoreFailed(true);
    } finally {
      setLoadingMore(false);
    }
  }

  // Keys: J / K next and previous item, D dismiss, R remove, S suspend author, Esc close.
  const keys = useRef<(event: KeyboardEvent) => void>(() => {});
  const onKey = (event: KeyboardEvent) => {
    // A held key repeats: each repeat would decide on the next item (#377 review).
    if (event.repeat || event.ctrlKey || event.metaKey || event.altKey || dialog) return;
    const target = event.target as HTMLElement | null;
    if (target?.closest('input, textarea, select, [role="dialog"], [role="menu"]')) return;
    const key = event.key.toLowerCase();
    if (key === 'j' || key === 'k') {
      // With nothing open, J or K opens the first item (RR-069).
      if (visible.length === 0) return;
      event.preventDefault();
      const at = position < 0 ? 0 : position + (key === 'j' ? 1 : -1);
      const to = visible[Math.max(0, Math.min(visible.length - 1, at))];
      openItem(to.id);
      return;
    }
    if (!current || closed) {
      if (key === 'escape' && current) setSelected(null);
      return;
    }
    if (key === 'escape') setSelected(null);
    else if (key === 'x') {
      // Reveals the open item's veiled text, wherever the focus is (RR-069).
      document
        .querySelector<HTMLButtonElement>('[data-testid="W-MOD-01.panel"] [data-veil]')
        ?.click();
    } else if (guards.own) return;
    else if (key === 'd') dismiss(current);
    else if (key === 'r') setDialog('remove');
    else if (key === 's' && !guards.suspend) setDialog('suspend');
  };
  useEffect(() => {
    keys.current = onKey;
  });
  useEffect(() => {
    const listener = (event: KeyboardEvent) => keys.current(event);
    document.addEventListener('keydown', listener);
    return () => document.removeEventListener('keydown', listener);
  }, []);

  if (first.kind === 'not-found') return <NotFound />;

  const filtered = kind !== null || source !== null || reason !== null;
  const panelOpen = !!current;
  const columns: Column<QueueItem>[] = [
    {
      key: 'content',
      header: 'Content',
      render: (item) => {
        const veil = veilReason(item);
        return (
          <div className="flex min-w-0 flex-col gap-1 py-1">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <KindLabel kind={item.target.kind} />
              <TargetLink item={item} tabIndex={-1} />
            </div>
            <div className="max-w-md type-body-m [overflow-wrap:anywhere] text-text-primary">
              {veil ? (
                <SensitiveVeil reason={capital(veil)}>
                  <span className="line-clamp-2">{item.text}</span>
                </SensitiveVeil>
              ) : (
                <span className="line-clamp-2">{item.text}</span>
              )}
            </div>
          </div>
        );
      },
    },
    {
      key: 'author',
      header: 'Author',
      className: 'w-40',
      render: (item) =>
        item.author_id ? (
          <UserLink
            username={authorUsername(item)}
            tabIndex={-1}
            onClick={(event) => event.stopPropagation()}
            title={authorUsername(item)}
            className="block max-w-36 truncate type-label-l text-text-primary hover:underline pointer-coarse:leading-11"
          >
            {authorUsername(item)}
          </UserLink>
        ) : (
          <span
            className="block max-w-36 truncate type-label-l text-text-secondary"
            title={item.author_name}
          >
            {item.author_name}
          </span>
        ),
    },
    {
      key: 'reasons',
      header: panelOpen ? 'Reasons · age' : 'Reasons',
      render: (item) => (
        <div className="flex flex-col gap-1">
          <div className="flex flex-wrap gap-1">
            {item.report_reasons.map((r) => (
              <ReasonTag key={r} reason={r} source="report" />
            ))}
            {item.filter_reasons.map((r) => (
              <ReasonTag key={r} reason={r} source="filter" />
            ))}
          </div>
          {panelOpen && (
            <span className="type-mono-s text-text-tertiary">{age(item.opened_at, now)}</span>
          )}
        </div>
      ),
    },
    {
      key: 'reports',
      header: 'Reports',
      className: 'w-36',
      render: (item) => (
        <span className="type-body-m whitespace-nowrap text-text-secondary">{counts(item)}</span>
      ),
    },
    {
      key: 'age',
      header: 'Age',
      sortable: true,
      className: 'w-28',
      render: (item) => (
        <span className="type-mono-s whitespace-nowrap text-text-secondary">
          {age(item.opened_at, now)}
        </span>
      ),
    },
    {
      key: 'open',
      header: '',
      className: 'w-14',
      align: 'end',
      render: (item) => (
        <Button
          variant="ghost"
          size="s"
          icon="chevron_right"
          label={`Open ${KIND_NOUNS[item.target.kind]} by @${item.author_name}`}
          testId={`W-MOD-01.open-${item.id}`}
          tabIndex={-1}
          onClick={(event) => {
            event.stopPropagation();
            openItem(item.id);
          }}
        />
      ),
    },
  ];
  const shownColumns = panelOpen
    ? columns.filter((column) => ['content', 'reasons', 'open'].includes(column.key))
    : columns;

  const list = (
    <StaffPage
      id="W-MOD-01"
      title="Queue"
      busy={first.kind === 'loading'}
      subtitle={
        settings?.flag_only
          ? 'Flag-only mode: blocked words and domains also arrive here.'
          : 'Reports and filter flags on the same content are one item.'
      }
    >
      <div className="flex flex-wrap items-center gap-2">
        <FilterMenu
          label="Type"
          value={kind}
          testId="W-MOD-01.kind"
          options={[
            [null, 'All'],
            ...KINDS.map((k) => [k, KIND_LABELS[k]] as [ContentKind, string]),
          ]}
          onChange={(next) => onFilters({ ...filters, kind: next })}
        />
        <FilterMenu
          label="Source"
          value={source}
          testId="W-MOD-01.source"
          options={[[null, 'All'], ...SOURCES]}
          onChange={(next) => onFilters({ ...filters, source: next })}
        />
        <FilterMenu
          label="Reason"
          value={reason}
          testId="W-MOD-01.reason"
          options={[
            [null, 'All'],
            ...REPORT_REASONS.map(([r, label]) => [r, label] as [Reason, string]),
            ...FILTER_REASONS.map((r) => [r, filterLabel(r)] as [Reason, string]),
          ]}
          onChange={(next) => onFilters({ ...filters, reason: next })}
        />
        {filtered && <ClearFilters onClick={() => onFilters(NO_FILTERS)} />}
        {first.kind === 'ready' && (
          <p data-testid="W-MOD-01.count" className="ml-auto type-mono-s text-text-tertiary">
            {shownTotal ?? `${visible.length}${next ? '+' : ''}`} open · oldest first
          </p>
        )}
      </div>
      {/* The toast shows the decision; this line repeats it for screen readers (RR-070). */}
      <p data-testid="W-MOD-01.status" role="status" className="sr-only">
        {status}
      </p>
      {first.kind === 'failed' ? (
        <StaffError
          testId="W-MOD-01.error"
          title="The queue couldn't be loaded"
          onReload={() => reload()}
        />
      ) : first.kind === 'ready' && open.length === 0 && !next && !filtered ? (
        <EmptyState
          icon="task_alt"
          title="Nothing to review"
          text="New reports and filter flags appear here, oldest first."
          testId="W-MOD-01.empty"
        />
      ) : first.kind === 'ready' && visible.length === 0 && !next ? (
        <EmptyState
          icon="filter_alt_off"
          title="No items match these filters"
          text="Try fewer filters."
          testId="W-MOD-01.empty"
          action={
            <Button variant="secondary" size="s" onClick={() => onFilters(NO_FILTERS)}>
              Clear filters
            </Button>
          }
        />
      ) : (
        <>
          <DataTable
            label="Open items"
            testId="W-MOD-01.table"
            columns={shownColumns}
            rows={visible}
            rowKey={(item) => item.id}
            rowTestId={(item) => `W-MOD-01.item-${item.id}`}
            selectedKey={selected}
            loading={first.kind === 'loading'}
            sort={{ key: 'age', direction: 'descending' }}
            onOpen={(item) => openItem(item.id)}
          />
          {next && (
            <div className="flex flex-col items-start gap-2">
              <Button
                variant="secondary"
                size="s"
                testId="W-MOD-01.load-more"
                loading={loadingMore}
                loadingLabel="Loading"
                onClick={() => void loadMore()}
              >
                Load more
              </Button>
              {moreFailed && (
                <p role="alert" className="type-body-m text-danger-text">
                  More items couldn't be loaded. Try again.
                </p>
              )}
            </div>
          )}
          <KeyHints
            keys={[
              ['J', 'Next'],
              ['K', 'Previous'],
              ['Enter', 'Open'],
              ['X', 'Reveal'],
              ['D', 'Dismiss'],
              ['R', 'Remove'],
              ['S', 'Suspend author'],
              ['Esc', 'Close panel'],
            ]}
          />
        </>
      )}
    </StaffPage>
  );

  const panel = current && (
    <ItemPanel
      key={current.id}
      item={current}
      detail={detail}
      position={position < 0 ? null : position + 1}
      total={visible.length}
      now={now}
      guards={guards}
      isAdmin={isAdmin}
      closed={closed?.item.id === current.id ? closed.message : null}
      hasNext={visible.some((item) => item.id !== current.id)}
      focusOnOpen={narrow || focusPanel}
      narrow={narrow}
      onClose={() => {
        setClosed(null);
        setSelected(null);
      }}
      onNext={() => openNextAfter(current)}
      onDismiss={() => dismiss(current)}
      onRemove={() => setDialog('remove')}
      onSuspend={() => setDialog('suspend')}
    />
  );

  return (
    <>
      {narrow ? (
        current ? (
          <section data-testid="W-MOD-01" className="flex flex-col gap-4">
            <h1 className="sr-only">Queue</h1>
            <p data-testid="W-MOD-01.status" role="status" className="sr-only">
              {status}
            </p>
            {panel}
          </section>
        ) : (
          list
        )
      ) : (
        <div
          className={
            current
              ? 'grid min-w-0 flex-1 gap-6 laptop-compact:grid-cols-[minmax(0,1fr)_26.25rem] wide:grid-cols-[minmax(0,1fr)_30rem]'
              : 'flex min-w-0 flex-1 flex-col'
          }
        >
          {list}
          {panel}
        </div>
      )}
      {current && dialog === 'remove' && (
        <RemoveDialog
          item={current}
          onCancel={() => setDialog(null)}
          onConflict={(message) => conflict(current, message)}
          onRemoved={() =>
            removed(
              current,
              `${capital(KIND_NOUNS[current.target.kind])} removed. ${told(current)}`,
            )
          }
        />
      )}
      {current && dialog === 'suspend' && (
        <SuspendAuthorDialog
          item={current}
          onCancel={() => setDialog(null)}
          onConflict={(message) => conflict(current, message)}
          onSuspended={(_, days) =>
            removed(
              current,
              `${capital(KIND_NOUNS[current.target.kind])} removed. @${current.author_name} is suspended for ${days} ${days === 1 ? 'day' : 'days'}.`,
            )
          }
        />
      )}
    </>
  );
}

const NOTHING_CHANGED = 'Nothing was changed by you.';
const VERBS: Record<Decision['action'], string> = { remove: 'removed', dismiss: 'dismissed' };
const hourMinute = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' });

/** `Already closed: deniz chose "remove". …` → "deniz removed this list. Nothing was …". */
function closedText(item: QueueItem, message: string): string {
  const said = /^Already closed: (.+) chose "(remove|dismiss)"\./.exec(message);
  if (!said) return message;
  return `${said[1]} ${VERBS[said[2] as Decision['action']]} this ${KIND_NOUNS[item.target.kind]}. ${NOTHING_CHANGED}`;
}

/** "deniz removed this list at 14:32 · Spam. Nothing was changed by you." */
function decidedText(item: QueueItem, decision: Decision): string {
  const reason = decision.reason ? ` · ${reportLabel(decision.reason)}` : '';
  const at = hourMinute.format(new Date(decision.decided_at));
  return `${decision.decided_by_name} ${VERBS[decision.action]} this ${KIND_NOUNS[item.target.kind]} at ${at}${reason}. ${NOTHING_CHANGED}`;
}
