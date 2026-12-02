import { api } from '../../api/client.ts';
import type { Notification } from './data.ts';
import { setUnread } from './store.ts';

/**
 * Marks `notification` read on the server and lowers the shared counter (FR-12.4). The answer
 * is not awaited by the caller: opening the target does not wait for it.
 */
export function markRead(notification: Notification, onRead: () => void) {
  if (notification.read) return;
  api(`/api/notifications/${encodeURIComponent(notification.id)}/read`, { method: 'POST' })
    .then(() => {
      setUnread((current) => current - 1);
      onRead();
    })
    .catch(() => {});
}
