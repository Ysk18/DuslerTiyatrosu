import { Link } from 'react-router';
import { linkOf, type Notification, timeLabel } from './data.ts';

/** The blue tick next to a name (FR-03.4). */
function Tick() {
  return (
    <span aria-label="Verified" title="Verified" className="text-sky-400">
      ✓
    </span>
  );
}

/**
 * One notification (C-NOTIF-ROW): a link to its target, or a button when there is none to open.
 * Either way, opening it marks it read.
 */
export function NotificationRow({
  notification,
  onOpen,
  testId,
}: {
  notification: Notification;
  /** Called when the row is opened, before the target page shows. */
  onOpen: () => void;
  /** The row's test id, when the page gives one (acceptance tests). */
  testId?: string;
}) {
  const href = linkOf(notification);
  const unread = !notification.read;
  const body = (
    <>
      <span
        aria-hidden="true"
        className={`mt-2 size-2 shrink-0 rounded-full ${unread ? 'bg-rose-500' : 'bg-transparent'}`}
      />
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span
          className={`break-words ${unread ? 'font-semibold text-neutral-50' : 'text-neutral-300'}`}
        >
          {notification.text}
          {notification.actor?.verified && (
            <>
              {' '}
              <Tick />
            </>
          )}
        </span>
        <time dateTime={notification.time} className="text-xs text-neutral-400">
          {timeLabel(notification.time)}
        </time>
      </span>
      {unread && <span className="sr-only">Unread</span>}
    </>
  );
  const styles = `flex w-full items-start gap-3 rounded-lg px-3 py-2 text-left hover:bg-neutral-800 focus-visible:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400 ${unread ? 'bg-neutral-900' : ''}`;
  return (
    <li>
      {href ? (
        <Link to={href} data-row data-testid={testId} className={styles} onClick={onOpen}>
          {body}
        </Link>
      ) : (
        <button type="button" data-row data-testid={testId} className={styles} onClick={onOpen}>
          {body}
        </button>
      )}
    </li>
  );
}
