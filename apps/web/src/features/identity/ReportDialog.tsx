import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useId, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import BlockDialog from './BlockDialog.tsx';
import Dialog from './Dialog.tsx';
import { safetyCopy, useSafetyAction, waitingLabel } from './safety.ts';
import { buttonStyles } from './styles.ts';

type Kind = Schemas['ContentKind'];
type Reason = Schemas['ReportReason'];

const COMMENT_LIMIT = 500;

const TITLES: Record<Exclude<Kind, 'user'>, string> = {
  review: 'Report review',
  list: 'Report list',
  message: 'Report message',
  room: 'Report room',
  movie_night: 'Report Movie Night',
  film_event: 'Report Film Event',
};

const REASONS: [Reason, string][] = [
  ['spam', 'Spam'],
  ['harassment', 'Harassment'],
  ['hate_speech', 'Hate speech'],
  ['sexual_content', 'Sexual content'],
  ['spoiler', 'Spoiler'],
  ['other', 'Other'],
];

export interface ReportDialogProps {
  /** What is reported: `kind` and the owning area's id (a user id for `user`). */
  target: { kind: Kind; id: string };
  /** The reported user's name, for the title "Report @name" when `kind` is `user`. */
  username?: string;
  /** One line under the title: "Review by @name on Past Lives", "In Slow Cinema Club". */
  context?: string;
  /** A reported message, shown as a quote with its author's name. */
  quote?: { text: string; author: string };
  /** The author, when the page knows their user id: the thanks then offer "Also block @name". */
  blockable?: { id: string; username: string };
  onClose: () => void;
  /** After "Also block" blocked the author; the page shows `blockedToast` and leaves. */
  onBlocked?: (username: string) => void;
}

/**
 * W-SAFETY-03 · Report dialog (FR-02.8, FR-15.5) for users, reviews, lists, messages, rooms,
 * Movie Nights and Film Events: a reason, an optional comment of up to 500 characters, then
 * `POST /api/reports`. Moderators see the report; the reported user never learns who sent it.
 * Reporting the same target again counts once on the server, so a second report is simply
 * thanked. Hidden or removed content answers `404` ("no longer available").
 */
export default function ReportDialog(props: ReportDialogProps) {
  const [stage, setStage] = useState<'form' | 'thanks' | 'block'>('form');
  // Each stage is its own dialog, so the opener is kept here: the focus goes back to the page's
  // Report button, never to a button of a stage that is gone.
  const [opener] = useState(() =>
    typeof document === 'undefined' ? null : (document.activeElement as HTMLElement | null),
  );

  if (stage === 'block' && props.blockable) {
    return (
      <BlockDialog
        user={props.blockable}
        onClose={props.onClose}
        onBlocked={(username) => (props.onBlocked ? props.onBlocked(username) : props.onClose())}
        returnFocusTo={opener}
      />
    );
  }
  if (stage === 'thanks') {
    return (
      <Dialog
        testId="W-SAFETY-03"
        title="Thanks for reporting"
        onClose={props.onClose}
        returnFocusTo={opener}
      >
        <p data-testid="W-SAFETY-03.thanks" className="text-neutral-300">
          Moderators will review it. They won't know it was you.
        </p>
        <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
          {props.blockable && (
            <button
              type="button"
              data-testid="W-SAFETY-03.also-block"
              onClick={() => setStage('block')}
              className={buttonStyles.danger}
            >
              Also block @{props.blockable.username}
            </button>
          )}
          <button
            type="button"
            data-testid="W-SAFETY-03.done"
            onClick={props.onClose}
            className={`${buttonStyles.primary} h-10`}
          >
            Done
          </button>
        </div>
      </Dialog>
    );
  }
  return <ReportForm {...props} opener={opener} onSent={() => setStage('thanks')} />;
}

