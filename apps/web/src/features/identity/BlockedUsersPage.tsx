import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import Dialog from './Dialog.tsx';
import { copy } from './rules.ts';
import { safetyCopy, unblockedToast, useSafetyAction, waitingLabel } from './safety.ts';
import { buttonStyles } from './styles.ts';
import Toast from './Toast.tsx';

type Blocked = Schemas['BlockedUser'];

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** "3 Nov 2026" in the device's time zone (`design/copy.md`); `Intl` writes "Sept" for September. */
function blockedOn(at: string): string {
  const date = new Date(at);
  return `${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

/**
 * W-SAFETY-01 · Blocked users (FR-02.7): the users the caller blocked, newest first, 50 a page
 * (`GET /api/users/me/blocks?page=`), each with Unblock after a confirmation (`.unblock`).
 * Pages are read by number, so after an unblock the next page may repeat a user: rows are kept
 * once per id.
 */
export default function BlockedUsersPage() {
  const [items, setItems] = useState<Blocked[]>([]);
  // The page to read; Load more moves it on, Try again (`attempt`) reads it again.
  const [pageNumber, setPageNumber] = useState(1);
  const [attempt, setAttempt] = useState(0);
  const [status, setStatus] = useState<'loading' | 'failed' | 'ready'>('loading');
  const [hasMore, setHasMore] = useState(false);
  const [unblocking, setUnblocking] = useState<Blocked | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const clearToast = useCallback(() => setToast(null), []);

  useEffect(() => {
    let current = true;
    api<Schemas['BlockedPage']>(`/api/users/me/blocks?page=${pageNumber}`).then(
      (page) => {
        if (!current) return;
        setItems((shown) => [
          ...shown,
          ...page.items.filter((item) => !shown.some((other) => other.id === item.id)),
        ]);
        setHasMore(page.has_more);
        setStatus('ready');
      },
      () => current && setStatus('failed'),
    );
    return () => {
      current = false;
    };
  }, [pageNumber, attempt]);

  return (
    <section data-testid="W-SAFETY-01" className="flex flex-col gap-6">
      <h1 className="text-4xl font-extrabold uppercase">Blocked users</h1>
      <p className="text-neutral-300">
        People you block can't see your cinema, reviews or messages, and you won't see theirs. They
        aren't told.
      </p>
      {status === 'ready' && items.length === 0 && (
        <p data-testid="W-SAFETY-01.empty" className="text-neutral-400">
          {safetyCopy.noBlocks}
        </p>
      )}
      {items.length > 0 && (
        <ul className="flex flex-col divide-y divide-neutral-800 rounded-xl bg-neutral-900 ring-1 ring-neutral-800">
          {items.map((item) => (
            <li
              key={item.id}
              data-testid="W-SAFETY-01.blocked-user"
              className="flex flex-wrap items-center justify-between gap-3 p-4 [overflow-wrap:anywhere]"
            >
              <span className="font-semibold">@{item.username}</span>
              <span className="flex items-center gap-4">
                <span className="text-sm text-neutral-400">
                  Blocked <time dateTime={item.blocked_at}>{blockedOn(item.blocked_at)}</time>
                </span>
                <button
                  type="button"
                  data-testid="W-SAFETY-01.unblock"
                  aria-label={`Unblock @${item.username}`}
                  onClick={() => setUnblocking(item)}
                  className={buttonStyles.small}
                >
                  Unblock
                </button>
              </span>
            </li>
          ))}
        </ul>
      )}
      {status === 'loading' && <p className="text-neutral-400">Loading…</p>}
      {status === 'failed' && (
        <div role="alert" className="flex flex-wrap items-center gap-3 text-orange-300">
          {copy.failed}
          <button
            type="button"
            onClick={() => {
              setStatus('loading');
              setAttempt((n) => n + 1);
            }}
            className="font-semibold underline underline-offset-4"
          >
            Try again
          </button>
        </div>
      )}
      {status === 'ready' && hasMore && (
        <button
          type="button"
          data-testid="W-SAFETY-01.load-more"
          onClick={() => {
            setStatus('loading');
            setPageNumber((n) => n + 1);
          }}
          className={`${buttonStyles.secondary} self-start`}
        >
          Load more
        </button>
      )}
      {unblocking && (
        <UnblockDialog
          user={unblocking}
          onClose={() => setUnblocking(null)}
          onUnblocked={() => {
            setItems((shown) => shown.filter((item) => item.id !== unblocking.id));
            setUnblocking(null);
            setToast(unblockedToast(unblocking.username));
          }}
        />
      )}
      {toast && <Toast testId="W-SAFETY-01.toast" message={toast} onDone={clearToast} />}
    </section>
  );
}

/** W-SAFETY-01.unblock: the confirmation before `DELETE /api/users/me/blocks/{id}`. */
function UnblockDialog({
  user,
  onClose,
  onUnblocked,
}: {
  user: Blocked;
  onClose: () => void;
  onUnblocked: () => void;
}) {
  const action = useSafetyAction();

  async function unblock() {
    const done = await action.run(() =>
      api(`/api/users/me/blocks/${encodeURIComponent(user.id)}`, { method: 'DELETE' }),
    );
    if (done) onUnblocked();
  }

  return (
    <Dialog
      testId="W-SAFETY-01.unblock-dialog"
      title={`Unblock @${user.username}?`}
      onClose={onClose}
    >
      <p className="text-neutral-300">{safetyCopy.unblockText}</p>
      {action.error && (
        <p role="alert" className="text-sm text-orange-300">
          {action.error}
        </p>
      )}
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        <button type="button" onClick={onClose} className={buttonStyles.small}>
          Cancel
        </button>
        <button
          type="button"
          data-testid="W-SAFETY-01.confirm-unblock"
          disabled={action.busy || action.wait > 0}
          onClick={() => void unblock()}
          className={`${buttonStyles.primary} h-10`}
        >
          {waitingLabel('Unblock', action.wait)}
        </button>
      </div>
    </Dialog>
  );
}
