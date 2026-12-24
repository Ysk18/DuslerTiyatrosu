import { useCallback, useState } from 'react';
import { api } from '../../../api/client.ts';
import type { Relation } from '../../../design/index.ts';
import {
  clearRequestNotice,
  endpoints,
  rateLimitUntil,
  relationError,
  type UserCard,
} from '../data.ts';

/** A confirmation waiting for an answer (Decline or Withdraw, copy.md TWINS). */
export type Asking = { kind: 'decline' | 'withdraw'; user: UserCard } | null;

/** The matched moment: who, and the match when it is known. */
export type Matched = { user: UserCard; percent: number | null } | null;

/** A relation changed here, and the relation it was changed from. */
type Change = { from: Relation; to: Relation };

/**
 * The relation calls of the twins page (C-RELATION-BUTTON): send, withdraw (after asking),
 * accept, decline (after asking). Keeps each user's relation as changed here until the lists
 * load a relation other than the one it was changed from (a live reload wins), busy and error
 * state, and the rate limit of Send; `onChanged(user, relation)` lets the page move the user
 * between its lists. `onPressed()` runs as a button is pressed, before anything changes.
 */
export function useRelations(
  onChanged: (user: UserCard, relation: Relation) => void,
  onPressed: () => void = () => {},
) {
  const [changed, setChanged] = useState<Record<string, Change>>({});
  const [busy, setBusy] = useState<string | null>(null);
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [limited, setLimited] = useState<number | null>(null);
  const [asking, setAsking] = useState<Asking>(null);
  const [matched, setMatched] = useState<Matched>(null);

  const run = useCallback(
    async (
      user: UserCard,
      from: Relation,
      call: () => Promise<Relation>,
      percent: number | null = null,
    ) => {
      setBusy(user.id);
      setErrors((current) => ({ ...current, [user.id]: '' }));
      try {
        const next = await call();
        setChanged((current) => ({ ...current, [user.id]: { from, to: next } }));
        onChanged(user, next);
        if (next === 'matched') setMatched({ user, percent });
        return true;
      } catch (error) {
        setLimited(rateLimitUntil(error));
        setErrors((current) => ({ ...current, [user.id]: relationError(error, user.username) }));
        return false;
      } finally {
        setBusy(null);
      }
    },
    [onChanged],
  );

  const send = (user: UserCard, percent: number | null) => {
    onPressed();
    void run(
      user,
      'none',
      async () => {
        const answer = await api<{ outcome: 'requested' | 'matched' }>(endpoints.requests, {
          method: 'POST',
          body: { user_id: user.id },
        });
        return answer.outcome === 'matched' ? 'matched' : 'sent';
      },
      percent,
    );
  };

  const accept = (user: UserCard, percent: number | null) => {
    onPressed();
    void run(
      user,
      'received',
      async () => {
        await api(`${endpoints.request(user.id)}/approve`, { method: 'POST' });
        void clearRequestNotice(user.id);
        return 'matched';
      },
      percent,
    );
  };

  /** Answers the open confirmation. */
  async function confirm() {
    if (!asking) return;
    const { kind, user } = asking;
    await run(user, kind === 'withdraw' ? 'sent' : 'received', async () => {
      if (kind === 'withdraw') {
        await api(endpoints.request(user.id), { method: 'DELETE' });
      } else {
        await api(`${endpoints.request(user.id)}/decline`, { method: 'POST' });
        void clearRequestNotice(user.id);
      }
      return 'none';
    });
    // A failure shows under the user's relation button.
    setAsking(null);
  }

  return {
    /** The relation changed here, while `loaded` is still the one it was changed from. */
    relationOf: (user: UserCard, loaded: Relation) => {
      const change = changed[user.id];
      return change && change.from === loaded ? change.to : loaded;
    },
    busy,
    errorOf: (user: UserCard) => errors[user.id] || null,
    limited,
    send,
    accept,
    ask: (next: Asking) => {
      if (next) onPressed();
      setAsking(next);
    },
    asking,
    confirm,
    matched,
    closeMatched: () => setMatched(null),
  };
}
