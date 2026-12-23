import type { Schemas } from '@solaris/api-types';
import { type Ref, useEffect, useRef, useState } from 'react';
import { Link, useNavigate, useParams, useSearchParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { useCurrentUser } from '../../../api/session.ts';
import {
  Avatar,
  Banner,
  Button,
  type Column,
  cx,
  DataTable,
  Icon,
  NotFound,
  StatusBadge,
  TextField,
  UserLink,
  useLayout,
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
import {
  KeyHints,
  LoadingRows,
  MONO_VALUE,
  PagerRow,
  SplitView,
  StaffError,
  StaffPage,
  StateBox,
  TableEmpty,
} from '../parts.tsx';
import { panelClasses } from '../panelClasses.ts';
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
  const layout = useLayout();
  const narrow = layout === 'phone' || layout === 'tablet';
  const [params] = useSearchParams();
  const asked = Number(params.get('page'));
  const pageNumber = Number.isInteger(asked) && asked >= 1 && asked <= 10_000 ? asked : 1;
  const [state, reload, update] = useLoad<Schemas['PendingApplications']>(
    paths.pendingPage(pageNumber),
  );
  const [approved, setApproved] = useState<Application | null>(null);
  // After a decision the focus goes on with the work: the next application or the list.
  const [focusPanel, setFocusPanel] = useState(false);
  const toList = useRef<{ row: string | null } | null>(null);
  const table = useRef<HTMLDivElement>(null);
  // A decision may be answered after another application was opened: it stays open.
  const openNow = useRef(applicationId);
  useEffect(() => {
    openNow.current = applicationId;
  }, [applicationId]);
  useEffect(() => {
    const target = toList.current;
    if (!target || applicationId || state.kind !== 'ready') return;
    const row =
      target.row === null
        ? null
        : table.current?.querySelector<HTMLElement>(`[data-testid="W-ADMIN-08.row-${target.row}"]`);
    (row ?? table.current)?.focus();
    toList.current = null;
  });

  if (state.kind === 'not-found') return <NotFound />;
  const loaded = state.kind === 'ready' ? state.data.applications : [];
  // One that another Admin decided stays, with its new status, until it is closed.
  const apps = loaded.filter((app) => app.status === 'pending' || app.id === applicationId);
  const waiting = loaded.filter((app) => app.status === 'pending');
  const pageSize = state.kind === 'ready' ? state.data.page_size : 0;
  const full = state.kind === 'ready' && loaded.length >= pageSize;
  const pending =
    state.kind === 'ready' ? pendingCount({ ...state.data, applications: waiting }) : null;
  const selected = apps.find((app) => app.id === applicationId);
  const hasNextPage = pending !== null && (pending.more || pending.count > pageNumber * pageSize);

  const address = (id?: string, page = pageNumber) =>
    `${staffPaths.verification(id)}${page > 1 ? `?page=${page}` : ''}`;
  const openApplication = (id: string) => {
    setFocusPanel(false);
    void navigate(address(id));
  };
  const closePanel = () => {
    toList.current = { row: applicationId ?? null };
    void navigate(address());
  };

  /** Opens the application after `id` in the list, or the list when none is left. */
  function goOn(id: string) {
    const index = apps.findIndex((app) => app.id === id);
    const rest = waiting.filter((app) => app.id !== id);
    const next = rest[Math.min(Math.max(index, 0), rest.length - 1)];
    if (next) setFocusPanel(true);
    else toList.current = { row: null };
    const leavePage = !next && pageNumber > 1;
    if (!next && !leavePage && (full || (pending?.count ?? 0) > 1)) reload();
    void navigate(address(next?.id, leavePage ? pageNumber - 1 : pageNumber), { replace: true });
  }

  /** Takes a decided application out of the list and opens the next one, if any. */
  function decided(app: Application) {
    // A known total (BG-STAFF-01) counts the decided one no more; 0 stays unknown.
    update((page) => ({
      ...page,
      applications: page.applications.filter((a) => a.id !== app.id),
      total: page.total > 0 ? page.total - 1 : page.total,
    }));
    reloadPending();
    if (openNow.current === app.id) goOn(app.id);
  }

  /** Another Admin decided first: the row, the count and the badge follow (WST-025). */
  function decidedElsewhere(app: Application) {
    update((page) => ({
      ...page,
      applications: page.applications.map((a) => (a.id === app.id ? { ...a, ...app } : a)),
      total: page.total > 0 ? page.total - 1 : page.total,
    }));
    reloadPending();
  }

  const open = applicationId !== undefined;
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
              to={address(app.id)}
              tabIndex={-1}
              title={app.username}
              onClick={(event) => event.stopPropagation()}
              className={cx(
                'block truncate type-label-l text-text-primary hover:underline',
                open ? 'max-w-24 wide:max-w-48' : 'max-w-48',
              )}
            >
              @{app.username}
            </Link>
            {app.display_name && (
              <span
                title={app.display_name}
                className={cx(
                  'block truncate type-label-m font-regular text-text-tertiary',
                  open ? 'max-w-24 wide:max-w-48' : 'max-w-48',
                )}
              >
                {app.display_name}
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
        <span className={open ? undefined : 'whitespace-nowrap'}>
          {ACCOUNT_TYPES[app.account_type].label}
        </span>
      ),
    },
    {
      key: 'submitted',
      header: 'Submitted',
      render: (app) => (
        <span className={cx('whitespace-nowrap text-text-secondary', MONO_VALUE)}>
          {formatDay(app.created_at)}
        </span>
      ),
    },
    {
      key: 'status',
      header: 'Status',
      render: (app) => (
        <StatusBadge
          kind={
            app.status === 'pending'
              ? 'pending'
              : app.status === 'rejected'
                ? 'not-approved'
                : 'approved'
          }
        />
      ),
    },
    {
      key: 'open',
      header: '',
      className: 'w-12',
      align: 'end',
      render: () => <Icon name="chevron_right" size={20} className="text-text-tertiary" />,
    },
  ];

  const several = pageNumber > 1 || hasNextPage;
  const first = (pageNumber - 1) * pageSize + 1;

  const list = (
    <StaffPage
      id="W-ADMIN-08"
      title="Verification requests"
      busy={state.kind === 'loading'}
      subtitle={
        pending && pending.count > 0 ? (
          <span data-testid="W-ADMIN-08.count">
            {pending.count}
            {pending.more ? '+' : ''} pending · oldest first
          </span>
        ) : undefined
      }
    >
      {approved && (
        <div
          role="status"
          data-testid="W-ADMIN-08.approved"
          className="flex flex-wrap items-center gap-2.5 rounded-m border border-success-text/30 bg-success-container px-3.5 py-2.5"
        >
          <Icon name="check_circle" size={20} className="shrink-0 text-success-text" />
          <p className="min-w-0 flex-1 type-body-m [overflow-wrap:anywhere] text-text-primary">
            Approved @{approved.username} as a verified{' '}
            {ACCOUNT_TYPES[approved.account_type].label.toLowerCase()}. They have been notified.
          </p>
          <Link
            to={staffPaths.user(approved.user)}
            className="inline-flex h-9 shrink-0 items-center rounded-s border border-outline-subtle px-3 type-label-l text-text-primary hover:bg-surface-2"
          >
            View user
          </Link>
        </div>
      )}
      {state.kind === 'failed' ? (
        <StaffError
          testId="W-ADMIN-08.error"
          title="The verification requests couldn't be loaded"
          onReload={() => reload()}
        />
      ) : (
        <>
          <div
            ref={table}
            role="region"
            aria-label="Pending applications"
            tabIndex={-1}
            className="min-w-0 rounded-m"
          >
            <DataTable
              label="Pending applications"
              columns={columns}
              rows={apps}
              rowKey={(app) => app.id}
              rowTestId={(app) => `W-ADMIN-08.row-${app.id}`}
              selectedKey={applicationId ?? null}
              loading={state.kind === 'loading'}
              sort={{ key: 'submitted', direction: 'ascending' }}
              onOpen={(app) => openApplication(app.id)}
              empty={
                pageNumber > 1 ? (
                  <TableEmpty
                    icon="last_page"
                    title="This page is past the end of the list"
                    text="The list is shorter now."
                    testId="W-ADMIN-08.empty"
                    action={
                      <Button
                        variant="secondary"
                        size="s"
                        onClick={() => void navigate(address(undefined, 1))}
                      >
                        First page
                      </Button>
                    }
                  />
                ) : (
                  <TableEmpty
                    icon="task_alt"
                    title="No pending requests"
                    text="New applications appear here, oldest first."
                    testId="W-ADMIN-08.empty"
                  />
                )
              }
              footer={
                several &&
                apps.length > 0 && (
                  <PagerRow
                    range={`${first}–${first + apps.length - 1} of ${pending?.count ?? 0}${pending?.more ? '+' : ''}`}
                    rangeTestId="W-ADMIN-08.range"
                    hasPrevious={pageNumber > 1}
                    hasNext={hasNextPage}
                    onPrevious={() => void navigate(address(undefined, pageNumber - 1))}
                    onNext={() => void navigate(address(undefined, pageNumber + 1))}
                  />
                )
              }
            />
          </div>
          <KeyHints
            keys={[
              ['↑↓', 'Move between rows'],
              ['Enter', 'Open'],
            ]}
          />
        </>
      )}
    </StaffPage>
  );

  const panel = applicationId !== undefined && state.kind === 'ready' && (
    <Panel
      key={applicationId}
      applicationId={applicationId}
      listed={selected}
      narrow={narrow}
      focusOnOpen={narrow || focusPanel}
      onClose={closePanel}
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
      onDecidedElsewhere={decidedElsewhere}
      onNext={() => goOn(applicationId)}
    />
  );

  if (narrow && panel) {
    return (
      <section data-testid="W-ADMIN-08" className="flex flex-col gap-4">
        <h1 className="sr-only">Verification requests</h1>
        {panel}
      </section>
    );
  }
  return <SplitView size="m" list={list} panel={panel} />;
}

