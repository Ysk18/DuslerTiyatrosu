import type { Schemas } from '@solaris/api-types';
import { api } from '../../api/client.ts';
import type { Notification } from './data.ts';
import { setUnread } from './store.ts';

/** Reads the unread counter from the server and shows it (FR-12.4). */
export function refreshUnread() {
  api<Schemas['UnreadCount']>('/api/notifications/unread')
    .then((answer) => setUnread(answer.unread))
    .catch(() => {});
}

/**
 * Marks `notification` read on the server, then reads the counter again (FR-12.4). The answer
 * is not awaited by the caller: opening the target does not wait for it.
 *
 * The counter is set, never lowered by one: the server also sends `notification.read` with the
 * new counter to every connection of the user, this tab's own included, and that frame can come
 * before this answer. Lowering it again here would count the same read twice.
 */
export function markRead(notification: Notification, onRead: () => void) {
  if (notification.read) return;
  api(`/api/notifications/${encodeURIComponent(notification.id)}/read`, { method: 'POST' })
    .then(() => {
      onRead();
      refreshUnread();
    })
    .catch(() => {});
}
