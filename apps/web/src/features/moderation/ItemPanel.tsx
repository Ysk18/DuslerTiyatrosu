import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useCurrentUser } from '../../api/session.ts';
import {
  buttonStyles,
  filterLabel,
  KIND_LABELS,
  KIND_NOUNS,
  messageOf,
  pages,
  paths,
  reportLabel,
  useLoad,
  veilReason,
  when,
  type Decision,
  type QueueItem,
} from './data.ts';
import { LoadProblem, Veil } from './parts.tsx';
import RemoveDialog from './RemoveDialog.tsx';
import SuspendDialog from './SuspendDialog.tsx';

const id = 'W-MOD-01';

const capitalised = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/**
 * One open item beside the queue (W-MOD-01.item-open): the content, its reports with the
 * reporters (staff only, FR-02.8) and the filter's flags, and the decisions. `onClosed` gets
 * the sentence for the status line once the item is closed; `onDropped` takes it off the queue
 * after another moderator closed it.
 */
export default function ItemPanel({
  item,
  onClosed,
  onDropped,
}: {
  item: QueueItem;
  onClosed: (message: string) => void;
  onDropped: () => void;
}) {
  const [state, reload] = useLoad<Schemas['QueueItemDetail']>(paths.item(item.id));
  const [removing, setRemoving] = useState(false);
  const [suspending, setSuspending] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [closedBy, setClosedBy] = useState<string | null>(null);
  const noun = KIND_NOUNS[item.target.kind];
  // D9: the server refuses a decision about one's own content, so the buttons are off.
  const me = useCurrentUser();
  const own = me !== null && item.author_id === me.id;

  async function dismiss() {
    setBusy(true);
    setError(null);
    try {
      await api<Decision>(paths.decision(item.id), {
        method: 'POST',
        body: { action: 'dismiss' },
      });
      onClosed(`Dismissed. The ${noun} stays.`);
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 409) setClosedBy(failure.message);
      else setError(messageOf(failure));
      setBusy(false);
    }
  }

  const veil = veilReason(item);
  return (
    <section
      data-testid={`${id}.panel`}
      aria-labelledby={`${id}-panel-title`}
      className="flex flex-col gap-4 rounded-lg border border-neutral-800 bg-neutral-900 p-4"
    >
      <header>
        <p className="text-xs tracking-wide text-neutral-400 uppercase">
          {KIND_LABELS[item.target.kind]} · opened {when(item.opened_at)}
        </p>
        <h2 id={`${id}-panel-title`} className="text-lg font-bold">
          {KIND_LABELS[item.target.kind]} by @{item.author_name}
        </h2>
      </header>
      <Veil text={item.text} reason={veil} />
      <nav aria-label="History" className="flex flex-wrap gap-3 text-sm">
        <Link className="text-rose-300 underline" to={pages.contentHistory(item.target)}>
          Content history
        </Link>
        {item.author_id && (
          <Link className="text-rose-300 underline" to={pages.userHistory(item.author_id)}>
            History of @{item.author_name}
          </Link>
        )}
      </nav>

      <LoadProblem state={state} missing="This item is gone." retry={reload} />
      {state.kind === 'ready' && (
        <div className="flex flex-col gap-3">
          <h3 className="text-sm font-semibold text-neutral-300">Reports and flags · staff only</h3>
          <ul className="flex flex-col gap-2 text-sm">
            {state.data.reports.map((report) => (
              <li key={`${report.reporter_name}-${report.created_at}`}>
                <p>
                  <span className="font-semibold">{report.reporter_name}</span> ·{' '}
                  {reportLabel(report.reason)} · {when(report.created_at)}
                </p>
                {report.comment && (
                  <p className="break-words whitespace-pre-wrap text-neutral-300">
                    {report.comment}
                  </p>
                )}
              </li>
            ))}
            {state.data.flags.map((flag) => (
              <li key={flag.created_at}>
                <p>
                  <span className="font-semibold text-amber-300">Content filter</span> ·{' '}
                  {flag.reasons.map(filterLabel).join(', ')} · {when(flag.created_at)}
                </p>
              </li>
            ))}
          </ul>
        </div>
      )}
      {state.kind === 'ready' && state.data.spoiler_marks.length > 0 && (
        <div className="flex flex-col gap-3" data-testid={`${id}.spoiler-marks`}>
          <h3 className="text-sm font-semibold text-neutral-300">
            Spoiler marks by room moderators · staff only
          </h3>
          <p className="text-sm text-neutral-400">
            Dismiss, or suspend the author. Messages deleted since stay here.
          </p>
          <ul className="flex flex-col gap-3 text-sm">
            {state.data.spoiler_marks.map((mark) => (
              <li key={mark.message_id} className="flex flex-col gap-1">
                <p>
                  <span className="font-semibold">{mark.marked_by_name}</span> · in {mark.room_name}{' '}
                  · {when(mark.marked_at)}
                </p>
                <Veil text={mark.text} reason="spoiler" />
              </li>
            ))}
          </ul>
        </div>
      )}

      {closedBy ? (
        <div
          data-testid={`${id}.already-closed`}
          role="alert"
          className="rounded border border-sky-800 bg-sky-950 p-3 text-sm"
        >
          <p className="font-semibold">Already closed by another moderator</p>
          <p>{closedBy}</p>
          <button
            type="button"
            data-testid={`${id}.next-item`}
            className={`${buttonStyles.secondary} mt-2`}
            onClick={onDropped}
          >
            Next item
          </button>
        </div>
      ) : (
        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            data-testid={`${id}.dismiss`}
            className={buttonStyles.secondary}
            disabled={busy || own}
            aria-describedby={own ? `${id}-own-content` : undefined}
            onClick={dismiss}
          >
            Dismiss
          </button>
          <button
            type="button"
            data-testid={`${id}.remove`}
            className={buttonStyles.danger}
            disabled={busy || own}
            aria-describedby={own ? `${id}-own-content` : undefined}
            onClick={() => setRemoving(true)}
          >
            Remove…
          </button>
          <button
            type="button"
            data-testid={`${id}.suspend-author`}
            className={buttonStyles.danger}
            disabled={busy || own || item.author_id === null}
            aria-describedby={
              own ? `${id}-own-content` : item.author_id === null ? `${id}-no-author` : undefined
            }
            onClick={() => setSuspending(true)}
          >
            Suspend author…
          </button>
          {own && (
            <p
              id={`${id}-own-content`}
              data-testid={`${id}.own-content`}
              className="w-full text-sm text-neutral-400"
            >
              This is about your own content. Another moderator decides.
            </p>
          )}
          {item.author_id === null && (
            <p id={`${id}-no-author`} className="w-full text-sm text-neutral-400">
              The author deleted their account.
            </p>
          )}
        </div>
      )}
      {error && (
        <p role="alert" className="text-sm text-orange-300">
          {error}
        </p>
      )}

      {removing && (
        <RemoveDialog
          item={item}
          onRemoved={() => onClosed(`${capitalised(noun)} removed. The author was told.`)}
          onConflict={(message) => {
            setRemoving(false);
            setClosedBy(message);
          }}
          onCancel={() => setRemoving(false)}
        />
      )}
      {suspending && (
        <SuspendDialog
          item={item}
          onSuspended={(decision) =>
            onClosed(
              `${capitalised(noun)} removed and @${item.author_name} suspended until ${
                decision.suspended_until ? when(decision.suspended_until) : 'the end date'
              }.`,
            )
          }
          onConflict={(message) => {
            setSuspending(false);
            setClosedBy(message);
          }}
          onCancel={() => setSuspending(false)}
        />
      )}
    </section>
  );
}