function ReportForm({
  target,
  username,
  context,
  quote,
  onClose,
  onSent,
  opener,
}: ReportDialogProps & { onSent: () => void; opener: HTMLElement | null }) {
  const [reason, setReason] = useState<Reason | null>(null);
  const [comment, setComment] = useState('');
  const [missingReason, setMissingReason] = useState(false);
  const action = useSafetyAction();
  const reasonId = useId();
  const commentId = useId();
  const errorId = useId();
  const cancel = useRef<HTMLButtonElement>(null);
  // Send disappears when the content is gone: keep the focus inside the dialog.
  useEffect(() => {
    if (action.gone) cancel.current?.focus();
  }, [action.gone]);
  const title = target.kind === 'user' ? `Report @${username ?? 'user'}` : TITLES[target.kind];

  async function send(event: FormEvent) {
    event.preventDefault();
    if (reason === null) {
      setMissingReason(true);
      return;
    }
    const text = comment.trim();
    const body: Schemas['NewReport'] = { target, reason, comment: text === '' ? null : text };
    if (await action.run(() => api('/api/reports', { method: 'POST', body }))) onSent();
  }

  const noReason = missingReason && reason === null;
  const error = noReason ? safetyCopy.chooseReason : action.error;
  return (
    <Dialog testId="W-SAFETY-03" title={title} onClose={onClose} returnFocusTo={opener}>
      <form onSubmit={(event) => void send(event)} className="flex flex-col gap-4" noValidate>
        {context && <p className="-mt-2 text-sm text-neutral-400">{context}</p>}
        {quote && (
          <figure className="rounded-xl bg-neutral-800 p-3 text-sm">
            <blockquote className="[overflow-wrap:anywhere]">{quote.text}</blockquote>
            <figcaption className="mt-1 text-neutral-400">{quote.author}</figcaption>
          </figure>
        )}
        <p id={reasonId} className="text-sm font-semibold text-neutral-200">
          Reason
        </p>
        <div
          role="radiogroup"
          aria-labelledby={reasonId}
          aria-invalid={noReason || undefined}
          aria-describedby={noReason ? errorId : undefined}
          className="grid grid-cols-1 gap-2 sm:grid-cols-2"
        >
          {REASONS.map(([value, label]) => (
            <label
              key={value}
              className="flex cursor-pointer items-center gap-2 rounded-xl border border-neutral-700 px-3 py-2.5 has-checked:border-rose-400 has-checked:bg-rose-950 has-focus-visible:outline-2 has-focus-visible:outline-rose-400"
            >
              <input
                type="radio"
                name="report-reason"
                value={value}
                checked={reason === value}
                data-testid={`W-SAFETY-03.reason-${value.replace('_', '-')}`}
                onChange={() => setReason(value)}
                className="accent-rose-500"
              />
              {label}
            </label>
          ))}
        </div>
        <div className="flex flex-col gap-1.5">
          <label htmlFor={commentId} className="text-sm font-semibold text-neutral-200">
            Comment (optional)
          </label>
          <textarea
            id={commentId}
            data-testid="W-SAFETY-03.comment"
            value={comment}
            maxLength={COMMENT_LIMIT}
            rows={3}
            placeholder="What happened? Moderators read this."
            onChange={(event) => setComment(event.target.value)}
            className="w-full rounded-xl border border-neutral-600 bg-neutral-900 p-3 text-neutral-100 placeholder:text-neutral-500 focus:border-rose-400 focus:ring-2 focus:ring-rose-400/30 focus:outline-none"
          />
          <p data-testid="W-SAFETY-03.count" className="self-end text-xs text-neutral-400">
            {comment.length} / {COMMENT_LIMIT}
          </p>
        </div>
        {error && (
          <div role="alert" className="text-sm text-orange-300">
            <p id={errorId}>{error}</p>
            {action.gone && <p className="text-neutral-400">{safetyCopy.goneDetail}</p>}
          </div>
        )}
        <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
          <button
            ref={cancel}
            type="button"
            data-testid="W-SAFETY-03.cancel"
            onClick={onClose}
            className={buttonStyles.small}
          >
            Cancel
          </button>
          {!action.gone && (
            <button
              type="submit"
              data-testid="W-SAFETY-03.send"
              disabled={action.busy || action.wait > 0}
              aria-disabled={reason === null}
              className={`${buttonStyles.primary} h-10`}
            >
              {waitingLabel('Send report', action.wait)}
            </button>
          )}
        </div>
      </form>
    </Dialog>
  );
}
