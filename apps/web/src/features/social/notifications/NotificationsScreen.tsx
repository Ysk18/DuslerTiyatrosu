import { useCallback, useEffect, useRef, useState } from 'react';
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
import { endpoints, relativeTime } from '../data.ts';

type Tab = 'all' | 'unread';
type Loaded =
  | { status: 'loading' }
  | { status: 'ready'; items: Notification[]; page: number; more: boolean }
  | { status: 'failed' };

/**
 * W-NOTIF-02 · Notifications (FR-12.1, FR-12.4, FR-12.5, FR-12.9): every notification, newest
 * first, under Today / This week / Earlier, 20 a page with Load more; All or Unread; "N unread"
 * and Mark all as read while anything is unread. A row opens its target (`linkOf`, UI-031) and
 * is marked read; a removal has nothing to open and is only marked read. Live: arrivals join the
 * top, reads and deletions from other tabs apply here. Logged in only.
 */
export default function NotificationsScreen() {
  const [tab, setTab] = useState<Tab>('all');
  const [loaded, setLoaded] = useState<Loaded>({ status: 'loading' });
  const [loadingMore, setLoadingMore] = useState(false);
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
        setLoaded({ status: 'ready', items: answer.items, page: 1, more: answer.has_more });
        setUnread(answer.unread);
      })
      .catch(() => {
        if (!controller.signal.aborted) setLoaded({ status: 'failed' });
      });
    return () => controller.abort();
  }, [tab, version]);

  const reload = useCallback(() => {
    setLoaded({ status: 'loading' });
    setVersion((value) => value + 1);
  }, []);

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

  async function loadMore() {
    if (loaded.status !== 'ready' || loadingMore) return;
    setLoadingMore(true);
    const { signal } = shown.current;
    try {
      const next = loaded.page + 1;
      const answer = await api<NotificationPage>(endpoints.notifications(next, tab === 'unread'), {
        signal,
      });
      if (signal.aborted) return;
      setLoaded((current) =>
        current.status === 'ready'
          ? {
              status: 'ready',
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
      // The button stays for another try.
    } finally {
      setLoadingMore(false);
    }
  }

  async function markAllRead() {
    try {
      await api(endpoints.readAll, { method: 'POST' });
      setUnread(0);
      change((items) => withRead(items, null));
    } catch {
      // Unchanged; the button stays.
    }
  }

  const items = loaded.status === 'ready' ? loaded.items : [];
  const now = new Date();

  return (
    <section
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
              setLoaded({ status: 'loading' });
              setTab(next);
            }}
            testId="W-NOTIF-02.tab"
          />
        </div>
        {unread > 0 && (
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
      {loaded.status === 'loading' && (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 5 }, (_, index) => (
            <Skeleton key={index} shape="row" />
          ))}
        </div>
      )}
      {loaded.status === 'failed' && <ErrorState onRetry={reload} />}
      {loaded.status === 'ready' && items.length === 0 && (
        <EmptyState
          icon="notifications"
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
      {loaded.status === 'ready' && loaded.more && (
        <div className="flex justify-center">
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
