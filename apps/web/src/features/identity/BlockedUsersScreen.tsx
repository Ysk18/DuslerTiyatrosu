import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import {
  Button,
  Confirmation,
  EmptyState,
  ErrorState,
  Icon,
  Skeleton,
  useToast,
  useRetryWhenOnline,
} from '../../design/index.ts';
import { SettingsPage } from './ui.tsx';

type Blocked = Schemas['BlockedUser'];

/** `GET /api/users/me/blocks` answers 50 users a page. */
const PAGE_SIZE = 50;

const DAY = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });

/**
 * W-SAFETY-01 · Blocked users (FR-02.7): the users the caller blocked, newest first, 50 a page,
 * each with Unblock after a confirmation (`.unblock`). A blocked user's cinema is hidden from the
 * caller too, so the names are plain text, not links. The server pages by offset, so an unblock
 * moves later users up a page: Load more reads the page that holds the first user not shown yet,
 * and rows are kept once per id. After an unblock the focus moves to the heading (the row is
 * gone).
 */
export default function BlockedUsersScreen() {
  const toast = useToast();
  const [items, setItems] = useState<Blocked[]>([]);
  // A new object for every read, so the same page can be read again (Try again).
  const [request, setRequest] = useState({ page: 1 });
  const [status, setStatus] = useState<'loading' | 'failed' | 'ready'>('loading');
  const [hasMore, setHasMore] = useState(false);
  // A page that added nobody (blocks made elsewhere pushed rows down): never read it again.
  const [stalledAt, setStalledAt] = useState(0);
  const [unblocking, setUnblocking] = useState<Blocked | null>(null);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const list = useRef<HTMLDivElement>(null);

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
  useRetryWhenOnline(status === 'failed', () => {
    setStatus('loading');
    setRequest((shown) => ({ ...shown }));
  });

  function loadMore() {
    setStatus('loading');
    setRequest({ page: Math.max(Math.floor(items.length / PAGE_SIZE) + 1, stalledAt + 1) });
  }

  async function unblock(user: Blocked) {
    setBusy(true);
    setProblem(null);
    try {
      await api(`/api/users/me/blocks/${encodeURIComponent(user.id)}`, { method: 'DELETE' });
      setItems((shown) => shown.filter((item) => item.id !== user.id));
      setUnblocking(null);
      toast.show({ message: `@${user.username} is unblocked.`, testId: 'W-SAFETY-01.toast' });
      list.current?.closest('section')?.querySelector<HTMLElement>('h1')?.focus();
    } catch {
      setProblem("Couldn't unblock. Try again.");
    } finally {
      setBusy(false);
    }
  }

  const empty = status === 'ready' && items.length === 0 && !hasMore;
  return (
    <SettingsPage
      testId="W-SAFETY-01"
      title="Blocked users"
      busy={status === 'loading'}
      intro="People you block can't see your cinema, reviews or messages, and you won't see theirs. They aren't told."
    >
      <div ref={list} className="flex flex-col gap-4">
        {empty && (
          <EmptyState
            testId="W-SAFETY-01.empty"
            icon="person_off"
            title="You haven't blocked anyone."
          />
        )}
        {items.length > 0 && (
          <ul className="flex flex-col divide-y divide-surface-0 overflow-hidden rounded-l bg-surface-1">
            {items.map((item) => (
              <li
                key={item.id}
                data-testid="W-SAFETY-01.blocked-user"
                className="flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3"
              >
                <Icon name="person_off" size={22} className="text-text-secondary" />
                <span className="min-w-0 flex-1 basis-32 type-title-m text-text-primary [overflow-wrap:anywhere]">
                  @{item.username}
                </span>
                <span className="type-body-m text-text-secondary">
                  Blocked{' '}
                  <time dateTime={item.blocked_at}>{DAY.format(new Date(item.blocked_at))}</time>
                </span>
                <Button
                  size="s"
                  testId="W-SAFETY-01.unblock"
                  aria-label={`Unblock @${item.username}`}
                  onClick={() => {
                    setProblem(null);
                    setUnblocking(item);
                  }}
                >
                  Unblock
                </Button>
              </li>
            ))}
          </ul>
        )}
        {status === 'loading' && (
          <div className="flex flex-col gap-2">
            <Skeleton shape="row" />
            <Skeleton shape="row" />
            <Skeleton shape="row" />
          </div>
        )}
        {status === 'failed' && (
          <ErrorState
            testId="W-SAFETY-01.error"
            onRetry={() => {
              setStatus('loading');
              setRequest((now) => ({ ...now }));
            }}
          />
        )}
        {status === 'ready' && hasMore && (
          <Button testId="W-SAFETY-01.load-more" onClick={loadMore} className="self-center">
            Load more
          </Button>
        )}
      </div>
      {unblocking && (
        <Confirmation
          testId="W-SAFETY-01.unblock-dialog"
          title={`Unblock @${unblocking.username}?`}
          text="They'll be able to find your cinema and contact you again, as your privacy settings allow."
          confirmLabel="Unblock"
          busy={busy}
          onConfirm={() => void unblock(unblocking)}
          onCancel={() => setUnblocking(null)}
          confirm={{ testId: 'W-SAFETY-01.confirm-unblock' }}
        >
          {problem && (
            <p role="alert" className="type-body-m text-danger-text">
              {problem}
            </p>
          )}
        </Confirmation>
      )}
    </SettingsPage>
  );
}
