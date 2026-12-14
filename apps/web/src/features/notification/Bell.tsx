import { type KeyboardEvent, useCallback, useEffect, useId, useRef, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { useLive } from '../../api/live.ts';
import { useSession } from '../../api/session.ts';
import {
  LATEST,
  linkOf,
  type Notification,
  type NotificationPage,
  notificationFrame,
  withArrived,
  withRead,
  withoutDeleted,
} from './data.ts';
import { NotificationRow } from './parts.tsx';
import { markRead, refreshUnread } from './read.ts';
import { setUnread, useUnread } from './store.ts';

/** How long the live arrival toast stays (W-NOTIF-02.live-arrival). */
const TOAST_MS = 6000;
const BASE_TITLE = 'Solaris';

/**
 * W-NOTIF-01, the bell in the header (C-BELL, FR-12.9): the unread counter, a dropdown with the
 * latest five, and a toast when one arrives live. Only for a signed-in user.
 */
export default function Bell() {
  const session = useSession();
  return session.status === 'authenticated' ? <SignedInBell /> : null;
}

function SignedInBell() {
  const unread = useUnread();
  const [open, setOpen] = useState(false);
  const [rows, setRows] = useState<Notification[] | null>(null);
  const [toast, setToast] = useState<{ notification: Notification; key: number } | null>(null);
  // One function for the whole life of the bell: the toast's 6 s timer restarts when it changes.
  const closeToast = useCallback(() => setToast(null), []);
  const button = useRef<HTMLButtonElement>(null);
  const area = useRef<HTMLDivElement>(null);
  const panelId = useId();

  const loadRows = useCallback(() => {
    api<NotificationPage>('/api/notifications?page=1')
      .then((answer) => {
        setRows(answer.items.slice(0, LATEST));
        setUnread(answer.unread);
      })
      .catch(() => setRows([]));
  }, []);

  useEffect(refreshUnread, []);
  useEffect(() => {
    if (open) loadRows();
  }, [open, loadRows]);

  // The tab shows the counter too: "(4) Solaris". The bell owns `document.title` for now and
  // puts it back to "Solaris" when it goes. No page sets its own title yet; the first one that
  // does should move this into a small title helper in src/app that keeps the "(n)" prefix, so
  // the two don't overwrite each other.
  useEffect(() => {
    document.title = unread ? `(${unread}) ${BASE_TITLE}` : BASE_TITLE;
  }, [unread]);
  useEffect(
    () => () => {
      document.title = BASE_TITLE;
    },
    [],
  );

  // A click outside the bell and its dropdown closes it.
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
      // The counter stays; the user can try again.
    }
  }

  const opened = (notification: Notification) => {
    close(false);
    markRead(notification, () =>
      setRows((current) => current && withRead(current, notification.id)),
    );
  };

  const label = unread ? `Notifications, ${unread} unread` : 'Notifications';

  return (
    <div ref={area} data-testid="W-NOTIF-01" className="relative" onKeyDown={onKeyDown}>
      <button
        ref={button}
        type="button"
        data-testid="W-NOTIF-01.bell"
        aria-label={label}
        aria-expanded={open}
        aria-controls={panelId}
        className="relative rounded-full p-2 text-neutral-200 hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
        onClick={() => setOpen((current) => !current)}
      >
        <span aria-hidden="true">🔔</span>
        {unread ? (
          <span
            aria-hidden="true"
            data-testid="W-NOTIF-01.count"
            className="absolute -top-0.5 -right-0.5 min-w-5 rounded-full bg-rose-600 px-1 text-center text-xs font-bold text-white"
          >
            {unread > 99 ? '99+' : unread}
          </span>
        ) : null}
      </button>
      {open && (
        <section
          id={panelId}
          data-testid="W-NOTIF-01.panel"
          aria-label="Latest notifications"
          className="absolute right-0 z-20 mt-2 flex w-[min(22rem,calc(100vw-2rem))] flex-col gap-2 rounded-xl border border-neutral-800 bg-neutral-950 p-3 shadow-xl"
        >
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-bold">Notifications</h2>
            {unread ? (
              <button
                type="button"
                data-testid="W-NOTIF-01.mark-all-read"
                className="text-sm text-rose-300 hover:underline"
                onClick={markAllRead}
              >
                Mark all as read
              </button>
            ) : null}
          </div>
          {rows === null ? (
            <p className="p-2 text-sm text-neutral-400">Loading…</p>
          ) : rows.length === 0 ? (
            <p className="p-2 text-sm text-neutral-400">You're all caught up</p>
          ) : (
            <ul className="flex flex-col gap-1">
              {rows.map((notification) => (
                <NotificationRow
                  key={notification.id}
                  notification={notification}
                  // By kind, as on the notifications page: the newest row of a kind (W-NOTIF-01).
                  testId={`W-NOTIF-01.row.${notification.kind.replaceAll('_', '-')}`}
                  onOpen={() => opened(notification)}
                />
              ))}
            </ul>
          )}
          <Link
            to="/notifications"
            data-testid="W-NOTIF-01.see-all"
            className="self-center text-sm text-rose-300 hover:underline"
            onClick={() => close(false)}
          >
            See all
          </Link>
        </section>
      )}
      {toast && (
        <Toast
          key={toast.key}
          notification={toast.notification}
          onClose={closeToast}
          onOpen={() => {
            setToast(null);
            markRead(toast.notification, () =>
              setRows((current) => current && withRead(current, toast.notification.id)),
            );
          }}
        />
      )}
    </div>
  );
}

/**
 * The live arrival toast: bottom right for 6 s, paused while hovered or focused; it opens the
 * target, ✕ dismisses it. Polite to screen readers; no motion, so nothing to reduce.
 */
function Toast({
  notification,
  onClose,
  onOpen,
}: {
  notification: Notification;
  onClose: () => void;
  onOpen: () => void;
}) {
  const [paused, setPaused] = useState(false);
  useEffect(() => {
    if (paused) return;
    const timer = setTimeout(onClose, TOAST_MS);
    return () => clearTimeout(timer);
  }, [paused, onClose]);
  const href = linkOf(notification);
  return (
    <div
      role="status"
      aria-live="polite"
      aria-label="New notification"
      className="fixed right-4 bottom-4 z-30 flex w-[min(22rem,calc(100vw-2rem))] items-start gap-2 rounded-xl border border-neutral-700 bg-neutral-900 p-3 text-sm shadow-xl"
      onMouseEnter={() => setPaused(true)}
      onMouseLeave={() => setPaused(false)}
      onFocus={() => setPaused(true)}
      onBlur={() => setPaused(false)}
    >
      {href ? (
        <Link to={href} className="flex-1 hover:underline" onClick={onOpen}>
          {notification.text}
        </Link>
      ) : (
        <p className="flex-1">{notification.text}</p>
      )}
      <button
        type="button"
        aria-label="Dismiss"
        className="text-neutral-400 hover:text-neutral-100"
        onClick={onClose}
      >
        ✕
      </button>
    </div>
  );
}
