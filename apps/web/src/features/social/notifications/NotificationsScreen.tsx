import { useCallback, useEffect, useRef, useState } from 'react';
import { useSearchParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { useLive } from '../../../api/live.ts';
import {
  Button,
  EmptyState,
  ErrorState,
  Icon,
  NotifRow,
  Segmented,
  Skeleton,
  tmdbImage,
  useRetryWhenOnline,
} from '../../../design/index.ts';
import {
  GROUPS,
  groupOf,
  KIND_ICONS,
  linkOf,
  type Notification,
  type NotificationPage,
  notificationFrame,
  textRuns,
  withArrived,
  withoutDeleted,
  withRead,
} from '../../../notifications/data.ts';
import { markRead, refreshUnread } from '../../../notifications/read.ts';
import { setUnread, useUnread } from '../../../notifications/store.ts';
import { useFocusAfter, useFocusNew } from '../../discovery/focus.ts';
import { endpoints, relativeTime } from '../data.ts';

type Tab = 'all' | 'unread';
/** Notifications on one page of the API. */
const PAGE = 20;
/** What was loaded, and for which tab: under another tab it is not shown. */
type Loaded = { tab: Tab } & (
  | { status: 'loading' }
  | { status: 'ready'; items: Notification[]; page: number; more: boolean }
  | { status: 'failed' }
);

/**
 * W-NOTIF-02 · Notifications (FR-12.1, FR-12.4, FR-12.5, FR-12.9): every notification, newest
 * first, under Today / This week / Earlier, 20 a page with Load more; All or Unread
 * (`?filter=unread`, where a row leaves as it is read); "N unread", and Mark all as read while
 * anything is unread. A row opens its target (`linkOf`, UI-031) and
 * is marked read; a removal has nothing to open and is only marked read. Live: arrivals join the
 * top, reads and deletions from other tabs apply here. Logged in only.
 */
export default function NotificationsScreen() {
  const [search, setSearch] = useSearchParams();
  const tab: Tab = search.get('filter') === 'unread' ? 'unread' : 'all';
  const [latest, setLoaded] = useState<Loaded>({ tab, status: 'loading' });
  // The address changes the tab, also from outside this page (See all in the bell).
  const loaded: Loaded = latest.tab === tab ? latest : { tab, status: 'loading' };
  const [loadingMore, setLoadingMore] = useState(false);
  const [problem, setProblem] = useState<'more' | 'mark' | null>(null);
  const [version, setVersion] = useState(0);
  const unread = useUnread() ?? 0;
  /** Ends with the list shown now, so a page asked for another tab is not added here (#383). */
  const shown = useRef(new AbortController());

  useEffect(() => {
    const controller = new AbortController();
    shown.current = controller;
    api<NotificationPage>(endpoints.notifications(1, tab === 'unread'), {
      signal: controller.signal,
    })
      .then((answer) => {
        setLoaded({ tab, status: 'ready', items: answer.items, page: 1, more: answer.has_more });
        setUnread(answer.unread);
        setProblem(null);
      })
      .catch(() => {
        if (controller.signal.aborted) return;
        // A live reload that fails keeps the rows shown.
        setLoaded((current) =>
          current.tab === tab && current.status === 'ready' ? current : { tab, status: 'failed' },
        );
      });
    return () => controller.abort();
  }, [tab, version]);

  const reload = useCallback(() => {
    setLoaded({ tab, status: 'loading' });
    setVersion((value) => value + 1);
  }, [tab]);

  const change = useCallback(
    (update: (items: Notification[]) => Notification[]) =>
      setLoaded((current) =>
        current.status === 'ready' ? { ...current, items: update(current.items) } : current,
      ),
    [],
  );

  useLive({
    frame: (raw) => {
      const frame = notificationFrame(raw);
      if (!frame) return;
      setUnread(frame.data.unread);
      if (frame.type === 'notification.read') change((items) => withRead(items, frame.data.id));
      else if (frame.type === 'notification.deleted')
        change((items) => withoutDeleted(items, frame.data.ids));
      else change((items) => withArrived(items, frame.data.notification));
    },
    resync: () => {
      refreshUnread();
      setVersion((value) => value + 1);
    },
  });

  const items =
    loaded.status !== 'ready'
      ? []
      : tab === 'unread'
        ? loaded.items.filter((item) => !item.read)
        : loaded.items;
  const more = loaded.status === 'ready' && loaded.more && !(tab === 'unread' && unread === 0);
  const box = useRef<HTMLElement>(null);
  const focusAfter = useFocusAfter();
  const takeNew = useFocusNew(box, items.length, more);
  useRetryWhenOnline(loaded.status === 'failed', reload);

  async function loadMore() {
    if (loaded.status !== 'ready' || loadingMore) return;
    setLoadingMore(true);
    setProblem(null);
    takeNew();
    const { signal } = shown.current;
    try {
      // Rows read since are no longer on the server's unread pages: ask for the page that
      // follows the ones still shown, so none is skipped.
      const next =
        items.length < loaded.items.length ? Math.floor(items.length / PAGE) + 1 : loaded.page + 1;
      const answer = await api<NotificationPage>(endpoints.notifications(next, tab === 'unread'), {
        signal,
      });
      if (signal.aborted) return;
      setLoaded((current) =>
        current.status === 'ready'
          ? {
              ...current,
              items: [
                ...current.items,
                ...answer.items.filter((item) => !current.items.some((had) => had.id === item.id)),
              ],
              page: next,
              more: answer.has_more,
            }
          : current,
      );
    } catch {
      if (!signal.aborted) setProblem('more');
    } finally {
      setLoadingMore(false);
    }
  }

  async function markAllRead() {
    setProblem(null);
    focusAfter(() => {
      // The live answer can take the button away before this one does.
      if (box.current?.querySelector('[data-testid="W-NOTIF-02.mark-all-read"]')) return null;
      const now = document.activeElement;
      if (now instanceof HTMLElement && now !== document.body) return now;
      return box.current?.querySelector<HTMLElement>(`[data-testid="W-NOTIF-02.tab.${tab}"]`);
    });
    try {
      await api(endpoints.readAll, { method: 'POST' });
      setUnread(0);
      change((items) => withRead(items, null));
    } catch {
      setProblem('mark');
    }
  }

  const now = new Date();

  return (
    <section
      ref={box}
      data-testid="W-NOTIF-02"
      aria-busy={loaded.status === 'loading' || undefined}
      className="mx-auto flex w-full max-w-180 min-w-0 flex-col gap-5 py-2 laptop:py-6"
    >
      <h1 className="type-display-xl text-text-primary uppercase max-tablet:type-display-l">
        Notifications
      </h1>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div className="w-48">
          <Segmented
            label="Show"
            hideLabel
            options={[
              { value: 'all', label: 'All' },
              { value: 'unread', label: 'Unread' },
            ]}
            value={tab}
            onChange={(next) => {
              if (next === tab) return;
              setSearch(next === 'unread' ? { filter: 'unread' } : {}, { replace: true });
            }}
            testId="W-NOTIF-02.tab"
          />
        </div>
        {loaded.status === 'ready' && (
          <p
            data-testid="W-NOTIF-02.unread"
            className="type-mono-s tracking-widest text-text-tertiary uppercase"
          >
            {unread} unread
          </p>
        )}
        {unread > 0 && (
          <button
            type="button"
            data-testid="W-NOTIF-02.mark-all-read"
            onClick={() => void markAllRead()}
            className="ml-auto inline-flex min-h-11 items-center gap-1.5 rounded-s px-1 type-label-l text-accent-text hover:underline"
          >
            <Icon name="done_all" size={18} />
            Mark all as read
          </button>
        )}
      </div>
      {problem === 'mark' && (
        <p role="alert" className="type-body-m text-danger-text">
          Couldn't mark them as read. Try again.
        </p>
      )}
      {loaded.status === 'loading' && (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 5 }, (_, index) => (
            <Skeleton key={index} shape="row" />
          ))}
        </div>
      )}
      {loaded.status === 'failed' && <ErrorState onRetry={reload} />}
      {loaded.status === 'ready' && items.length === 0 && !more && (
        <EmptyState
          icon="notifications_off"
          title="You're all caught up"
          text="Match requests, Movie Nights, events and release reminders will show up here."
          testId="W-NOTIF-02.all-caught-up"
        />
      )}
      {GROUPS.map((group) => {
        const inGroup = items.filter((item) => groupOf(item.time, now) === group);
        if (inGroup.length === 0) return null;
        return (
          <section key={group} aria-label={group} className="flex flex-col gap-1">
            <h2 className="px-3 type-mono-s tracking-widest text-text-tertiary uppercase">
              {group}
            </h2>
            <ul className="flex flex-col gap-0.5">
              {inGroup.map((notification) => (
                <NotifRow
                  key={notification.id}
                  text={notification.text}
                  parts={textRuns(notification)}
                  poster={tmdbImage(notification.poster_path, 'w92')}
                  actor={notification.actor}
                  icon={KIND_ICONS[notification.kind] ?? 'notifications'}
                  time={{ label: relativeTime(notification.time, now), iso: notification.time }}
                  read={notification.read}
                  href={linkOf(notification)}
                  testId={`W-NOTIF-02.row.${notification.kind.replaceAll('_', '-')}`}
                  onOpen={() =>
                    markRead(notification, () =>
                      change((current) => withRead(current, notification.id)),
                    )
                  }
                />
              ))}
            </ul>
          </section>
        );
      })}
      {more && (
        <div className="flex flex-col items-center gap-2">
          {problem === 'more' && (
            <p role="alert" className="type-body-m text-danger-text">
              Couldn’t load more. Try again.
            </p>
          )}
          <Button
            variant="secondary"
            loading={loadingMore}
            loadingLabel="Loading"
            onClick={() => void loadMore()}
          >
            Load more
          </Button>
        </div>
      )}
    </section>
  );
}
