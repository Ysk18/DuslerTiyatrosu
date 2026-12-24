import { setUnreadCount } from './pageTitle.ts';
import { type KeyboardEvent, useCallback, useEffect, useId, useRef, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../api/client.ts';
import { useLive } from '../api/live.ts';
import {
  Bell,
  Button,
  cx,
  NotifLead,
  NotifRow,
  tmdbImage,
  Toast,
  useMediaQuery,
} from '../design/index.ts';
import {
  KIND_ICONS,
  LATEST,
  linkOf,
  type Notification,
  type NotificationPage,
  textRuns,
  notificationFrame,
  relativeTime,
  withArrived,
  withRead,
  withoutDeleted,
} from '../notifications/data.ts';
import { markRead, refreshUnread } from '../notifications/read.ts';
import { setUnread, useUnread } from '../notifications/store.ts';
import { paths } from './paths.ts';

/** One notification as a row (C-NOTIF-ROW), in the dropdown here and on W-NOTIF-02. */
export function NotificationRow({
  notification,
  onOpen,
  testId,
  size = 'm',
}: {
  notification: Notification;
  onOpen: () => void;
  testId?: string;
  size?: 's' | 'm';
}) {
  return (
    <NotifRow
      text={notification.text}
      parts={textRuns(notification)}
      poster={tmdbImage(notification.poster_path, 'w92')}
      actor={notification.actor}
      icon={KIND_ICONS[notification.kind] ?? 'notifications'}
      time={{ label: relativeTime(notification.time), iso: notification.time }}
      read={notification.read}
      href={linkOf(notification)}
      onOpen={onOpen}
      testId={testId}
      size={size}
    />
  );
}

/**
 * W-NOTIF-01 · the bell of the shell (C-BELL) with the dropdown of the latest five, "Mark all as
 * read", "See all", and the live arrival toast (FR-12.9). The counter is also in the tab title.
 * On phones and tablets (`asLink`) the bell opens the notifications page instead.
 */
export default function ShellBell({
  asLink = false,
  placement = 'below',
}: {
  asLink?: boolean;
  /** `side`: at the sidebar's foot, the dropdown opens beside it, upwards. */
  placement?: 'below' | 'side';
}) {
  const unread = useUnread();
  const [open, setOpen] = useState(false);
  const [rows, setRows] = useState<Notification[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [toast, setToast] = useState<{ notification: Notification; key: number } | null>(null);
  const closeToast = useCallback(() => setToast(null), []);
  const hovers = useMediaQuery('(hover: hover)');
  const button = useRef<HTMLButtonElement>(null);
  const area = useRef<HTMLDivElement>(null);
  const panelId = useId();

  const loadRows = useCallback(() => {
    api<NotificationPage>('/api/notifications?page=1')
      .then((answer) => {
        setFailed(false);
        setRows(answer.items.slice(0, LATEST));
        setUnread(answer.unread);
      })
      .catch(() => setFailed(true));
  }, []);

  useEffect(refreshUnread, []);
  useEffect(() => {
    if (open) loadRows();
  }, [open, loadRows]);

  // The count prefixes the page's own title (RR-026).
  useEffect(() => setUnreadCount(unread ?? 0), [unread]);
  useEffect(() => () => setUnreadCount(0), []);

  useEffect(() => {
    if (!open) return;
    const close = (event: MouseEvent) => {
      if (!area.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', close);
    return () => document.removeEventListener('mousedown', close);
  }, [open]);

  useLive({
    frame: (raw) => {
      const frame = notificationFrame(raw);
      if (!frame) return;
      setUnread(frame.data.unread);
      if (frame.type === 'notification.read') {
        setRows((current) => current && withRead(current, frame.data.id));
      } else if (frame.type === 'notification.deleted') {
        setRows((current) => current && withoutDeleted(current, frame.data.ids));
      } else {
        const arrived = frame.data.notification;
        setRows((current) => current && withArrived(current, arrived).slice(0, LATEST));
        setToast((current) => ({ notification: arrived, key: (current?.key ?? 0) + 1 }));
      }
    },
    resync: () => {
      refreshUnread();
      if (open) loadRows();
    },
  });

  const close = (focusBell: boolean) => {
    setOpen(false);
    if (focusBell) button.current?.focus();
  };

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      close(true);
      return;
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    const items = [...(area.current?.querySelectorAll<HTMLElement>('[data-row]') ?? [])];
    if (items.length === 0) return;
    event.preventDefault();
    const at = items.indexOf(document.activeElement as HTMLElement);
    const next =
      event.key === 'ArrowDown'
        ? Math.min(items.length - 1, at + 1)
        : at === -1
          ? items.length - 1
          : Math.max(0, at - 1);
    items[next]?.focus();
  }

  async function markAllRead() {
    try {
      await api('/api/notifications/read-all', { method: 'POST' });
      setUnread(0);
      setRows((current) => current && withRead(current, null));
    } catch {
      // The counter stays; the next opening reads it again.
    }
  }

  const opened = (notification: Notification) => {
    close(false);
    markRead(notification, () =>
      setRows((current) => current && withRead(current, notification.id)),
    );
  };

  const arrived = toast?.notification;
  const target = arrived ? linkOf(arrived) : null;
  const words =
    arrived &&
    textRuns(arrived).map((run, index) =>
      run.strong ? (
        <strong key={index} className="font-bold text-text-primary">
          {run.text}
        </strong>
      ) : (
        run.text
      ),
    );
  // W-NOTIF-02.live-arrival: who it is about, the name in bold, and that it waits for a reader.
  const arrival = toast && arrived && (
    <Toast
      key={toast.key}
      label="New notification"
      placement="corner"
      onDismiss={closeToast}
      leading={
        <NotifLead
          poster={tmdbImage(arrived.poster_path, 'w92')}
          actor={arrived.actor}
          icon={KIND_ICONS[arrived.kind]}
        />
      }
    >
      <span className="flex flex-col gap-0.5 text-text-secondary">
        {target ? (
          <Link
            to={target}
            className="hover:underline"
            onClick={() => {
              setToast(null);
              markRead(arrived, () =>
                setRows((current) => current && withRead(current, arrived.id)),
              );
            }}
          >
            {words}
          </Link>
        ) : (
          <span>{words}</span>
        )}
        <span className="type-label-m font-regular text-text-tertiary">
          {hovers ? 'Just now · paused while you hover' : 'Just now'}
        </span>
      </span>
    </Toast>
  );

  if (asLink) {
    return (
      <div data-testid="W-NOTIF-01">
        <Bell count={unread} variant="appBar" to={paths.notifications()} />
        {arrival}
      </div>
    );
  }

  return (
    <div ref={area} data-testid="W-NOTIF-01" className="relative" onKeyDown={onKeyDown}>
      <Bell
        count={unread}
        buttonRef={button}
        expanded={open}
        controls={panelId}
        onClick={() => setOpen((current) => !current)}
      />
      {open && (
        <section
          id={panelId}
          data-testid="W-NOTIF-01.panel"
          aria-label="Latest notifications"
          className={cx(
            'absolute z-40 flex enter-menu w-95 max-w-[calc(100vw-var(--spacing)*4)] flex-col overflow-hidden rounded-ticket border border-outline-subtle bg-surface-3 shadow-2',
            placement === 'side'
              ? 'bottom-0 left-full ml-3 origin-bottom-left'
              : 'top-full right-0 mt-2 origin-top-right',
          )}
        >
          <div className="flex items-center justify-between gap-2 border-b border-outline-subtle px-4 py-3">
            <h2 className="type-display-s text-text-primary">Notifications</h2>
            {unread ? (
              <span className="ml-auto flex items-center gap-3">
                <span
                  data-testid="W-NOTIF-01.unread"
                  className="type-mono-s text-text-secondary uppercase"
                >
                  {unread} unread
                </span>
                <button
                  type="button"
                  data-testid="W-NOTIF-01.mark-all-read"
                  className="min-h-9 rounded-s px-1 type-label-l text-accent-text underline underline-offset-2"
                  onClick={markAllRead}
                >
                  Mark all as read
                </button>
              </span>
            ) : null}
          </div>
          <div className="max-h-[min(var(--spacing)*120,70dvh)] overflow-y-auto p-2">
            {rows === null && failed ? (
              <div role="alert" className="flex flex-col items-center gap-3 px-3 py-6 text-center">
                <p className="type-body-m text-text-secondary">Couldn't load this.</p>
                <Button
                  size="s"
                  testId="W-NOTIF-01.try-again"
                  onClick={() => {
                    setFailed(false);
                    loadRows();
                  }}
                >
                  Try again
                </Button>
              </div>
            ) : rows === null ? (
              <p role="status" className="px-3 py-4 type-body-m text-text-tertiary">
                Loading…
              </p>
            ) : rows.length === 0 ? (
              <p className="px-3 py-4 type-body-m text-text-tertiary">You're all caught up</p>
            ) : (
              <ul className="flex flex-col gap-0.5">
                {rows.map((notification) => (
                  <NotificationRow
                    key={notification.id}
                    size="s"
                    notification={notification}
                    testId={`W-NOTIF-01.row.${notification.kind.replaceAll('_', '-')}`}
                    onOpen={() => opened(notification)}
                  />
                ))}
              </ul>
            )}
          </div>
          <Link
            to={paths.notifications()}
            data-testid="W-NOTIF-01.see-all"
            className={cx(
              'flex h-11 items-center justify-center border-t border-outline-subtle type-label-l text-accent-text hover:bg-surface-2',
            )}
            onClick={() => close(false)}
          >
            See all
          </Link>
        </section>
      )}
      {arrival}
    </div>
  );
}
