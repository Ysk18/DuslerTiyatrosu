import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import {
  age,
  buttonStyles,
  counts,
  failedLoad,
  fieldStyle,
  KIND_LABELS,
  KINDS,
  messageOf,
  paths,
  useNow,
  veilReason,
  type ContentKind,
  type Load,
  type QueueItem,
} from './data.ts';
import ItemPanel from './ItemPanel.tsx';
import { LoadProblem, ReasonChips, Veil } from './parts.tsx';

const id = 'W-MOD-01';

interface Queue {
  items: QueueItem[];
  next: string | null;
}

/**
 * W-MOD-01: the moderator queue (FR-15.5, FR-15.6, WBS-15.2). Open items, oldest first, one per
 * target; reports and filter flags on the same content are one item. Moderators and Admins only
 * (FR-15.10): the server answers `403` to anyone else.
 */
export default function QueuePage() {
  const [kind, setKind] = useState<ContentKind | ''>('');
  const [state, setState] = useState<Load<Queue>>({ kind: 'loading' });
  const [version, setVersion] = useState(0);
  const [selected, setSelected] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [moreError, setMoreError] = useState<string | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  /** The Load more request in flight; a new kind aborts it (#141 review). */
  const more = useRef<AbortController | null>(null);
  const now = useNow();

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['QueuePage']>(paths.queue(kind, null), { signal: controller.signal })
      .then((page) =>
        setState({ kind: 'ready', data: { items: page.items, next: page.next ?? null } }),
      )
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setState(failedLoad(error));
      });
    return () => controller.abort();
  }, [kind, version]);

  function chooseKind(next: ContentKind | '') {
    more.current?.abort();
    setLoadingMore(false);
    setMoreError(null);
    setKind(next);
    setSelected(null);
    setState({ kind: 'loading' });
  }

  /** Adds the next page. An answer for a kind the moderator has left is dropped. */
  async function loadMore(queue: Queue) {
    const controller = new AbortController();
    more.current = controller;
    setLoadingMore(true);
    setMoreError(null);
    try {
      const page = await api<Schemas['QueuePage']>(paths.queue(kind, queue.next), {
        signal: controller.signal,
      });
      if (controller.signal.aborted) return;
      setState({
        kind: 'ready',
        data: { items: [...queue.items, ...page.items], next: page.next ?? null },
      });
    } catch (error) {
      if (!controller.signal.aborted) setMoreError(messageOf(error));
    } finally {
      if (!controller.signal.aborted) setLoadingMore(false);
    }
  }

  /** Takes a closed item off the list. */
  function drop(itemId: string, message: string | null) {
    setSelected(null);
    setStatus(message);
    setState((current) =>
      current.kind === 'ready'
        ? {
            kind: 'ready',
            data: { ...current.data, items: current.data.items.filter((i) => i.id !== itemId) },
          }
        : current,
    );
  }

  const queue = state.kind === 'ready' ? state.data : null;
  const open = queue?.items.find((item) => item.id === selected) ?? null;
  return (
    <section data-testid={id} className="flex flex-col gap-4 py-6">
      <header className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <p className="text-xs tracking-wide text-neutral-400 uppercase">
            Staff area · decisions are logged
          </p>
          <h1 className="text-3xl font-bold">Queue</h1>
          <p className="text-sm text-neutral-400">
            Reports and filter flags on the same content are one item.
          </p>
        </div>
        <label className="flex flex-col gap-1 text-sm">
          <span>Content</span>
          <select
            data-testid={`${id}.kind`}
            className={fieldStyle}
            value={kind}
            onChange={(event) => chooseKind(event.target.value as ContentKind | '')}
          >
            <option value="">All content</option>
            {KINDS.map((k) => (
              <option key={k} value={k}>
                {KIND_LABELS[k]}
              </option>
            ))}
          </select>
        </label>
      </header>

      <p role="status" data-testid={`${id}.status`} className="min-h-5 text-sm text-emerald-300">
        {status}
      </p>

      <LoadProblem
        state={state}
        missing="The queue is not available."
        retry={() => {
          setState({ kind: 'loading' });
          setVersion((v) => v + 1);
        }}
      />

      {queue && queue.items.length === 0 && (
        <div className="rounded-lg border border-neutral-800 p-6 text-center">
          <p className="text-lg font-semibold">Nothing to review</p>
          <p className="text-sm text-neutral-400">
            New reports and filter flags appear here, oldest first.
          </p>
        </div>
      )}

      {queue && queue.items.length > 0 && (
        <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,28rem)]">
          <div className="flex flex-col gap-2">
            <ol aria-label="Moderation queue" className="flex flex-col gap-2">
              {queue.items.map((item) => (
                <li
                  key={item.id}
                  data-testid={`${id}.item-${item.id}`}
                  aria-current={item.id === selected ? 'true' : undefined}
                  className="flex flex-col gap-2 rounded-lg border border-neutral-800 p-3 aria-[current]:border-rose-500"
                >
                  <div className="flex flex-wrap items-baseline justify-between gap-2 text-sm">
                    <span className="font-semibold uppercase">{KIND_LABELS[item.target.kind]}</span>
                    <span className="text-neutral-400">
                      @{item.author_name} · {counts(item)} · {age(item.opened_at, now)}
                    </span>
                  </div>
                  <Veil text={item.text} reason={veilReason(item)} />
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <ReasonChips reports={item.report_reasons} filter={item.filter_reasons} />
                    <button
                      type="button"
                      data-testid={`${id}.open-${item.id}`}
                      className={buttonStyles.secondary}
                      onClick={() => {
                        setSelected(item.id);
                        setStatus(null);
                      }}
                    >
                      Open
                    </button>
                  </div>
                </li>
              ))}
            </ol>
            {queue.next && (
              <button
                type="button"
                data-testid={`${id}.load-more`}
                className={buttonStyles.secondary}
                disabled={loadingMore}
                onClick={() => loadMore(queue)}
              >
                {loadingMore ? 'Loading…' : 'Load more'}
              </button>
            )}
            {moreError && (
              <p role="alert" className="text-sm text-orange-300">
                {moreError}
              </p>
            )}
          </div>
          {open && (
            <ItemPanel
              key={open.id}
              item={open}
              onClosed={(message) => drop(open.id, message)}
              onDropped={() => drop(open.id, null)}
            />
          )}
        </div>
      )}
    </section>
  );
}
