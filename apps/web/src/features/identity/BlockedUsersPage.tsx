import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import Dialog from './Dialog.tsx';
import { copy } from './rules.ts';
import { safetyCopy, unblockedToast, useSafetyAction, waitingLabel } from './safety.ts';
import { buttonStyles } from './styles.ts';
import Toast from './Toast.tsx';

type Blocked = Schemas['BlockedUser'];

/** `GET /api/users/me/blocks` answers 50 users a page. */
const PAGE_SIZE = 50;

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** "3 Nov 2026" in the device's time zone (`design/copy.md`); `Intl` writes "Sept" for September. */
function blockedOn(at: string): string {
  const date = new Date(at);
  return `${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

/**
 * W-SAFETY-01 · Blocked users (FR-02.7): the users the caller blocked, newest first, 50 a page
 * (`GET /api/users/me/blocks?page=`), each with Unblock after a confirmation (`.unblock`).
 * The server pages by offset, so an unblock moves later users up a page: Load more reads the
 * page that holds the first user not shown yet (from the number of rows still shown), and rows
 * are kept once per id. After an unblock the focus moves to the heading (the row is gone).
 */
export default function BlockedUsersPage() {
  const [items, setItems] = useState<Blocked[]>([]);
  // A new object for every read, so the same page can be read again (Try again, after an unblock).
  const [request, setRequest] = useState({ page: 1 });
  const [status, setStatus] = useState<'loading' | 'failed' | 'ready'>('loading');
  const [hasMore, setHasMore] = useState(false);
  // A page that added nobody (blocks made elsewhere pushed rows down): never read it again.
  const [stalledAt, setStalledAt] = useState(0);
  const [unblocking, setUnblocking] = useState<Blocked | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const clearToast = useCallback(() => setToast(null), []);
  const heading = useRef<HTMLHeadingElement>(null);
  // Set by an unblock: the next render moves the focus to the heading (its row is gone).
  const focusHeading = useRef(false);

  useEffect(() => {
    let current = true;
    api<Schemas['BlockedPage']>(`/api/users/me/blocks?page=${request.page}`).then(
      (page) => {
        if (!current) return;
        setItems((shown) => {
          const added = page.items.filter((item) => !shown.some((other) => other.id === item.id));
          if (added.length === 0 && page.has_more) setStalledAt(request.page);
          return [...shown, ...added];
        });
        setHasMore(page.has_more);
        setStatus('ready');
      },
      () => current && setStatus('failed'),
    );
    return () => {
      current = false;
    };
  }, [request]);

  useEffect(() => {
    if (!focusHeading.current) return;
    focusHeading.current = false;
    heading.current?.focus();
  });

  function loadMore() {
    setStatus('loading');
    setRequest({ page: Math.max(Math.floor(items.length / PAGE_SIZE) + 1, stalledAt + 1) });
  }

  return (
    <section data-testid="W-SAFETY-01" className="flex flex-col gap-6">
      <h1
        ref={heading}
        tabIndex={-1}
        className="text-4xl font-extrabold uppercase focus:outline-none"
      >
        Blocked users
      </h1>
      <p className="text-neutral-300">
        People you block can't see your cinema, reviews or messages, and you won't see theirs. They
        aren't told.
      </p>
      {status === 'ready' && items.length === 0 && !hasMore && (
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
              setRequest((last) => ({ ...last }));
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
          onClick={loadMore}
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
            focusHeading.current = true;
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
