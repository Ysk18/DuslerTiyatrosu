import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useCurrentUser } from '../../api/session.ts';
import NotFoundPage from '../../app/NotFoundPage.tsx';
import Toast from '../identity/Toast.tsx';
import ActionButton from './ActionButton.tsx';
import ChangeRoleDialog from './ChangeRoleDialog.tsx';
import { useCrumbs } from './crumbs.ts';
import {
  failedLoad,
  formatDay,
  formatLongDay,
  initials,
  paths,
  statusLabel,
  type HistoryEntry,
  type Load,
  type UserRole,
  withArticle,
} from './data.ts';
import History from './History.tsx';
import LiftDialog from './LiftDialog.tsx';
import { Badge, LoadError, RoleBadge, Tick } from './parts.tsx';
import RevokeDialog from './RevokeDialog.tsx';
import SuspendDialog from './SuspendDialog.tsx';
import { accountTypeLabel } from '../identity/verification.ts';

const id = 'W-ADMIN-03';

type Open =
  | null
  | { kind: 'role' }
  | { kind: 'suspend' }
  | { kind: 'revoke' }
  // The suspension as it was when the dialog opened: a re-read must not close the dialog.
  | { kind: 'lift'; suspension: Schemas['ActiveSuspension'] };

interface UserData {
  detail: Schemas['AdminUserDetail'];
  entries: HistoryEntry[];
  /** The last history page read; the history is complete when it held less than a page. */
  page: number;
  complete: boolean;
}

/**
 * W-ADMIN-03: one user (FR-04.3–FR-04.5): who they are, their status, the staff actions on them
 * and their history. Unknown, unverified (pending) and, after a `403`, every user is "Page not
 * found".
 */
export default function UserPage() {
  const { userId = '' } = useParams();
  const me = useCurrentUser();
  const [state, setState] = useState<{ userId: string; load: Load<UserData> }>({
    userId: '',
    load: { kind: 'loading' },
  });
  const [version, setVersion] = useState(0);
  const [more, setMore] = useState<{ loading: boolean; failed: boolean }>({
    loading: false,
    failed: false,
  });
  const [open, setOpen] = useState<Open>(null);
  const [toast, setToast] = useState<{ testId: string; message: string } | null>(null);
  const [roleChanged, setRoleChanged] = useState<UserRole | null>(null);
  // Another user's page starts clean.
  const [shownUser, setShownUser] = useState(userId);
  if (shownUser !== userId) {
    setShownUser(userId);
    setRoleChanged(null);
    setOpen(null);
    setMore({ loading: false, failed: false });
  }
  // Which load a "Show older" answer belongs to: a reload or another user drops it.
  const loadKey = useRef('');
  const olderController = useRef<AbortController | null>(null);
  const load = state.userId === userId ? state.load : { kind: 'loading' as const };
  const username = load.kind === 'ready' ? load.data.detail.user.username : null;
  const mine = load.kind === 'ready' && load.data.detail.user.id === me?.id;
  useCrumbs('Users', ...(username ? [`@${username}${mine ? ' (you)' : ''}`] : []));

  useEffect(() => {
    const controller = new AbortController();
    const signal = controller.signal;
    loadKey.current = `${userId}:${version}`;
    olderController.current?.abort();
    Promise.all([
      api<Schemas['AdminUserDetail']>(paths.user(userId), { signal }),
      api<Schemas['HistoryPage']>(paths.history(userId, 1), { signal }),
    ])
      .then(([detail, history]) =>
        setState({
          userId,
          load: {
            kind: 'ready',
            data: {
              detail,
              entries: history.entries,
              page: 1,
              complete: history.entries.length < history.page_size,
            },
          },
        }),
      )
      .catch((error: unknown) => {
        if (!signal.aborted) setState({ userId, load: failedLoad(error) });
      });
    return () => controller.abort();
  }, [userId, version]);

  /** Reads the user and the first history page again (after an action). */
  const reload = useCallback(() => setVersion((v) => v + 1), []);
  const closeToast = useCallback(() => setToast(null), []);

  async function showOlder(data: UserData) {
    const key = loadKey.current;
    const controller = new AbortController();
    olderController.current = controller;
    setMore({ loading: true, failed: false });
    try {
      const next = await api<Schemas['HistoryPage']>(paths.history(userId, data.page + 1), {
        signal: controller.signal,
      });
      if (loadKey.current !== key) return;
      setState({
        userId,
        load: {
          kind: 'ready',
          data: {
            ...data,
            entries: [...data.entries, ...next.entries],
            page: data.page + 1,
            complete: next.entries.length < next.page_size,
          },
        },
      });
      setMore({ loading: false, failed: false });
    } catch {
      if (loadKey.current === key) setMore({ loading: false, failed: true });
    }
  }

  if (load.kind === 'not-found') return <NotFoundPage />;
  if (load.kind === 'failed') {
    return (
      <LoadError
        testId={`${id}.error`}
        title="This user couldn't be loaded"
        onReload={() => {
          setState({ userId: '', load: { kind: 'loading' } });
          reload();
        }}
      />
    );
  }
  if (load.kind === 'loading') {
    return (
      <p role="status" className="text-neutral-300">
        Loading…
      </p>
    );
  }
  const { detail } = load.data;
  const { user } = detail;
  const staff = user.role !== 'user';
  const actions = (
    <>
      <ActionButton
        testId={`${id}.change-role`}
        label="Change role"
        variant="secondary"
        why={mine ? "You can't change your own role." : undefined}
        onClick={() => setOpen({ kind: 'role' })}
      />
      {detail.suspension ? (
        <ActionButton
          testId={`${id}.lift-suspension`}
          label="Lift suspension"
          variant="secondary"
          onClick={() =>
            detail.suspension && setOpen({ kind: 'lift', suspension: detail.suspension })
          }
        />
      ) : (
        <ActionButton
          testId={`${id}.suspend`}
          label="Suspend"
          variant="danger"
          why={
            mine
              ? "You can't suspend yourself."
              : staff
                ? 'Change their role to User before suspending them.'
                : undefined
          }
          onClick={() => setOpen({ kind: 'suspend' })}
        />
      )}
      {user.verified && (
        <ActionButton
          testId={`${id}.revoke-blue-tick`}
          label="Revoke blue tick"
          variant="danger"
          onClick={() => setOpen({ kind: 'revoke' })}
        />
      )}
    </>
  );
  return (
    <div className="flex flex-col gap-6">
      {roleChanged && (
        <div
          role="status"
          data-testid="W-ADMIN-04.role-changed"
          className="flex items-center gap-3 rounded-lg border border-emerald-900 bg-emerald-950 px-4 py-2.5 text-sm"
        >
          <span className="flex-1">
            @{user.username} is now {withArticle(roleChanged)}. It applies from their next request.
          </span>
        </div>
      )}
      <UserHead detail={detail} actions={actions} />
      <History
        entries={load.data.entries}
        registeredAt={detail.user.registered_at}
        complete={load.data.complete}
        loadingMore={more.loading}
        moreFailed={more.failed}
        onMore={() => void showOlder(load.data)}
      />
      {open?.kind === 'role' && (
        <ChangeRoleDialog
          user={user}
          onStale={reload}
          onClose={() => setOpen(null)}
          onChanged={(role) => {
            setOpen(null);
            setRoleChanged(role);
            reload();
          }}
        />
      )}
      {open?.kind === 'suspend' && (
        <SuspendDialog
          user={user}
          onStale={reload}
          onClose={() => setOpen(null)}
          onSuspended={(endsAt) => {
            setOpen(null);
            setRoleChanged(null);
            setToast({
              testId: 'W-ADMIN-05.toast',
              message: endsAt
                ? `@${user.username} is suspended until ${formatLongDay(endsAt)}.`
                : `@${user.username} is suspended until an admin lifts it.`,
            });
            reload();
          }}
        />
      )}
      {open?.kind === 'lift' && (
        <LiftDialog
          user={user}
          onStale={reload}
          suspension={open.suspension}
          onClose={() => setOpen(null)}
          onLifted={() => {
            setOpen(null);
            setToast({
              testId: 'W-ADMIN-06.toast',
              message: `The suspension for @${user.username} is lifted.`,
            });
            reload();
          }}
        />
      )}
      {open?.kind === 'revoke' && (
        <RevokeDialog
          user={user}
          onStale={reload}
          onClose={() => setOpen(null)}
          onRevoked={() => {
            setOpen(null);
            setToast({
              testId: 'W-ADMIN-07.toast',
              message: `The blue tick for @${user.username} is removed.`,
            });
            reload();
          }}
        />
      )}
      {toast && <Toast testId={toast.testId} message={toast.message} onDone={closeToast} />}
    </div>
  );
}

