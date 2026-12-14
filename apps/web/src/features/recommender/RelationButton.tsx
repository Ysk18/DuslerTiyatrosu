import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { conversationErrorText, openConversation } from '../chat/data.ts';
import Dialog from './Dialog.tsx';

type Relation = Schemas['Relation'];
type User = Schemas['UserCard'];
type Open = 'none' | 'withdraw' | 'decline' | 'matched';

const primary =
  'rounded-full bg-rose-700 px-4 py-1.5 text-sm font-semibold text-white hover:bg-rose-600 disabled:opacity-60';
const secondary =
  'rounded-full border border-neutral-600 px-4 py-1.5 text-sm font-semibold text-neutral-100 hover:border-neutral-400 disabled:opacity-60';

/** A `409`: the request exists already (another tab, a double click) or the users are matched. */
function isConflict(error: unknown): boolean {
  return error instanceof ApiError && error.code === 'conflict';
}

/** What the user reads when a call fails. */
function failureText(error: unknown, name: string): string {
  if (isConflict(error)) return `You've already sent ${name} a request, or you're already matched.`;
  if (error instanceof ApiError) {
    if (error.code === 'rate_limited') {
      return "You've sent a lot of match requests today. Try again later.";
    }
    if (error.code === 'not_found') return "This person isn't available.";
  }
  return 'Something went wrong. Please try again in a moment.';
}

/**
 * Where the viewer stands with `user`, with the action for it (`C-RELATION-BUTTON`, FR-09.4):
 * Send request · Request sent (Withdraw) · Accept / Decline · Message. Withdraw and Decline ask
 * first; the other user is never told. Message opens the private conversation (FR-11.12), as
 * does the matched moment, which can also visit their cinema. `onChange` gets the new relation
 * after a call succeeded, and the unchanged one after a `409`, when the shown relation is out of
 * date: the page reloads.
 */
