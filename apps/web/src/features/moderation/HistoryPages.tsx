import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { useParams } from 'react-router';
import { api } from '../../api/client.ts';
import {
  buttonStyles,
  counts,
  decidedBy,
  decisionReason,
  failedLoad,
  KIND_LABELS,
  messageOf,
  paths,
  useLoad,
  veilReason,
  when,
  type ContentKind,
  type Load,
} from './data.ts';
import { LoadProblem, ReasonChips, Veil } from './parts.tsx';

const ACTION_PAST = { dismiss: 'Dismissed', remove: 'Removed' } as const;

/**
 * W-MOD-05: every queue item of one content item, newest first, with its decision (FR-15.8).
 * Moderators and Admins only.
 */
export function ContentHistoryPage() {
  const id = 'W-MOD-05';
  const { kind = '', contentId = '' } = useParams();
  const [state, reload] = useLoad<Schemas['ItemHistory'][]>(paths.contentHistory(kind, contentId));
  const label = KIND_LABELS[kind as ContentKind] ?? 'Content';
  return (
    <section data-testid={id} className="flex flex-col gap-4 py-6">
      <header>
        <p className="text-xs tracking-wide text-neutral-400 uppercase">Decision history</p>
        <h1 className="text-3xl font-bold">{label} history</h1>
      </header>
      <LoadProblem state={state} missing="Content not found" retry={reload} />
      {state.kind === 'ready' && state.data.length === 0 && (
        <p className="text-neutral-400">No reports or flags for this content.</p>
      )}
      {state.kind === 'ready' && (
        <ol className="flex flex-col gap-3">
          {state.data.map(({ item, decision }) => (
            <li
              key={item.id}
              data-testid={`${id}.item-${item.id}`}
              className="flex flex-col gap-2 rounded-lg border border-neutral-800 p-3"
            >
              <p className="font-semibold">
                {decision
                  ? `${ACTION_PAST[decision.action]} by ${decidedBy(decision)} · ${when(decision.decided_at)}`
                  : 'Open'}
              </p>
              {decision && decisionReason(decision) && (
                <p className="text-sm text-neutral-300">{decisionReason(decision)}</p>
              )}
              <p className="text-sm text-neutral-400">
                Opened {when(item.opened_at)} · @{item.author_name} · {counts(item)}
              </p>
              <ReasonChips reports={item.report_reasons} filter={item.filter_reasons} />
              <Veil text={item.text} reason={veilReason(item)} />
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}

interface History {
  decisions: Schemas['DecisionEntry'][];
  next: string | null;
}

/**
 * W-MOD-04: the decisions about one user's content, newest first, 50 a page (FR-15.8).
 * Moderators and Admins only.
 */
export function UserHistoryPage() {
  const id = 'W-MOD-04';
  const { userId = '' } = useParams();
  const [state, setState] = useState<Load<History>>({ kind: 'loading' });
  const [version, setVersion] = useState(0);
  const [loadingMore, setLoadingMore] = useState(false);
  const [moreError, setMoreError] = useState<string | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['DecisionPage']>(paths.userHistory(userId, null), { signal: controller.signal })
      .then((page) =>
        setState({ kind: 'ready', data: { decisions: page.decisions, next: page.next ?? null } }),
      )
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setState(failedLoad(error));
      });
    return () => controller.abort();
  }, [userId, version]);

  async function loadMore(history: History) {
    setLoadingMore(true);
    setMoreError(null);
    try {
      const page = await api<Schemas['DecisionPage']>(paths.userHistory(userId, history.next));
      setState({
        kind: 'ready',
        data: { decisions: [...history.decisions, ...page.decisions], next: page.next ?? null },
      });
    } catch (error) {
      setMoreError(messageOf(error));
    } finally {
      setLoadingMore(false);
    }
  }

  const history = state.kind === 'ready' ? state.data : null;
  const name = history?.decisions[0]?.author_name;
  return (
    <section data-testid={id} className="flex flex-col gap-4 py-6">
      <header>
        <p className="text-xs tracking-wide text-neutral-400 uppercase">Decision history</p>
        {state.kind === 'ready' && (
          <h1 className="text-3xl font-bold">{name ? `History of @${name}` : 'History'}</h1>
        )}
      </header>
      <LoadProblem
        state={state}
        missing="User not found"
        retry={() => {
          setState({ kind: 'loading' });
          setVersion((v) => v + 1);
        }}
      />
      {history && history.decisions.length === 0 && (
        <p className="text-neutral-400">No decisions about this user's content yet.</p>
      )}
      {history && (
        <ol className="flex flex-col gap-3">
          {history.decisions.map(({ decision, target, text }) => (
            <li
              key={decision.id}
              data-testid={`${id}.decision-${decision.id}`}
              className="flex flex-col gap-1 rounded-lg border border-neutral-800 p-3"
            >
              <p className="font-semibold">
                {KIND_LABELS[target.kind]} {ACTION_PAST[decision.action].toLowerCase()}
              </p>
              {decisionReason(decision) && (
                <p className="text-sm text-neutral-300">{decisionReason(decision)}</p>
              )}
              <p className="text-sm text-neutral-400">
                {decidedBy(decision)} · {when(decision.decided_at)}
              </p>
              <Veil text={text} reason="reported content" />
            </li>
          ))}
        </ol>
      )}
      {history?.next && (
        <button
          type="button"
          data-testid={`${id}.load-more`}
          className={buttonStyles.secondary}
          disabled={loadingMore}
          onClick={() => loadMore(history)}
        >
          {loadingMore ? 'Loading…' : 'Load more'}
        </button>
      )}
      {moreError && (
        <p role="alert" className="text-sm text-orange-300">
          {moreError}
        </p>
      )}
    </section>
  );
}
