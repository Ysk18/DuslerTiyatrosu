import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { api } from '../api/client.ts';
import { Button, Dialog, Icon, ReportSheet } from '../design/index.ts';
import BlockDialog from './BlockDialog.tsx';
import { safetyCopy, useSafetyAction } from './safety.ts';

type Kind = Schemas['ContentKind'];
type Reason = Schemas['ReportReason'];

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
        actions={
          <>
            {props.blockable && (
              <Button
                variant="destructive"
                testId="W-SAFETY-03.also-block"
                onClick={() => setStage('block')}
              >
                Also block @{props.blockable.username}
              </Button>
            )}
            <Button variant="primary" testId="W-SAFETY-03.done" onClick={props.onClose}>
              Done
            </Button>
          </>
        }
      >
        <Icon name="check_circle" filled size={40} className="-order-1 text-success-text" />
        <p data-testid="W-SAFETY-03.thanks" className="type-body-l text-text-secondary">
          Moderators will review it. They won't know it was you.
        </p>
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
  const cancel = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (action.gone) cancel.current?.focus();
  }, [action.gone]);
  const title = target.kind === 'user' ? `Report @${username ?? 'user'}` : TITLES[target.kind];

  async function send() {
    if (reason === null) {
      setMissingReason(true);
      return;
    }
    const text = comment.trim();
    const body: Schemas['NewReport'] = { target, reason, comment: text === '' ? null : text };
    if (await action.run(() => api('/api/reports', { method: 'POST', body }))) onSent();
  }

  const noReason = missingReason && reason === null;
  return (
    <ReportSheet
      title={title}
      context={context}
      quote={quote}
      reasons={REASONS}
      reason={reason}
      onReason={(value) => setReason(value as Reason)}
      comment={comment}
      onComment={setComment}
      error={noReason ? safetyCopy.chooseReason : action.error}
      errorDetail={action.gone ? safetyCopy.goneDetail : undefined}
      missingReason={noReason}
      gone={action.gone}
      sending={action.busy}
      rateLimitedUntil={action.waitUntil}
      onSubmit={() => void send()}
      onCancel={onClose}
      cancelRef={cancel}
      returnFocusTo={opener}
    />
  );
}