/** The right panel: one application, Approve and Reject. */
function Panel({
  applicationId,
  listed,
  narrow,
  focusOnOpen,
  onClose,
  onApproved,
  onRejected,
  onDecidedElsewhere,
  onNext,
}: {
  applicationId: string;
  /** The application as the list has it; otherwise it is read (an older link). */
  listed: Application | undefined;
  /** On a narrow screen the panel stands alone, in place of the list. */
  narrow: boolean;
  /** The heading takes the focus when the panel opens (after a decision). */
  focusOnOpen: boolean;
  onClose: () => void;
  onApproved: (app: Application) => void;
  onRejected: (app: Application) => void;
  /** Another Admin decided it first; this is their decision. */
  onDecidedElsewhere: (app: Application) => void;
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
  const frame = panelClasses(!narrow);
  const heading = useRef<HTMLHeadingElement>(null);
  const decidedBox = useRef<HTMLDivElement>(null);
  const focusAtFirst = useRef(focusOnOpen);
  useEffect(() => {
    if (focusAtFirst.current) heading.current?.focus();
  }, []);
  // The buttons are gone when another Admin was first: the focus goes to the reason.
  useEffect(() => {
    if (fresh) decidedBox.current?.focus();
  }, [fresh]);
  const head = (
    <PanelHead ref={heading} narrow={narrow} busy={sending !== null} onClose={onClose} />
  );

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
        {head}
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
          const now = await api<Application>(paths.application(app.id));
          setFresh(now);
          setRejecting(false);
          if (now.status !== 'pending') onDecidedElsewhere(now);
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
      {head}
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
          <p className="type-body-m [overflow-wrap:anywhere] text-text-tertiary">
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
      <dl className="flex flex-col gap-3 rounded-m bg-surface-0 p-3.5">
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
        <>
          <StateBox
            ref={decidedBox}
            tone="info"
            title={decidedByMe ? 'Already decided' : 'Already decided by another admin'}
            testId="W-ADMIN-08.already-decided"
          >
            {decidedText(app, decidedByMe)}
          </StateBox>
          <Button variant="secondary" fullWidth onClick={onNext} className="mt-auto shrink-0">
            Next application
          </Button>
        </>
      ) : own ? (
        <p data-testid="W-ADMIN-08.own" className="type-body-m text-text-secondary">
          You can't decide on your own application. Ask another admin.
        </p>
      ) : rejecting ? (
        <div className="flex flex-1 flex-col gap-3">
          <TextField
            label="Note to the applicant · optional"
            multiline
            rows={3}
            alwaysCount
            counterBesideLabel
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
          <div className="mt-auto grid grid-cols-2 gap-2">
            <Button
              variant="secondary"
              disabled={sending !== null}
              onClick={() => setRejecting(false)}
            >
              Back
            </Button>
            <Button
              variant="secondary"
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
              disabled={sending !== null}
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

function PanelHead({
  narrow,
  busy,
  onClose,
  ref,
}: {
  narrow: boolean;
  /** While a decision is saved the panel stays, as the dialogs do (WST-064). */
  busy: boolean;
  onClose: () => void;
  ref: Ref<HTMLHeadingElement>;
}) {
  return (
    <>
      {narrow && (
        <Button
          variant="ghost"
          size="s"
          icon="arrow_back"
          disabled={busy}
          onClick={onClose}
          className="self-start"
        >
          Back to the list
        </Button>
      )}
      <div className="flex items-center justify-between gap-2">
        <h2 ref={ref} tabIndex={-1} className="type-title-m text-text-primary">
          Application
        </h2>
        {!narrow && (
          <Button
            variant="ghost"
            size="s"
            icon="close"
            label="Close application"
            disabled={busy}
            onClick={onClose}
          />
        )}
      </div>
    </>
  );
}
