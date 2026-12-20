import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { paths } from '../../../app/paths.ts';
import { Button, MatchBadge, type Relation, RelationButton } from '../../../design/index.ts';
import { endpoints, rateLimitUntil } from '../data.ts';

type MatchesDto = { matches: { user: { id: string } }[] };
type RequestsDto = { received: { user: { id: string } }[]; sent: { user: { id: string } }[] };

/** What the match routes say went wrong (`copy.md`, the twins area's words). */
function relationError(error: unknown, username: string): string {
  if (error instanceof ApiError) {
    if (error.status === 409)
      return `You’ve already sent ${username} a request, or you’re already matched.`;
    if (error.code === 'rate_limited')
      return 'You’ve sent a lot of match requests today. Try again later.';
    if (error.status === 404) return 'This person isn’t available.';
  }
  return 'Something went wrong. Please try again in a moment.';
}

/**
 * The visitor's actions on a cinema (W-PROFILE-01): the taste match when the visited user is
 * one of their twins, Message (only once both approved the match; its reason shows before) and
 * the relation button. The relation comes from the matches and requests lists; the percent from
 * `GET /api/matches/twins/{id}`, which answers only for the caller's twins (no badge otherwise).
 */
export function VisitorActions({
  user,
  more,
}: {
  user: { id: string; username: string };
  /** The ⋯ menu, kept on the row of the main actions. */
  more?: ReactNode;
}) {
  const navigate = useNavigate();
  const [relation, setRelation] = useState<Relation | null>(null);
  const [percent, setPercent] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [limited, setLimited] = useState<number | null>(null);
  const [opening, setOpening] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    const signal = controller.signal;
    Promise.all([
      api<MatchesDto>(endpoints.matches, { signal }),
      api<RequestsDto>(endpoints.requests, { signal }),
    ])
      .then(([matches, requests]) => {
        const has = (list: { user: { id: string } }[]) => list.some((m) => m.user.id === user.id);
        setRelation(
          has(matches.matches)
            ? 'matched'
            : has(requests.sent)
              ? 'sent'
              : has(requests.received)
                ? 'received'
                : 'none',
        );
      })
      .catch(() => {
        if (!signal.aborted) setRelation('none');
      });
    api<Schemas['TwinDetail']>(endpoints.twin(user.id), { signal })
      .then((twin) => setPercent(twin.match_percent))
      .catch(() => {
        // Not one of the caller's twins: no badge.
      });
    return () => controller.abort();
  }, [user.id]);

  async function act(run: () => Promise<Relation>) {
    setBusy(true);
    setError(null);
    try {
      setRelation(await run());
    } catch (failure) {
      setLimited(rateLimitUntil(failure));
      setError(relationError(failure, user.username));
    } finally {
      setBusy(false);
    }
  }

  async function message() {
    setOpening(true);
    setError(null);
    try {
      const opened = await api<Schemas['OpenedConversationView']>(endpoints.conversations, {
        method: 'POST',
        body: { user_id: user.id },
      });
      navigate(paths.room(opened.room));
    } catch (failure) {
      setError(
        failure instanceof ApiError && failure.status === 404
          ? 'This person isn’t available.'
          : failure instanceof ApiError && failure.status === 409
            ? failure.message
            : 'Couldn’t open the conversation. Try again.',
      );
    } finally {
      setOpening(false);
    }
  }

  const matched = relation === 'matched';
  return (
    <div className="flex flex-wrap items-start justify-center gap-3 tablet:justify-end">
      {percent !== null && <MatchBadge percent={percent} />}
      {relation && !matched && (
        <RelationButton
          relation={relation}
          username={user.username}
          size="l"
          busy={busy}
          rateLimitedUntil={limited}
          onSend={() =>
            void act(async () => {
              const answer = await api<{ outcome: 'requested' | 'matched' }>(endpoints.requests, {
                method: 'POST',
                body: { user_id: user.id },
              });
              return answer.outcome === 'matched' ? 'matched' : 'sent';
            })
          }
          onWithdraw={() =>
            void act(async () => {
              await api(endpoints.request(user.id), { method: 'DELETE' });
              return 'none';
            })
          }
          onAccept={() =>
            void act(async () => {
              await api(`${endpoints.request(user.id)}/approve`, { method: 'POST' });
              return 'matched';
            })
          }
          onDecline={() =>
            void act(async () => {
              await api(`${endpoints.request(user.id)}/decline`, { method: 'POST' });
              return 'none';
            })
          }
        />
      )}
      {/* Message and the ⋯ menu stay side by side: the menu opens to the left of its button, so
          on a phone it must sit at the row's right end to stay on screen (UI-018). */}
      <span className="flex items-start gap-3">
        {/* Message is the page's own button (W-PROFILE-01.message): unlike RelationButton's
            `onMessage` (matched only), it stays visible, disabled with the reason, before the
            match, as the frame draws it. */}
        <Button
          variant={matched ? 'primary' : 'secondary'}
          icon="chat_bubble"
          testId="W-PROFILE-01.message"
          loading={opening}
          loadingLabel="Opening"
          disabledReason={matched ? undefined : 'Available after you both approve the match'}
          onClick={() => void message()}
        >
          Message
        </Button>
        {more}
      </span>
      {error && (
        <p
          role="alert"
          data-testid="C-RELATION-BUTTON.error"
          className="w-full type-body-m text-danger-text"
        >
          {error}
        </p>
      )}
    </div>
  );
}
