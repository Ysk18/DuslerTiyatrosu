import { useEffect, useState } from 'react';
import { useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useLive } from '../../api/live.ts';
import { useSession } from '../../api/session.ts';
import {
  GROUPS,
  groupOf,
  type Notification,
  type NotificationPage,
  notificationFrame,
  withArrived,
  withRead,
  withoutDeleted,
} from './data.ts';
import { NotificationRow } from './parts.tsx';
import { markRead } from './read.ts';
import { setUnread, useUnread } from './store.ts';

/** W-NOTIF-02, the notifications page (FR-12.4, FR-12.9). */
export default function NotificationsPage() {
  const session = useSession();
  if (session.status === 'anonymous') {
    return <p className="p-4">Log in to see your notifications.</p>;
  }
  if (session.status !== 'authenticated') return <p className="p-4 text-neutral-400">Loading…</p>;
  return <SignedInPage />;
}

type State =
  | { status: 'loading' }
  | { status: 'failed' }
  | { status: 'ready'; items: Notification[]; page: number; more: boolean };

const path = (page: number, unreadOnly: boolean) =>
  `/api/notifications?page=${page}${unreadOnly ? '&unread=true' : ''}`;

function SignedInPage() {
  const [search, setSearch] = useSearchParams();
  const unreadOnly = search.get('filter') === 'unread';
  const unread = useUnread();
  const [state, setState] = useState<State>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  const [loadingMore, setLoadingMore] = useState(false);

  // Switching tabs shows "Loading…"; a reload of the same tab (catch-up, retry) keeps the rows
  // on screen until the answer replaces them.
  const [shownTab, setShownTab] = useState(unreadOnly);
  if (shownTab !== unreadOnly) {
    setShownTab(unreadOnly);
    setState({ status: 'loading' });
  }

  useEffect(() => {
    const controller = new AbortController();
    api<NotificationPage>(path(1, unreadOnly), { signal: controller.signal })
      .then((answer) => {
        setState({ status: 'ready', items: answer.items, page: 1, more: answer.has_more });
        setUnread(answer.unread);
      })
      .catch(() => {
        if (!controller.signal.aborted) setState({ status: 'failed' });
      });
    return () => controller.abort();
  }, [unreadOnly, version]);

  const update = (change: (items: Notification[]) => Notification[]) =>
    setState((current) =>
      current.status === 'ready' ? { ...current, items: change(current.items) } : current,
    );

  useLive({
    frame: (raw) => {
      const frame = notificationFrame(raw);
      if (!frame) return;
      if (frame.type === 'notification.read') {
        update((items) => withRead(items, frame.data.id));
      } else if (frame.type === 'notification.deleted') {
        update((items) => withoutDeleted(items, frame.data.ids));
      } else {
        update((items) => withArrived(items, frame.data.notification));
      }
    },
    // Frames may have been missed while the connection was closed: start again from page 1.
    resync: () => setVersion((current) => current + 1),
  });

  async function loadMore() {
    if (state.status !== 'ready') return;
    setLoadingMore(true);
    try {
      const next = state.page + 1;
      const answer = await api<NotificationPage>(path(next, unreadOnly));
      setState((current) =>
        current.status === 'ready'
          ? {
              status: 'ready',
              // A row that moved up meanwhile can come again (design, section 5): keep one.
              items: [
                ...current.items,
                ...answer.items.filter((item) => !current.items.some((row) => row.id === item.id)),
              ],
              page: next,
              more: answer.has_more,
            }
          : current,
      );
      setUnread(answer.unread);
    } catch {
      // The button stays; the user can try again.
    } finally {
      setLoadingMore(false);
    }
  }

  async function markAllRead() {
    try {
      await api('/api/notifications/read-all', { method: 'POST' });
      setUnread(0);
      update((items) => withRead(items, null));
    } catch {
      // Nothing changed; the user can try again.
    }
  }

  const choose = (onlyUnread: boolean) => setSearch(onlyUnread ? { filter: 'unread' } : {});

  return (
    <div data-testid="W-NOTIF-02" className="mx-auto flex w-full max-w-2xl flex-col gap-4 py-6">
      <h1 className="text-3xl font-bold">Notifications</h1>
      <div className="flex flex-wrap items-center gap-3 border-b border-neutral-800 pb-2">
        <div role="tablist" aria-label="Show" className="flex gap-1">
          {[
            { label: 'All', value: false },
            { label: 'Unread', value: true },
          ].map(({ label, value }) => (
            <button
              key={label}
              type="button"
              role="tab"
              data-testid={`W-NOTIF-02.tab-${label.toLowerCase()}`}
              aria-selected={unreadOnly === value}
              className={`rounded-full px-3 py-1 text-sm ${
                unreadOnly === value
                  ? 'bg-neutral-100 text-neutral-950'
                  : 'text-neutral-300 hover:bg-neutral-800'
              }`}
              onClick={() => choose(value)}
            >
              {label}
            </button>
          ))}
        </div>
        {unread !== null && (
          <span data-testid="W-NOTIF-02.unread" className="text-sm text-neutral-400">
            {unread} unread
          </span>
        )}
        {unread ? (
          <button
            type="button"
            data-testid="W-NOTIF-02.mark-all-read"
            className="ml-auto text-sm text-rose-300 hover:underline"
            onClick={markAllRead}
          >
            Mark all as read
          </button>
        ) : null}
      </div>
      {state.status === 'loading' && <p className="text-neutral-400">Loading…</p>}
      {state.status === 'failed' && (
        <div role="alert" className="flex flex-col items-start gap-2">
          <p>Couldn't load your notifications.</p>
          <button
            type="button"
            className="rounded-full bg-neutral-800 px-3 py-1 text-sm hover:bg-neutral-700"
            onClick={() => {
              setState({ status: 'loading' });
              setVersion((current) => current + 1);
            }}
          >
            Try again
          </button>
        </div>
      )}
      {state.status === 'ready' &&
        (state.items.length === 0 ? (
          <div
            data-testid="W-NOTIF-02.all-caught-up"
            className="flex flex-col items-center gap-2 py-12 text-center"
          >
            <h2 className="text-xl font-bold">You're all caught up</h2>
            <p className="text-neutral-400">
              Match requests, Movie Nights, events and release reminders will show up here.
            </p>
          </div>
        ) : (
          <>
            {GROUPS.map((group) => {
              const rows = state.items.filter((item) => groupOf(item.time) === group);
              if (rows.length === 0) return null;
              const id = `notifications-${group.replace(' ', '-').toLowerCase()}`;
              return (
                <section key={group} className="flex flex-col gap-1">
                  <h2
                    id={id}
                    className="text-xs font-semibold tracking-wider text-neutral-400 uppercase"
                  >
                    {group}
                  </h2>
                  <ul aria-labelledby={id} className="flex flex-col gap-1">
                    {rows.map((notification) => (
                      <NotificationRow
                        key={notification.id}
                        notification={notification}
                        // By kind, so a test finds the newest row of a kind (W-NOTIF-02).
                        testId={`W-NOTIF-02.row.${notification.kind.replaceAll('_', '-')}`}
                        onOpen={() =>
                          markRead(notification, () =>
                            update((items) => withRead(items, notification.id)),
                          )
                        }
                      />
                    ))}
                  </ul>
                </section>
              );
            })}
            {state.more && (
              <button
                type="button"
                className="self-center rounded-full bg-neutral-800 px-4 py-2 text-sm hover:bg-neutral-700"
                onClick={loadMore}
                disabled={loadingMore}
              >
                {loadingMore ? 'Loading…' : 'Load more'}
              </button>
            )}
          </>
        ))}
    </div>
  );
}