export default function RelationButton({
  user,
  relation,
  onChange,
}: {
  user: User;
  relation: Relation;
  onChange: (next: Relation) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const [open, setOpen] = useState<Open>('none');
  const navigate = useNavigate();
  const name = user.username;
  const id = encodeURIComponent(user.id);

  async function run(call: () => Promise<Relation>) {
    setBusy(true);
    setFailure(null);
    try {
      const next = await call();
      if (next === 'matched') {
        // Reported when the dialog closes, so a list that refreshes on the change does not
        // remove the dialog with its row.
        setOpen('matched');
      } else {
        setOpen('none');
        onChange(next);
      }
    } catch (error) {
      setOpen('none');
      setFailure(failureText(error, name));
      if (isConflict(error)) onChange(relation);
    } finally {
      setBusy(false);
    }
  }

  const closeMatched = () => {
    setOpen('none');
    setFailure(null);
    onChange('matched');
  };

  /**
   * Opens the conversation, or says why it could not. From the matched moment the text shows in
   * the moment, which stays open: the match is reported only when it closes, so a list that
   * reloads on the change does not take the text away with its row.
   */
  async function message() {
    setBusy(true);
    setFailure(null);
    try {
      navigate(await openConversation(user.id));
    } catch (error) {
      setFailure(conversationErrorText(error));
    } finally {
      setBusy(false);
    }
  }

  const send = () =>
    run(async () => {
      const answer = await api<Schemas['MatchRequestSent']>('/api/matches/requests', {
        method: 'POST',
        body: { user_id: user.id } satisfies Schemas['NewMatchRequest'],
      });
      return answer.outcome === 'matched' ? 'matched' : 'request_sent';
    });
  const withdraw = () =>
    run(async () => {
      await api(`/api/matches/requests/${id}`, { method: 'DELETE' });
      return 'none';
    });
  const accept = () =>
    run(async () => {
      await api(`/api/matches/requests/${id}/approve`, { method: 'POST' });
      return 'matched';
    });
  const decline = () =>
    run(async () => {
      await api(`/api/matches/requests/${id}/decline`, { method: 'POST' });
      return 'none';
    });

  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap gap-2">
        {relation === 'none' && (
          <button
            type="button"
            className={primary}
            disabled={busy}
            aria-label={`Send match request to ${name}`}
            data-testid="C-RELATION-BUTTON.send"
            onClick={() => void send()}
          >
            Send request
          </button>
        )}
        {relation === 'request_sent' && (
          <button
            type="button"
            className={`${secondary} border-dashed text-neutral-300`}
            disabled={busy}
            aria-label={`Request sent to ${name}. Withdraw`}
            data-testid="C-RELATION-BUTTON.withdraw"
            onClick={() => setOpen('withdraw')}
          >
            Request sent
          </button>
        )}
        {relation === 'request_received' && (
          <>
            <button
              type="button"
              className={primary}
              disabled={busy}
              aria-label={`Accept match request from ${name}`}
              data-testid="C-RELATION-BUTTON.accept"
              onClick={() => void accept()}
            >
              Accept
            </button>
            <button
              type="button"
              className={secondary}
              disabled={busy}
              aria-label={`Decline match request from ${name}`}
              data-testid="C-RELATION-BUTTON.decline"
              onClick={() => setOpen('decline')}
            >
              Decline
            </button>
          </>
        )}
        {relation === 'matched' && (
          <button
            type="button"
            className={secondary}
            disabled={busy}
            aria-label={`Message ${name}`}
            data-testid="C-RELATION-BUTTON.message"
            onClick={() => void message()}
          >
            Message
          </button>
        )}
      </div>
      {failure && open !== 'matched' && (
        <p role="alert" data-testid="C-RELATION-BUTTON.error" className="text-sm text-rose-300">
          {failure}
        </p>
      )}

      {open === 'withdraw' && (
        <Dialog
          title="Withdraw your request?"
          testId="W-TWINS-02.withdraw-confirmation"
          onClose={() => setOpen('none')}
        >
          <p>{name} won't be told. You can send a new request any time.</p>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              data-testid="W-TWINS-02.withdraw-confirmation.keep"
              className={secondary}
              onClick={() => setOpen('none')}
            >
              Keep request
            </button>
            <button
              type="button"
              className={primary}
              disabled={busy}
              data-testid="W-TWINS-02.withdraw-confirmation.confirm"
              onClick={() => void withdraw()}
            >
              Withdraw
            </button>
          </div>
        </Dialog>
      )}
      {open === 'decline' && (
        <Dialog
          title={`Decline ${name}'s request?`}
          testId="W-TWINS-02.decline-confirmation"
          onClose={() => setOpen('none')}
        >
          <p>{name} won't be told. You can still send them a request later.</p>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              data-testid="W-TWINS-02.decline-confirmation.keep"
              className={secondary}
              onClick={() => setOpen('none')}
            >
              Keep request
            </button>
            <button
              type="button"
              className={primary}
              disabled={busy}
              data-testid="W-TWINS-02.decline-confirmation.confirm"
              onClick={() => void decline()}
            >
              Decline
            </button>
          </div>
        </Dialog>
      )}
      {open === 'matched' && (
        <Dialog
          title={`You're matched with ${name}`}
          testId="W-TWINS-02.accepted-matched-moment"
          onClose={closeMatched}
        >
          <p>You can message each other now, and you'll see what {name} shares with matches.</p>
          {failure && (
            <p
              role="alert"
              data-testid="W-TWINS-02.accepted-matched-moment.error"
              className="text-sm text-rose-300"
            >
              {failure}
            </p>
          )}
          <div className="flex flex-wrap justify-end gap-2">
            <button
              type="button"
              data-testid="W-TWINS-02.accepted-matched-moment.close"
              className={secondary}
              onClick={closeMatched}
            >
              Close
            </button>
            <Link
              to={`/u/${encodeURIComponent(name)}`}
              data-testid="W-TWINS-02.accepted-matched-moment.visit-cinema"
              className={secondary}
            >
              Visit cinema
            </Link>
            <button
              type="button"
              className={primary}
              disabled={busy}
              data-testid="W-TWINS-02.accepted-matched-moment.message"
              onClick={() => void message()}
            >
              Message
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}
