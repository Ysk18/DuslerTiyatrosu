import type { Schemas } from '@solaris/api-types';
import { useRef, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { useCurrentUser } from '../../../api/session.ts';
import {
  Avatar,
  Banner,
  Button,
  type Column,
  DataTable,
  EmptyState,
  Icon,
  NotFound,
  StatusBadge,
  TextField,
  UserLink,
  useToast,
} from '../../../design/index.ts';
import {
  ACCOUNT_TYPES,
  type Application,
  formatDay,
  formatLongDateTime,
  paths,
  pendingCount,
  photoOf,
} from '../adminData.ts';
import { useCrumbs } from '../crumbs.ts';
import { useLoad } from '../load.ts';
import { KeyHints, LoadingRows, StaffError, StaffPage } from '../parts.tsx';
import { useStaffFrame } from '../staffContext.ts';
import { staffPaths } from '../staffPaths.ts';

/** The API's limit on the optional note (`RejectRequest.reason`). */
const NOTE_MAX = 500;

/** Only an http(s) address is a link; anything else is shown as text. */
function safeLink(link: string): string | null {
  try {
    const url = new URL(link);
    return url.protocol === 'https:' || url.protocol === 'http:' ? link : null;
  } catch {
    return null;
  }
}

/**
 * "ayse approved this application on Sun 8 Nov 2026, 16:02. Nothing was changed by you.", or
 * "You rejected this application on …." when the signed-in Admin decided it (an old link).
 */
function decidedText(app: Application, mine: boolean): string {
  const verb = app.status === 'rejected' ? 'rejected' : 'approved';
  const at = app.decided_at ? ` on ${formatLongDateTime(app.decided_at)}` : '';
  if (mine) return `You ${verb} this application${at}.`;
  const who = app.decided_by_name ?? 'Another admin';
  return `${who} ${verb} this application${at}. Nothing was changed by you.`;
}

/**
 * W-ADMIN-08: pending blue tick applications, oldest first (FR-04.6, FR-03.3). A row opens the
 * application in the right panel with Approve and Reject (an optional note the applicant sees).
 * A decision another Admin made first is shown, never overwritten.
 */
export default function VerificationPage() {
  useCrumbs('Verification requests');
  const { applicationId } = useParams();
  const navigate = useNavigate();
  const toast = useToast();
  const { reloadPending } = useStaffFrame();
  const [state, reload, update] = useLoad<Schemas['PendingApplications']>(
    paths.pendingApplications,
  );
  const [approved, setApproved] = useState<Application | null>(null);

  if (state.kind === 'not-found') return <NotFound />;
  const apps = state.kind === 'ready' ? state.data.applications : [];
  const full = state.kind === 'ready' && apps.length >= state.data.page_size;
  const pending = state.kind === 'ready' ? pendingCount(state.data) : null;
  const selected = apps.find((app) => app.id === applicationId);

  /** Takes a decided application out of the list and opens the next one, if any. */
  function decided(app: Application) {
    const index = apps.findIndex((a) => a.id === app.id);
    const rest = apps.filter((a) => a.id !== app.id);
    if (rest.length === 0 && full) reload();
    else {
      // A known total (BG-STAFF-01) counts the decided one no more; 0 stays unknown.
      update((page) => ({
        ...page,
        applications: rest,
        total: page.total > 0 ? page.total - 1 : page.total,
      }));
    }
    reloadPending();
    const next = rest[Math.min(Math.max(index, 0), rest.length - 1)];
    void navigate(staffPaths.verification(next?.id), { replace: true });
  }

  const columns: Column<Application>[] = [
    {
      key: 'applicant',
      header: 'Applicant',
      render: (app) => (
        <span className="flex min-w-0 items-center gap-2.5">
          <Avatar
            name={app.display_name ?? app.username}
            src={photoOf(app.username, app.photo_version)}
            size="xs"
          />
          <span className="flex min-w-0 flex-col">
            <Link
              to={staffPaths.verification(app.id)}
              tabIndex={-1}
              title={app.display_name ?? app.username}
              onClick={(event) => event.stopPropagation()}
              className="block max-w-48 truncate type-label-l text-text-primary hover:underline"
            >
              {app.display_name ?? app.username}
            </Link>
            {app.display_name && (
              <span className="block max-w-48 truncate type-body-m text-text-secondary">
                @{app.username}
              </span>
            )}
          </span>
        </span>
      ),
    },
    {
      key: 'type',
      header: 'Account type',
      render: (app) => (
        <span className="inline-flex items-center gap-1.5 whitespace-nowrap text-text-secondary">
          <Icon name={ACCOUNT_TYPES[app.account_type].icon} size={18} />
          {ACCOUNT_TYPES[app.account_type].label}
        </span>
      ),
    },
    {
      key: 'submitted',
      header: 'Submitted',
      className: 'w-36',
      render: (app) => (
        <span className="type-mono-s whitespace-nowrap text-text-secondary">
          {formatDay(app.created_at)}
        </span>
      ),
    },
    {
      key: 'status',
      header: 'Status',
      className: 'w-32',
      render: () => <StatusBadge kind="pending" />,
    },
    {
      key: 'open',
      header: '',
      className: 'w-12',
      align: 'end',
      render: () => <Icon name="chevron_right" size={20} className="text-text-tertiary" />,
    },
  ];

  const open = applicationId !== undefined;

  return (
    <div
      className={
        open
          ? 'grid min-w-0 flex-1 gap-6 laptop-compact:grid-cols-[minmax(0,1fr)_23.75rem] wide:grid-cols-[minmax(0,1fr)_27.5rem]'
          : 'flex min-w-0 flex-1 flex-col'
      }
    >
      <StaffPage
        id="W-ADMIN-08"
        title="Verification requests"
        busy={state.kind === 'loading'}
        subtitle={
          pending && apps.length > 0 ? (
            <span data-testid="W-ADMIN-08.count">
              {pending.count}
              {pending.more ? '+' : ''} pending · oldest first
            </span>
          ) : undefined
        }
      >
        {approved && (
          <Banner
            variant="inline"
            tone="success"
            testId="W-ADMIN-08.approved"
            action={
              <Link
                to={staffPaths.user(approved.user)}
                className="type-label-l text-accent-text underline underline-offset-4"
              >
                View user
              </Link>
            }
          >
            Approved @{approved.username} as a verified{' '}
            {ACCOUNT_TYPES[approved.account_type].label.toLowerCase()}. They have been notified.
          </Banner>
        )}
        {state.kind === 'failed' ? (
          <StaffError
            testId="W-ADMIN-08.error"
            title="The verification requests couldn't be loaded"
            onReload={() => reload()}
          />
        ) : state.kind === 'ready' && apps.length === 0 ? (
          <EmptyState
            icon="task_alt"
            title="No pending requests"
            text="New applications appear here, oldest first."
            testId="W-ADMIN-08.empty"
          />
        ) : (
          <>
            <DataTable
              label="Pending applications"
              columns={open ? columns.filter((column) => column.key !== 'status') : columns}
              rows={apps}
              rowKey={(app) => app.id}
              rowTestId={(app) => `W-ADMIN-08.row-${app.id}`}
              selectedKey={applicationId ?? null}
              loading={state.kind === 'loading'}
              sort={{ key: 'submitted', direction: 'ascending' }}
              onOpen={(app) => void navigate(staffPaths.verification(app.id))}
            />
            <KeyHints
              keys={[
                ['↑↓', 'Move between rows'],
                ['Enter', 'Open'],
              ]}
            />
          </>
        )}
      </StaffPage>
      {open && state.kind === 'ready' && (
        <Panel
          key={applicationId}
          applicationId={applicationId}
          listed={selected}
          onClose={() => void navigate(staffPaths.verification())}
          onApproved={(app) => {
            setApproved(app);
            toast.show({
              tone: 'success',
              testId: 'W-ADMIN-08.approved-toast',
              message: 'Application approved',
            });
            decided(app);
          }}
          onRejected={(app) => {
            setApproved(null);
            toast.show({
              tone: 'success',
              testId: 'W-ADMIN-08.rejected-toast',
              message: `Application from @${app.username} rejected. They can apply again.`,
            });
            decided(app);
          }}
          onNext={() => {
            const rest = apps.filter((a) => a.id !== applicationId);
            void navigate(staffPaths.verification(rest[0]?.id), { replace: true });
          }}
        />
      )}
    </div>
  );
}

/** The right panel: one application, Approve and Reject. */
function Panel({
  applicationId,
  listed,
  onClose,
  onApproved,
  onRejected,
  onNext,
}: {
  applicationId: string;
  /** The application as the list has it; otherwise it is read (an older link). */
  listed: Application | undefined;
  onClose: () => void;
  onApproved: (app: Application) => void;
  onRejected: (app: Application) => void;
  onNext: () => void;
}) {
  const me = useCurrentUser();
  const [read] = useLoad<Application>(listed ? null : paths.application(applicationId));
  const [fresh, setFresh] = useState<Application | null>(null);
  const [rejecting, setRejecting] = useState(false);
  const [note, setNote] = useState('');
  const [sending, setSending] = useState<'approve' | 'reject' | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const noteField = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  const app = fresh ?? listed ?? (read.kind === 'ready' ? read.data : null);
  const frame =
    'flex min-w-0 flex-col gap-5 rounded-l border border-outline-subtle bg-surface-1 p-5 laptop-compact:sticky laptop-compact:top-20 laptop-compact:max-h-[calc(100dvh-6rem)] laptop-compact:self-start laptop-compact:overflow-y-auto';

  if (!app) {
    if (read.kind === 'loading') {
      return (
        <aside className={frame} aria-busy="true">
          <LoadingRows rows={3} />
        </aside>
      );
    }
    return (
      <aside data-testid="W-ADMIN-08.panel-missing" className={frame}>
        <PanelHead onClose={onClose} />
        <p className="type-body-m text-text-secondary">
          This application no longer exists. Nothing was changed by you.
        </p>
      </aside>
    );
  }

  const own = app.user === me?.id;
  const decidedAlready = app.status !== 'pending';
  const decidedByMe = decidedAlready && !!me && app.decided_by === me.id;
  const link = safeLink(app.link);
  const type = ACCOUNT_TYPES[app.account_type];

  async function decide(kind: 'approve' | 'reject') {
    if (!app) return;
    setSending(kind);
    setFailed(null);
    try {
      const done =
        kind === 'approve'
          ? await api<Application>(paths.approve(app.id), { method: 'POST' })
          : await api<Application>(paths.reject(app.id), {
              method: 'POST',
              body: { reason: note.trim() || null },
            });
      if (kind === 'approve') onApproved(done);
      else onRejected(done);
    } catch (error) {
      setSending(null);
      if (error instanceof ApiError && error.status === 409) {
        // Another Admin decided first: show their decision.
        try {
          setFresh(await api<Application>(paths.application(app.id)));
          setRejecting(false);
        } catch {
          setFailed('Already decided by another admin. Nothing was changed by you.');
        }
        return;
      }
      if (error instanceof ApiError && error.status === 404) {
        setFailed('This application no longer exists. Nothing was changed by you.');
      } else if (error instanceof ApiError && error.status === 422) {
        setFailed('Check the note, then try again.');
      } else {
        setFailed(
          kind === 'approve'
            ? "The application wasn't approved. Nothing has changed. Try again."
            : "The application wasn't rejected. Nothing has changed. Try again.",
        );
      }
    }
  }

  return (
    <aside
      data-testid="W-ADMIN-08.panel"
      aria-label={`Application from @${app.username}`}
      className={frame}
    >
      <PanelHead onClose={onClose} />
      <div className="flex items-center gap-3">
        <Avatar
          name={app.display_name ?? app.username}
          src={photoOf(app.username, app.photo_version)}
          size="m"
        />
        {/* Without a display name (none, or a profile hidden from staff) the username leads. */}
        <div className="flex min-w-0 flex-col">
          <p className="type-title-m [overflow-wrap:anywhere] text-text-primary">
            {app.display_name ?? `@${app.username}`}
          </p>
          <p className="type-body-m [overflow-wrap:anywhere] text-text-secondary">
            {app.display_name ? `@${app.username} · ` : ''}joined {formatDay(app.registered_at)}
          </p>
        </div>
      </div>
      <UserLink
        username={app.username}
        target="_blank"
        rel="noopener"
        className="inline-flex w-fit items-center gap-1 type-label-l text-accent-text underline underline-offset-4"
      >
        Open applicant's cinema
        <Icon name="open_in_new" size={16} />
      </UserLink>
      <dl className="flex flex-col gap-3 rounded-m bg-surface-2 p-4">
        <div className="flex flex-col gap-0.5">
          <dt className="type-mono-s text-text-tertiary">Account type</dt>
          <dd className="inline-flex items-center gap-1.5 type-label-l text-text-primary">
            <Icon name={type.icon} size={18} />
            {type.label}
          </dd>
        </div>
        <div className="flex flex-col gap-0.5">
          <dt className="type-mono-s text-text-tertiary">Description</dt>
          <dd className="type-body-m whitespace-pre-line [overflow-wrap:anywhere] text-text-primary">
            {app.description}
          </dd>
        </div>
        <div className="flex flex-col gap-0.5">
          <dt className="type-mono-s text-text-tertiary">Supporting link</dt>
          <dd className="type-body-m [overflow-wrap:anywhere]">
            {link ? (
              <a
                href={link}
                target="_blank"
                rel="noopener noreferrer nofollow"
                className="inline-flex items-center gap-1 text-accent-text underline underline-offset-4"
              >
                {app.link}
                <Icon name="open_in_new" size={16} />
              </a>
            ) : (
              <span className="text-text-secondary">{app.link}</span>
            )}
          </dd>
        </div>
        <div className="flex flex-col gap-0.5">
          <dt className="type-mono-s text-text-tertiary">Submitted</dt>
          <dd className="type-body-m text-text-primary">{formatLongDateTime(app.created_at)}</dd>
        </div>
      </dl>

      {decidedAlready ? (
        <div className="flex flex-col gap-3">
          <Banner variant="inline" tone="neutral" icon="info" testId="W-ADMIN-08.already-decided">
            {decidedText(app, decidedByMe)}
          </Banner>
          <Button variant="secondary" onClick={onNext}>
            Next application
          </Button>
        </div>
      ) : own ? (
        <p data-testid="W-ADMIN-08.own" className="type-body-m text-text-secondary">
          You can't decide on your own application. Ask another admin.
        </p>
      ) : rejecting ? (
        <div className="mt-auto flex flex-col gap-3">
          <TextField
            label="Note to the applicant · optional"
            multiline
            rows={3}
            alwaysCount
            counterLimit={NOTE_MAX}
            inputRef={noteField}
            value={note}
            hint="Shown as the reason on their status card and notification."
            testId="W-ADMIN-08.note"
            onChange={setNote}
          />
          {failed && (
            <Banner variant="inline" tone="danger" testId="W-ADMIN-08.action-error">
              {failed}
            </Banner>
          )}
          <div className="grid grid-cols-2 gap-2">
            <Button variant="secondary" onClick={() => setRejecting(false)}>
              Back
            </Button>
            <Button
              variant="primary"
              testId="W-ADMIN-08.reject-confirm"
              loading={sending === 'reject'}
              loadingLabel="Rejecting"
              onClick={() => void decide('reject')}
            >
              Reject application
            </Button>
          </div>
        </div>
      ) : (
        <div className="mt-auto flex flex-col gap-3">
          {failed && (
            <Banner variant="inline" tone="danger" testId="W-ADMIN-08.action-error">
              {failed}
            </Banner>
          )}
          <div className="grid grid-cols-2 gap-2">
            <Button
              variant="secondary"
              testId="W-ADMIN-08.reject"
              onClick={() => {
                setFailed(null);
                setRejecting(true);
                requestAnimationFrame(() => noteField.current?.focus());
              }}
            >
              Reject
            </Button>
            <Button
              variant="primary"
              testId="W-ADMIN-08.approve"
              loading={sending === 'approve'}
              loadingLabel="Approving"
              onClick={() => void decide('approve')}
            >
              Approve
            </Button>
          </div>
        </div>
      )}
    </aside>
  );
}

function PanelHead({ onClose }: { onClose: () => void }) {
  return (
    <div className="flex items-center justify-between gap-2">
      <h2 className="type-title-m text-text-primary">Application</h2>
      <Button variant="ghost" size="s" icon="close" label="Close application" onClick={onClose} />
    </div>
  );
}
