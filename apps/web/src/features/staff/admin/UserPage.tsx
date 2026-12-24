import type { Schemas } from '@solaris/api-types';
import { type ReactNode, type Ref, useEffect, useRef, useState } from 'react';
import { useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { useCurrentUser } from '../../../api/session.ts';
import {
  Avatar,
  Banner,
  BlueTick,
  Button,
  Icon,
  NotFound,
  StatusBadge,
  UserLink,
  useToast,
} from '../../../design/index.ts';
import {
  ACCOUNT_TYPES,
  type AdminUser,
  deciderLine,
  formatDateTime,
  formatDay,
  formatLongDay,
  type HistoryEntry,
  paths,
  ROLE_LABELS,
  roleChangedText,
  statusLabel,
  type UserRole,
} from '../adminData.ts';
import { useCrumbs } from '../crumbs.ts';
import { useLoad } from '../load.ts';
import {
  BlockedButton,
  Facts,
  LoadingRows,
  SectionTitle,
  StaffError,
  StaffPage,
  Timeline,
  type TimelineEntry,
} from '../parts.tsx';
import { ChangeRoleDialog, LiftDialog, RevokeDialog, SuspendDialog } from './UserDialogs.tsx';

type Detail = Schemas['AdminUserDetail'];
type HistoryPage = Schemas['HistoryPage'];
type Open = 'role' | 'suspend' | 'lift' | 'revoke' | null;

/** W-ADMIN-03: one user, the actions on them and their history of staff decisions (FR-04.2…5). */
export default function UserPage() {
  const { userId = '' } = useParams();
  const me = useCurrentUser();
  const toast = useToast();
  const [state, reload] = useLoad<Detail>(paths.user(userId));
  const [open, setOpen] = useState<Open>(null);
  const [roleChanged, setRoleChanged] = useState<UserRole | null>(null);
  const [historyVersion, setHistoryVersion] = useState(0);
  const detail = state.kind === 'ready' ? state.data : null;
  const mine = detail?.user.id === me?.id;
  // The revoke button leaves with the blue tick, so the focus goes to the first action (WST-066).
  const firstAction = useRef<HTMLButtonElement>(null);
  const [revoked, setRevoked] = useState(false);
  const verified = detail?.user.verified;
  useEffect(() => {
    if (!revoked || verified !== false) return;
    if (document.activeElement === document.body) firstAction.current?.focus();
  }, [revoked, verified]);
  useCrumbs('Users', detail ? `@${detail.user.username}${mine ? ' (you)' : ''}` : '');

  if (state.kind === 'not-found') return <NotFound />;
  if (state.kind === 'failed') {
    return (
      <StaffPage id="W-ADMIN-03" title="User">
        <StaffError
          testId="W-ADMIN-03.error"
          title="This user couldn't be loaded"
          onReload={() => reload()}
        />
      </StaffPage>
    );
  }
  if (!detail) {
    return (
      <section data-testid="W-ADMIN-03" aria-busy="true" className="flex flex-col gap-5">
        <LoadingRows rows={3} />
      </section>
    );
  }

  const user = detail.user;
  /** After an action: read the user and the history again. */
  function refresh() {
    reload(true);
    setHistoryVersion((n) => n + 1);
  }
  const stale = () => refresh();
  const close = () => setOpen(null);

  return (
    <section data-testid="W-ADMIN-03" className="flex min-w-0 flex-col gap-6">
      {roleChanged && (
        <Banner variant="inline" tone="success" testId="W-ADMIN-04.role-changed">
          {roleChangedText(user.username, roleChanged)}
        </Banner>
      )}
      <Header detail={detail} mine={mine} onOpen={setOpen} firstAction={firstAction} />
      <History key={`${userId}-${historyVersion}`} user={user} />

      {open === 'role' && (
        <ChangeRoleDialog
          user={user}
          onClose={close}
          onStale={stale}
          onChanged={(role) => {
            close();
            setRoleChanged(role);
            refresh();
          }}
        />
      )}
      {open === 'suspend' && (
        <SuspendDialog
          user={user}
          onClose={close}
          onStale={stale}
          onSuspended={(endsAt) => {
            close();
            setRoleChanged(null);
            toast.show({
              tone: 'success',
              testId: 'W-ADMIN-05.toast',
              message: endsAt
                ? `@${user.username} is suspended until ${formatLongDay(endsAt)}.`
                : `@${user.username} is suspended until an admin lifts it.`,
            });
            refresh();
          }}
        />
      )}
      {open === 'lift' && detail.suspension && (
        <LiftDialog
          user={user}
          suspension={detail.suspension}
          onClose={close}
          onStale={stale}
          onLifted={() => {
            close();
            toast.show({
              tone: 'success',
              testId: 'W-ADMIN-06.toast',
              message: `The suspension for @${user.username} is lifted.`,
            });
            refresh();
          }}
        />
      )}
      {open === 'revoke' && (
        <RevokeDialog
          user={user}
          onClose={close}
          onStale={stale}
          onRevoked={() => {
            close();
            setRevoked(true);
            toast.show({
              tone: 'success',
              testId: 'W-ADMIN-07.toast',
              message: `The blue tick for @${user.username} is removed.`,
            });
            refresh();
          }}
        />
      )}
    </section>
  );
}

/** The actions' icons and labels stand under each other. */
const START = 'justify-start! px-3.5!';

function Header({
  detail,
  mine,
  onOpen,
  firstAction,
}: {
  detail: Detail;
  mine: boolean;
  onOpen: (open: Open) => void;
  firstAction: Ref<HTMLButtonElement>;
}) {
  const { user, suspension, verification } = detail;
  const staff = user.role !== 'user';
  const facts: [string, ReactNode][] = [
    ['Username', `@${user.username}`],
    ['E-mail', user.email],
    ['Registered', formatDay(user.registered_at)],
  ];
  if (suspension) {
    facts.push([
      'Status',
      suspension.ends_at
        ? `Suspended until ${formatLongDay(suspension.ends_at)}`
        : 'Suspended until lifted',
    ]);
  } else if (verification) {
    facts.push([
      'Verified',
      `${ACCOUNT_TYPES[verification.account_type].label} · since ${formatDay(verification.since)}`,
    ]);
  } else {
    facts.push(['Status', 'Active']);
  }

  return (
    <div className="flex flex-col gap-5 rounded-m border border-surface-3 bg-surface-1 p-5 laptop:flex-row laptop:items-start">
      <div className="flex min-w-0 flex-1 flex-col gap-4 tablet:flex-row">
        <Avatar name={user.username} size="l" className="shrink-0" />
        <div className="flex min-w-0 flex-1 flex-col gap-3">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="flex min-w-0 items-center gap-1.5 type-title-l [overflow-wrap:anywhere] text-text-primary">
              {user.username}
              {user.verified && <BlueTick size={18} />}
            </h1>
            <StatusBadge kind={user.role} text={ROLE_LABELS[user.role]} />
            {user.verified && <StatusBadge kind="verified" />}
            <StatusBadge kind={user.suspension ? 'suspended' : 'active'} text={statusLabel(user)} />
          </div>
          <Facts
            facts={facts}
            className="laptop:grid-cols-[repeat(4,auto)] laptop:justify-start laptop:gap-x-7"
          />
          {/* A suspended person's cinema answers 404, also to staff (WST-018). */}
          {!user.suspension && (
            <UserLink
              username={user.username}
              target="_blank"
              rel="noopener"
              aria-label="View cinema (opens in a new tab)"
              className="inline-flex w-fit items-center gap-1 type-label-l text-accent-text underline underline-offset-4"
            >
              View cinema
              <Icon name="open_in_new" size={16} />
            </UserLink>
          )}
        </div>
      </div>
      <div className="flex w-full shrink-0 flex-col gap-2 laptop:w-60">
        {mine ? (
          <BlockedButton
            ref={firstAction}
            icon="manage_accounts"
            fullWidth
            testId="W-ADMIN-03.change-role"
            reason="You can't change your own role."
            className={START}
          >
            Change role
          </BlockedButton>
        ) : (
          <Button
            ref={firstAction}
            variant="secondary"
            icon="manage_accounts"
            fullWidth
            testId="W-ADMIN-03.change-role"
            className={START}
            onClick={() => onOpen('role')}
          >
            Change role
          </Button>
        )}
        {suspension ? (
          <Button
            variant="secondary"
            icon="lock_open"
            fullWidth
            testId="W-ADMIN-03.lift-suspension"
            className={START}
            onClick={() => onOpen('lift')}
          >
            Lift suspension
          </Button>
        ) : mine || staff ? (
          <BlockedButton
            icon="block"
            fullWidth
            testId="W-ADMIN-03.suspend"
            reason={
              mine
                ? "You can't suspend yourself."
                : 'Change their role to User before suspending them.'
            }
            className={START}
          >
            Suspend
          </BlockedButton>
        ) : (
          <Button
            variant="destructive"
            icon="block"
            fullWidth
            testId="W-ADMIN-03.suspend"
            className={START}
            onClick={() => onOpen('suspend')}
          >
            Suspend
          </Button>
        )}
        {user.verified && (
          <Button
            variant="destructive"
            icon="remove_moderator"
            fullWidth
            testId="W-ADMIN-03.revoke-blue-tick"
            className={START}
            onClick={() => onOpen('revoke')}
          >
            Revoke blue tick
          </Button>
        )}
      </div>
    </div>
  );
}

/** What a history entry says, its icon and its tone. */
function describe(entry: HistoryEntry): Pick<TimelineEntry, 'icon' | 'tone' | 'title'> {
  switch (entry.kind) {
    case 'role_changed':
      return {
        icon: 'admin_panel_settings',
        tone: 'neutral',
        title: `Role changed: ${entry.old_role ? ROLE_LABELS[entry.old_role] : '?'} → ${
          entry.new_role ? ROLE_LABELS[entry.new_role] : '?'
        }`,
      };
    case 'suspended':
      return {
        icon: 'block',
        tone: 'danger',
        title: entry.ends_at
          ? `Suspended until ${formatLongDay(entry.ends_at)}`
          : 'Suspended until lifted',
      };
    case 'suspension_lifted':
      return { icon: 'lock_open', tone: 'success', title: 'Suspension lifted' };
    case 'verification_approved':
      return {
        icon: 'verified',
        tone: 'verified',
        title: entry.account_type
          ? `Blue tick granted · ${ACCOUNT_TYPES[entry.account_type].label}`
          : 'Blue tick granted',
      };
    case 'verification_rejected':
      return { icon: 'close', tone: 'neutral', title: 'Verification not approved' };
    case 'verification_revoked':
      return { icon: 'remove_moderator', tone: 'danger', title: 'Blue tick revoked' };
  }
}

/** The user's history, newest first, a page at a time; "Account created" closes it. */
function History({ user }: { user: AdminUser }) {
  const [first] = useLoad<HistoryPage>(paths.history(user.id, 1));
  const [older, setOlder] = useState<HistoryEntry[]>([]);
  const [next, setNext] = useState<{ page: number; done: boolean } | null>(null);
  const [loadingOlder, setLoadingOlder] = useState(false);
  const [olderFailed, setOlderFailed] = useState(false);

  if (first.kind === 'loading') return <LoadingRows rows={3} />;
  if (first.kind !== 'ready') {
    return (
      <p role="alert" className="type-body-m text-danger-text">
        The history couldn't be loaded. Reload the page to try again.
      </p>
    );
  }
  const page = next ?? {
    page: 2,
    done: first.data.entries.length < first.data.page_size,
  };
  const entries = [...first.data.entries, ...older];

  async function showOlder() {
    setLoadingOlder(true);
    setOlderFailed(false);
    try {
      const answer = await api<HistoryPage>(paths.history(user.id, page.page));
      setOlder((now) => [...now, ...answer.entries]);
      setNext({ page: page.page + 1, done: answer.entries.length < answer.page_size });
    } catch {
      setOlderFailed(true);
    } finally {
      setLoadingOlder(false);
    }
  }

  const items: TimelineEntry[] = entries.map((entry, index) => {
    const by =
      entry.by === null || entry.by === undefined
        ? entry.kind === 'role_changed'
          ? 'by the server operator'
          : ''
        : deciderLine(entry.by, entry.origin);
    return {
      key: `${entry.at}-${index}`,
      at: formatDateTime(entry.at),
      testId: `W-ADMIN-03.history.${entry.kind.replace(/_/g, '-')}`,
      ...describe(entry),
      lines: by ? [by] : [],
      reason: entry.reason ?? undefined,
    };
  });
  if (page.done) {
    items.push({
      key: 'created',
      at: formatDateTime(user.registered_at),
      icon: 'person_add',
      tone: 'neutral',
      title: 'Account created',
      testId: 'W-ADMIN-03.history.account-created',
    });
  }

  return (
    <section data-testid="W-ADMIN-03.history" className="flex flex-col gap-4">
      <SectionTitle note="Newest first · all staff actions">History</SectionTitle>
      <Timeline label="History" entries={items} />
      {!page.done && (
        <div className="flex flex-col items-start gap-2">
          <Button
            variant="secondary"
            size="s"
            loading={loadingOlder}
            loadingLabel="Loading"
            onClick={() => void showOlder()}
          >
            Show older
          </Button>
          {olderFailed && (
            <p role="alert" className="type-body-m text-danger-text">
              Older entries couldn't be loaded. Try again.
            </p>
          )}
        </div>
      )}
    </section>
  );
}
