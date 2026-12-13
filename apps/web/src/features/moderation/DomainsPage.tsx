import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import {
  addedBy,
  buttonStyles,
  day,
  fieldStyle,
  messageOf,
  paths,
  useLoad,
  type BlockedDomain,
} from './data.ts';
import { Confirm, LoadProblem } from './parts.tsx';

const id = 'W-MOD-07';

const NOT_A_DOMAIN = 'Enter a domain like example.com, without https:// or a path.';

/** While a scan runs, the page looks again this often (W-MOD-07.scanning-existing-content). */
const SCAN_POLL_MS = 15_000;

/**
 * W-MOD-07: blocked domains (FR-15.3, FR-15.9). A link to a blocked domain or one of its
 * subdomains is refused in new content. Moderators and Admins add and remove them; the server
 * checks the role and the domain on every call. A newly blocked domain is also searched for in
 * stored content (FR-15.4): while that scan runs the page says so and looks again every 15
 * seconds, then tells how many items the scan added to the queue.
 */
export default function DomainsPage() {
  const [state, reload] = useLoad<{ entries: BlockedDomain[] }>(paths.domains);
  // The list as loaded, then as this page changed it.
  const [edited, setEdited] = useState<BlockedDomain[] | null>(null);
  const loaded = state.kind === 'ready' ? state.data.entries : null;
  const entries = edited ?? loaded;
  const setEntries = (change: (all: BlockedDomain[]) => BlockedDomain[]) =>
    setEdited((previous) => change(previous ?? loaded ?? []));
  const [draft, setDraft] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [removing, setRemoving] = useState<BlockedDomain | null>(null);
  const [removeError, setRemoveError] = useState<string | null>(null);
  // The scans this page saw finish: the domain and how many items it queued.
  const [finished, setFinished] = useState<BlockedDomain | null>(null);
  const scanning = entries?.find((entry) => entry.scanning) ?? null;
  // The list as shown, for the next look to compare with (updaters stay pure, #235 review).
  const shown = useRef<BlockedDomain[] | null>(entries);
  useEffect(() => {
    shown.current = entries;
  }, [entries]);

  useEffect(() => {
    if (!scanning) return;
    const timer = setInterval(() => {
      api<{ entries: BlockedDomain[] }>(paths.domains)
        .then((fresh) => {
          const before = shown.current ?? [];
          const done = fresh.entries.find(
            (entry) =>
              !entry.scanning && before.some((e) => e.domain === entry.domain && e.scanning),
          );
          setEntries(() => fresh.entries);
          if (done) setFinished(done);
        })
        .catch(() => {
          // The next look tries again; the list stays as it is.
        });
    }, SCAN_POLL_MS);
    return () => clearInterval(timer);
    // Only whether a scan runs matters: one timer for as long as it does.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scanning?.domain]);

  async function add(event: FormEvent) {
    event.preventDefault();
    const domain = draft.trim();
    if (!domain) {
      setError(NOT_A_DOMAIN);
      return;
    }
    setBusy(true);
    setError(null);
    setStatus(null);
    try {
      const entry = await api<BlockedDomain>(paths.domains, { method: 'POST', body: { domain } });
      setEntries((all) => [entry, ...all.filter((e) => e.domain !== entry.domain)]);
      setDraft('');
      setStatus(`${entry.domain} is blocked. New content with links to it is refused.`);
    } catch (failure) {
      setError(messageOf(failure));
    } finally {
      setBusy(false);
    }
  }

  async function remove(entry: BlockedDomain) {
    setBusy(true);
    setRemoveError(null);
    try {
      await api(paths.domain(entry.domain), { method: 'DELETE' });
      setEntries((all) => all.filter((e) => e.domain !== entry.domain));
      setRemoving(null);
      setStatus(`${entry.domain} is allowed again in new content.`);
    } catch (failure) {
      setRemoveError(messageOf(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section data-testid={id} className="flex flex-col gap-4 py-6">
      <header>
        <p className="text-xs tracking-wide text-neutral-400 uppercase">
          Staff area · changes are logged
        </p>
        <h1 className="text-3xl font-bold">Blocked domains</h1>
        <p className="text-sm text-neutral-400">
          Links to these domains, and their subdomains, are refused.
        </p>
      </header>

      <LoadProblem state={state} missing="The list is not available." retry={reload} />

      {scanning ? (
        <div
          role="status"
          data-testid={`${id}.scanning`}
          className="rounded-lg border border-amber-800 bg-amber-950/60 p-4 text-sm"
        >
          <p className="font-semibold text-amber-200">
            Scanning existing content for {scanning.domain}…
          </p>
          <p className="text-amber-100/80">
            New content is refused already. Stored reviews, messages, profiles and events that link
            to it are added to the queue as they are found. This can take a few minutes; you can
            leave this page.
          </p>
        </div>
      ) : (
        finished && (
          <div
            role="status"
            data-testid={`${id}.scan-finished`}
            className="flex items-center justify-between gap-3 rounded-lg border border-emerald-800 bg-emerald-950/60 p-4 text-sm"
          >
            <p className="text-emerald-200">
              Scan finished: {finished.scan_queued} {finished.scan_queued === 1 ? 'item' : 'items'}{' '}
              added to the queue
            </p>
            <Link to="/moderation" className={buttonStyles.secondary}>
              Open queue
            </Link>
          </div>
        )
      )}

      {entries && (
        <>
          <form onSubmit={add} noValidate className="flex flex-wrap items-end gap-3">
            <label className="flex w-80 flex-col gap-1 text-sm">
              <span>Domain</span>
              <input
                data-testid={`${id}.domain`}
                className={fieldStyle}
                value={draft}
                placeholder="example.com"
                autoCapitalize="none"
                spellCheck={false}
                aria-invalid={error ? 'true' : undefined}
                aria-describedby={`${id}-help`}
                onChange={(event) => {
                  setDraft(event.target.value);
                  setError(null);
                }}
              />
            </label>
            <button
              type="submit"
              data-testid={`${id}.add`}
              className={buttonStyles.primary}
              disabled={busy}
            >
              Add domain
            </button>
          </form>
          {error ? (
            <p
              id={`${id}-help`}
              role="alert"
              data-testid={`${id}.error`}
              className="-mt-2 text-sm text-orange-300"
            >
              {error}
            </p>
          ) : (
            <p id={`${id}-help`} className="-mt-2 text-xs text-neutral-400">
              Domain only, without https:// or a path. Subdomains are included.
            </p>
          )}

          <p
            role="status"
            data-testid={`${id}.status`}
            className="min-h-5 text-sm text-emerald-300"
          >
            {status}
          </p>

          {entries.length === 0 ? (
            <p className="rounded-lg border border-neutral-800 p-6 text-center text-neutral-400">
              No domains are blocked.
            </p>
          ) : (
            <table className="w-full text-left text-sm">
              <caption className="sr-only">Blocked domains</caption>
              <thead className="text-xs tracking-wide text-neutral-400 uppercase">
                <tr>
                  <th className="py-2">Domain</th>
                  <th className="py-2">Added by</th>
                  <th className="py-2">Date</th>
                  <th className="py-2">
                    <span className="sr-only">Remove</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {entries.map((entry) => (
                  <tr
                    key={entry.domain}
                    data-testid={`${id}.entry-${entry.domain}`}
                    className="border-t border-neutral-800"
                  >
                    <td className="py-2 font-mono break-all">
                      {entry.domain}
                      <span className="text-neutral-400"> · and subdomains</span>
                    </td>
                    <td className="py-2 text-neutral-300">{addedBy(entry)}</td>
                    <td className="py-2 font-mono text-neutral-300">{day(entry.added_at)}</td>
                    <td className="py-2 text-right">
                      <button
                        type="button"
                        data-testid={`${id}.remove`}
                        aria-label={`Remove ${entry.domain}`}
                        className={buttonStyles.secondary}
                        onClick={() => {
                          setRemoveError(null);
                          setRemoving(entry);
                        }}
                      >
                        Remove
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </>
      )}

      {removing && (
        <Confirm
          testId={`${id}.remove-dialog`}
          eyebrow="Blocked domains"
          title={`Remove ${removing.domain}?`}
          action="Remove domain"
          danger
          busy={busy}
          error={removeError}
          onConfirm={() => remove(removing)}
          onCancel={() => setRemoving(null)}
        >
          Links to {removing.domain} and its subdomains will be allowed again in new content.
          Removed content stays removed.
        </Confirm>
      )}
    </section>
  );
}