/** The user's header: name, badges, facts, View cinema and the staff actions. */
export function UserHead({
  detail,
  actions,
}: {
  detail: Schemas['AdminUserDetail'];
  actions: ReactNode;
}) {
  const { user, suspension, verification } = detail;
  const status = suspension
    ? suspension.ends_at
      ? `Suspended until ${formatLongDay(suspension.ends_at)}`
      : 'Suspended until lifted'
    : 'Active';
  return (
    <div
      data-testid={id}
      className="flex items-start gap-5 rounded-xl border border-neutral-800 bg-neutral-900 p-5"
    >
      <span
        aria-hidden="true"
        className="grid h-[72px] w-[72px] flex-none place-items-center rounded-full bg-sky-800 text-2xl font-black"
      >
        {initials(user.username)}
      </span>
      <div className="flex min-w-0 flex-1 flex-col gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <h1 className="text-2xl font-bold">@{user.username}</h1>
          {user.verified && <Tick />}
          <RoleBadge role={user.role} />
          {user.verified && <Badge kind="verified">Verified</Badge>}
          <Badge kind={suspension ? 'suspended' : 'active'}>{statusLabel(user)}</Badge>
        </div>
        <dl className="grid grid-cols-[repeat(4,auto)] justify-start gap-x-7 gap-y-1">
          <Fact name="Username">@{user.username}</Fact>
          <Fact name="E-mail">{user.email}</Fact>
          <Fact name="Registered">{formatDay(user.registered_at)}</Fact>
          <Fact name="Status">{status}</Fact>
          {verification && (
            <Fact name="Verified">
              {accountTypeLabel(verification.account_type)} · since {formatDay(verification.since)}
            </Fact>
          )}
        </dl>
        <a
          href={`/u/${encodeURIComponent(user.username)}`}
          target="_blank"
          rel="noopener noreferrer"
          className="self-start text-sm font-semibold text-rose-300 hover:underline"
        >
          View cinema <span aria-hidden="true">↗</span>
          <span className="sr-only">(opens in a new tab)</span>
        </a>
      </div>
      {actions && <div className="flex w-60 flex-none flex-col gap-2">{actions}</div>}
    </div>
  );
}

function Fact({ name, children }: { name: string; children: ReactNode }) {
  const nameId = useId();
  return (
    <div className="flex flex-col gap-0.5">
      <dt id={nameId} className="font-mono text-[10px] tracking-widest text-neutral-400 uppercase">
        {name}
      </dt>
      <dd aria-labelledby={nameId} className="text-sm">
        {children}
      </dd>
    </div>
  );
}
