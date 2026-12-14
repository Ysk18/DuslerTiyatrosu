import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState, type ReactNode } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useCurrentUser } from '../../api/session.ts';
import NotFoundPage from '../../app/NotFoundPage.tsx';
import Toast from '../identity/Toast.tsx';
import { accountTypeLabel } from '../identity/verification.ts';
import { useCrumbs } from './crumbs.ts';
import {
  failedLoad,
  formatDay,
  formatLongDateTime,
  formatShortDay,
  initials,
  paths,
  type Application,
  type Load,
} from './data.ts';
import { ActionError } from './dialogParts.tsx';
import { Badge, LoadError, PageTitle, smallButton } from './parts.tsx';
import { dialogButtons, reasonStyle } from './styles.ts';

const id = 'W-ADMIN-08';
/** The API's limit on the optional note (`RejectRequest.reason`). */
const NOTE_MAX = 500;

/**
 * "Ayşe approved this application on Sun 8 Nov 2026, 16:02. Nothing was changed by you.", or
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
 * W-ADMIN-08: the verification queue (FR-04.6, FR-03.3): pending applications, oldest first;
 * selecting one opens it in the right panel with Approve and Reject (an optional note the
 * applicant sees). A decision another Admin made first is shown, not overwritten.
 */
export default function VerificationRequestsPage() {
  useCrumbs('Verification requests');
  const { applicationId } = useParams();
  const navigate = useNavigate();
  const [load, setLoad] = useState<Load<{ apps: Application[]; full: boolean }>>({
    kind: 'loading',
  });
  const [version, setVersion] = useState(0);
  const [toast, setToast] = useState<{ testId: string; message: string } | null>(null);
  const closeToast = useCallback(() => setToast(null), []);

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['PendingApplications']>(paths.pendingApplications, { signal: controller.signal })
      .then((page) =>
        setLoad({
          kind: 'ready',
          data: { apps: page.applications, full: page.applications.length >= page.page_size },
        }),
      )
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setLoad(failedLoad(error));
      });
    return () => controller.abort();
  }, [version]);

  if (load.kind === 'not-found') return <NotFoundPage />;
  if (load.kind === 'failed') {
    return (
      <LoadError
        testId={`${id}.error`}
        title="The verification requests couldn't be loaded"
        onReload={() => {
          setLoad({ kind: 'loading' });
          setVersion((v) => v + 1);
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
  const { apps, full } = load.data;
  const selected = apps.find((app) => app.id === applicationId);
  const count = `${apps.length}${full ? '+' : ''}`;

  /**
   * Takes `id` out of the queue and opens `next` (or the queue). When the page was full and
   * nothing listed is left, more may wait beyond it: the queue is read again.
   */
  function leave(id: string, pick: (rest: Application[]) => Application | undefined) {
    const rest = apps.filter((a) => a.id !== id);
    if (rest.length === 0 && full) {
      setLoad({ kind: 'loading' });
      setVersion((v) => v + 1);
    } else {
      setLoad({ kind: 'ready', data: { apps: rest, full } });
    }
    const next = pick(rest);
    void navigate(next ? `/admin/verification/${next.id}` : '/admin/verification', {
      replace: true,
    });
  }

  /** Takes a decided application out of the queue and opens the next one, if any. */
  function decided(app: Application, toastMessage: { testId: string; message: string }) {
    const index = apps.findIndex((a) => a.id === app.id);
    setToast(toastMessage);
    leave(app.id, (rest) => rest[Math.min(index, rest.length - 1)]);
  }

  return (
    <div data-testid={id} className="flex flex-col gap-4">
      <div className="flex flex-col gap-1">
        <PageTitle>Verification requests</PageTitle>
        {apps.length > 0 && (
          <span className="text-sm text-neutral-300" data-testid={`${id}.count`}>
            {count} pending · oldest first
          </span>
        )}
      </div>
      {apps.length === 0 ? (
        <div
          data-testid={`${id}.empty`}
          className="flex flex-col items-center gap-1 rounded-xl border border-neutral-800 bg-neutral-900 p-10 text-center"
        >
          <span className="font-semibold">No pending requests</span>
          <span className="text-sm text-neutral-300">
            New applications appear here, oldest first.
          </span>
        </div>
      ) : (
        <div className="flex items-start gap-4">
          <table className="min-w-0 flex-1 text-left text-sm">
            <caption className="sr-only">Pending verification requests</caption>
            <thead className="font-mono text-[10px] tracking-widest text-neutral-400">
              <tr>
                <th className="px-3 py-2">APPLICANT</th>
                <th className="px-3 py-2">ACCOUNT TYPE</th>
                <th className="px-3 py-2" aria-sort="ascending">
                  SUBMITTED
                </th>
                <th className="px-3 py-2">STATUS</th>
              </tr>
            </thead>
            <tbody>
              {apps.map((app) => {
                const isSelected = app.id === applicationId;
                return (
                  <tr
                    key={app.id}
                    data-testid={`${id}.row`}
                    aria-selected={isSelected}
                    className={`h-14 border-t border-neutral-800 ${
                      isSelected ? 'bg-neutral-800 shadow-[inset_3px_0_0_#FF6A63]' : ''
                    }`}
                  >
                    <td className="px-3">
                      <Link
                        to={`/admin/verification/${app.id}`}
                        className="font-semibold hover:underline focus-visible:outline-2 focus-visible:outline-rose-400"
                        aria-label={`Open application from @${app.username}`}
                      >
                        @{app.username}
                      </Link>
                    </td>
                    <td className="px-3">{accountTypeLabel(app.account_type)}</td>
                    <td className="px-3 font-mono text-neutral-300">
                      {formatShortDay(app.created_at)}
                    </td>
                    <td className="px-3">
                      <Badge kind="user">Pending</Badge>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
          {applicationId && (
            <ApplicationPanel
              key={applicationId}
              applicationId={applicationId}
              listed={selected}
              onApproved={(app) =>
                decided(app, {
                  testId: `${id}.approved-toast`,
                  message: `Application approved. Approved @${app.username} as a verified ${accountTypeLabel(
                    app.account_type,
                  ).toLowerCase()}. They have been notified.`,
                })
              }
              onRejected={(app) =>
                decided(app, {
                  testId: `${id}.rejected-toast`,
                  message: `Application from @${app.username} rejected. They can apply again.`,
                })
              }
              onNext={() => leave(applicationId, (rest) => rest[0])}
            />
          )}
        </div>
      )}
      {toast && <Toast testId={toast.testId} message={toast.message} onDone={closeToast} />}
    </div>
  );
}

/** The selected application with Approve and Reject (W-ADMIN-08 right panel). */
function ApplicationPanel({
  applicationId,
  listed,
  onApproved,
  onRejected,
  onNext,
}: {
  applicationId: string;
  /** The application as the queue lists it; otherwise it is read (an older link). */
  listed: Application | undefined;
  onApproved: (app: Application) => void;
  onRejected: (app: Application) => void;
  onNext: () => void;
}) {
  const me = useCurrentUser();
  const [app, setApp] = useState<Load<Application>>(
    listed ? { kind: 'ready', data: listed } : { kind: 'loading' },
  );
  const [rejecting, setRejecting] = useState(false);
  const [note, setNote] = useState('');
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);

  useEffect(() => {
    if (listed) return;
    const controller = new AbortController();
    api<Application>(paths.application(applicationId), { signal: controller.signal })
      .then((data) => setApp({ kind: 'ready', data }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setApp(failedLoad(error));
      });
    return () => controller.abort();
  }, [applicationId, listed]);

  if (app.kind === 'loading') {
    return (
      <aside className="w-96 flex-none p-5 text-neutral-300" role="status">
        Loading…
      </aside>
    );
  }
  if (app.kind !== 'ready') {
    return (
      <aside
        data-testid={`${id}.panel-missing`}
        className="w-96 flex-none rounded-xl border border-neutral-800 bg-neutral-900 p-5 text-sm"
      >
        This application couldn't be found.
      </aside>
    );
  }
  const data = app.data;
  const own = data.user === me?.id;
  const decidedAlready = data.status !== 'pending';
  const decidedByMe = decidedAlready && !!me && data.decided_by === me.id;

  async function decide(kind: 'approve' | 'reject') {
    setSending(true);
    setFailed(null);
    try {
      const done =
        kind === 'approve'
          ? await api<Application>(paths.approve(data.id), { method: 'POST' })
          : await api<Application>(paths.reject(data.id), {
              method: 'POST',
              body: { reason: note.trim() || null },
            });
      if (kind === 'approve') onApproved(done);
      else onRejected(done);
    } catch (error) {
      setSending(false);
      if (error instanceof ApiError && error.status === 409) {
        // Another Admin decided first: show their decision, read again.
        try {
          setApp({ kind: 'ready', data: await api<Application>(paths.application(data.id)) });
          setRejecting(false);
        } catch {
          setFailed('Already decided by another admin. Nothing was changed by you.');
        }
        return;
      }
      if (error instanceof ApiError && error.status === 404) {
        setFailed('This application no longer exists. Nothing was changed by you.');
        return;
      }
      if (error instanceof ApiError && error.status === 422) {
        setFailed('Check the note, then try again.');
        return;
      }
      setFailed(
        kind === 'approve'
          ? "The application wasn't approved. Nothing has changed. Try again."
          : "The application wasn't rejected. Nothing has changed. Try again.",
      );
    }
  }

  return (
    <aside
      data-testid={`${id}.panel`}
      aria-label={`Application from @${data.username}`}
      className="flex w-96 flex-none flex-col gap-4 rounded-xl border border-neutral-800 bg-neutral-900 p-5"
    >
      <div className="flex items-center gap-3">
        <span
          aria-hidden="true"
          className="grid h-12 w-12 place-items-center rounded-full bg-sky-800 font-bold"
        >
          {initials(data.username)}
        </span>
        <span className="flex flex-col">
          <span className="font-semibold">@{data.username}</span>
          <span className="text-xs text-neutral-400">Joined {formatDay(data.registered_at)}</span>
        </span>
      </div>
      <dl className="flex flex-col gap-3 text-sm">
        <PanelFact name="Account type">{accountTypeLabel(data.account_type)}</PanelFact>
        <PanelFact name="Description">
          <span className="whitespace-pre-wrap">{data.description}</span>
        </PanelFact>
        <PanelFact name="Supporting link">
          <a
            href={data.link}
            target="_blank"
            rel="noopener noreferrer nofollow"
            className="break-all text-rose-300 hover:underline"
          >
            {data.link}
            <span className="sr-only"> (opens in a new tab)</span>
          </a>
        </PanelFact>
        <PanelFact name="Submitted">{formatLongDateTime(data.created_at)}</PanelFact>
      </dl>
      <a
        href={`/u/${encodeURIComponent(data.username)}`}
        target="_blank"
        rel="noopener noreferrer"
        className="self-start text-sm font-semibold text-rose-300 hover:underline"
      >
        View cinema <span aria-hidden="true">↗</span>
        <span className="sr-only">(opens in a new tab)</span>
      </a>
      {decidedAlready ? (
        <>
          <div
            role="status"
            data-testid={`${id}.already-decided`}
            className="flex flex-col gap-1 rounded-lg border border-sky-900 bg-sky-950 px-3 py-2 text-sm"
          >
            <span className="font-semibold">
              {decidedByMe ? 'Already decided' : 'Already decided by another admin'}
            </span>
            <span>{decidedText(data, decidedByMe)}</span>
          </div>
          <button type="button" onClick={onNext} className={smallButton}>
            Next application
          </button>
        </>
      ) : own ? (
        <p className="text-sm text-neutral-300" data-testid={`${id}.own`}>
          You can't decide on your own application. Ask another admin.
        </p>
      ) : rejecting ? (
        <div className="flex flex-col gap-2">
          <label htmlFor={`${id}-note`} className="flex justify-between text-xs font-semibold">
            Note to the applicant · optional
            <span className="font-mono text-neutral-400">
              {note.length} / {NOTE_MAX}
            </span>
          </label>
          <textarea
            id={`${id}-note`}
            data-testid={`${id}.note`}
            value={note}
            maxLength={NOTE_MAX}
            aria-describedby={`${id}-note-help`}
            onChange={(event) => setNote(event.target.value)}
            className={reasonStyle}
          />
          <span id={`${id}-note-help`} className="text-xs text-neutral-400">
            Shown as the reason on their status card and notification.
          </span>
          {failed && <ActionError testId={`${id}.action-error`}>{failed}</ActionError>}
          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={() => setRejecting(false)}
              className={dialogButtons.cancel}
            >
              Back
            </button>
            <button
              type="button"
              data-testid={`${id}.reject-confirm`}
              disabled={sending}
              onClick={() => void decide('reject')}
              className={dialogButtons.cancel}
            >
              {sending ? 'Rejecting' : 'Reject application'}
            </button>
          </div>
        </div>
      ) : (
        <>
          {failed && <ActionError testId={`${id}.action-error`}>{failed}</ActionError>}
          <div className="flex justify-end gap-2">
            <button
              type="button"
              data-testid={`${id}.reject`}
              disabled={sending}
              onClick={() => {
                setFailed(null);
                setRejecting(true);
              }}
              className={dialogButtons.cancel}
            >
              Reject
            </button>
            <button
              type="button"
              data-testid={`${id}.approve`}
              disabled={sending}
              onClick={() => void decide('approve')}
              className={dialogButtons.primary}
            >
              {sending ? 'Approving' : 'Approve'}
            </button>
          </div>
        </>
      )}
    </aside>
  );
}

function PanelFact({ name, children }: { name: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5">
      <dt className="font-mono text-[10px] tracking-widest text-neutral-400 uppercase">{name}</dt>
      <dd>{children}</dd>
    </div>
  );
}
