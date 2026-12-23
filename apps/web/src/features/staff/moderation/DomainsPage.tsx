import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { Banner, Button, cx, DataTable, NotFound } from '../../../design/index.ts';
import { useCrumbs } from '../crumbs.ts';
import { messageOf, useLoad } from '../load.ts';
import { addedBy, type BlockedDomain, day, paths } from '../moderationData.ts';
import {
  AddForm,
  LoadingRows,
  MONO_VALUE,
  StaffConfirmation,
  StaffError,
  StaffPage,
  StateBox,
  TableEmpty,
} from '../parts.tsx';
import { useRefocus } from '../refocus.ts';
import { staffPaths } from '../staffPaths.ts';

const NOT_A_DOMAIN = 'Enter a domain like example.com, without https:// or a path.';
/** How often the list is read again while a scan runs. */
const SCAN_POLL_MS = 15_000;

/** A bare domain: labels of letters, digits and hyphens with a dot, no scheme, path or port. */
const DOMAIN = /^(?=.{1,253}$)(?!-)[a-z0-9-]{1,63}(?<!-)(\.(?!-)[a-z0-9-]{1,63}(?<!-))+$/i;

/** W-MOD-07: blocked domains and their subdomains (FR-15.3, FR-15.9). */
export default function DomainsPage() {
  useCrumbs('Blocked domains');
  const [state, reload, update] = useLoad<Schemas['BlockedDomainList']>(paths.domains);
  const [domain, setDomain] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const [status, setStatus] = useState<string | null>(null);
  // A failed change shows in the danger tone, not as a success (#377 review).
  const [failed, setFailed] = useState(false);
  const say = (text: string | null, failure = false) => {
    setStatus(text);
    setFailed(failure);
  };
  const [added, setAdded] = useState<string | null>(null);
  const [removing, setRemoving] = useState<BlockedDomain | null>(null);
  const [busy, setBusy] = useState(false);
  const [scanned, setScanned] = useState<BlockedDomain | null>(null);
  const { placeOf, goTo } = useRefocus('W-MOD-07.remove', 'W-MOD-07.domain');

  const entries = state.kind === 'ready' ? state.data.entries : [];
  const scanning = entries.find((entry) => entry.scanning) ?? null;
  const scanningName = scanning?.domain ?? null;

  // While stored content is searched for the new domain, read the list again now and then.
  useEffect(() => {
    if (!scanningName) return;
    const timer = setInterval(() => reload(true), SCAN_POLL_MS);
    return () => clearInterval(timer);
  }, [scanningName, reload]);

  // A scan that was running and is no longer: say how many items it queued.
  const [watching, setWatching] = useState<string | null>(null);
  if (scanningName && watching !== scanningName) setWatching(scanningName);
  if (!scanningName && watching) {
    const done = entries.find((entry) => entry.domain === watching);
    setWatching(null);
    if (done) setScanned(done);
  }

  if (state.kind === 'not-found') return <NotFound />;

  async function add() {
    const text = domain.trim().toLowerCase();
    say(null);
    if (!DOMAIN.test(text)) {
      setError(NOT_A_DOMAIN);
      return;
    }
    setAdding(true);
    setError(null);
    try {
      const entry = await api<BlockedDomain>(paths.domains, {
        method: 'POST',
        body: { domain: text },
      });
      update((list) => ({
        entries: [entry, ...list.entries.filter((e) => e.domain !== entry.domain)],
      }));
      setAdded(entry.domain);
      setDomain('');
      setScanned(null);
      say(`${entry.domain} is blocked. New content with links to it is refused.`);
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 422) setError(NOT_A_DOMAIN);
      else if (failure instanceof ApiError && failure.status === 409) {
        setAdded(text);
        setError(failure.message);
      } else setError(messageOf(failure));
    } finally {
      setAdding(false);
    }
  }

  async function remove(entry: BlockedDomain) {
    const place = placeOf(`W-MOD-07.entry-${entry.domain}`);
    setError(null);
    setBusy(true);
    try {
      await api(paths.domain(entry.domain), { method: 'DELETE' });
    } catch (failure) {
      if (!(failure instanceof ApiError && failure.status === 404)) {
        say(messageOf(failure), true);
        setBusy(false);
        setRemoving(null);
        return;
      }
    }
    update((list) => ({ entries: list.entries.filter((e) => e.domain !== entry.domain) }));
    say(`${entry.domain} is allowed again in new content.`);
    setRemoving(null);
    setBusy(false);
    goTo(place);
  }

  return (
    <StaffPage
      id="W-MOD-07"
      title="Blocked domains"
      subtitle="Links to these domains, and their subdomains, are refused."
      busy={state.kind === 'loading'}
    >
      <AddForm
        label="Domain"
        value={domain}
        placeholder="example.com"
        hint="Domain only, without https:// or a path. Subdomains are included."
        error={error}
        submitLabel="Add domain"
        busy={adding}
        width="tablet:w-85"
        testId="W-MOD-07.domain"
        errorTestId="W-MOD-07.error"
        submitTestId="W-MOD-07.add"
        onSubmit={() => void add()}
        onChange={(next) => {
          setDomain(next);
          setError(null);
        }}
      />
      {status && (
        <Banner variant="inline" tone={failed ? 'danger' : 'success'} testId="W-MOD-07.status">
          {status}
        </Banner>
      )}
      {scanning && (
        <StateBox
          tone="warning"
          icon="manage_search"
          title={`Scanning existing content for ${scanning.domain}…`}
          busy
          testId="W-MOD-07.scanning"
        >
          New content is refused already. Stored reviews, messages, profiles and events that link to
          it are added to the queue as they are found. This can take a few minutes; you can leave
          this page.
        </StateBox>
      )}
      {scanned && !scanning && (
        <Banner
          variant="inline"
          tone="neutral"
          icon="manage_search"
          testId="W-MOD-07.scan-finished"
          action={
            <Link
              to={staffPaths.queue()}
              className="type-label-l text-accent-text underline underline-offset-4"
            >
              Open queue
            </Link>
          }
        >
          Scan finished: {scanned.scan_queued} {scanned.scan_queued === 1 ? 'item' : 'items'} added
          to the queue
        </Banner>
      )}

      {state.kind === 'failed' ? (
        <StaffError
          testId="W-MOD-07.error-load"
          title="The blocked domains couldn't be loaded"
          onReload={() => reload()}
        />
      ) : state.kind === 'loading' ? (
        <LoadingRows rows={3} />
      ) : (
        <DataTable
          label="Blocked domains"
          columns={[
            {
              key: 'domain',
              header: 'Domain',
              render: (entry) => (
                <span className="font-mono [overflow-wrap:anywhere]">
                  {entry.domain} · and subdomains
                </span>
              ),
            },
            {
              key: 'by',
              header: 'Added by',
              className: 'w-40 max-tablet:hidden',
              render: (entry) => <span className="text-text-secondary">{addedBy(entry)}</span>,
            },
            {
              key: 'date',
              header: 'Date',
              className: 'w-32 max-tablet:hidden',
              sortable: true,
              render: (entry) => (
                <span className={cx('whitespace-nowrap text-text-secondary', MONO_VALUE)}>
                  {day(entry.added_at)}
                </span>
              ),
            },
            {
              key: 'remove',
              header: '',
              className: 'w-14',
              align: 'end',
              render: (entry) => (
                <Button
                  variant="ghost"
                  size="s"
                  icon="delete"
                  label={`Remove ${entry.domain}`}
                  testId="W-MOD-07.remove"
                  onClick={() => setRemoving(entry)}
                />
              ),
            },
          ]}
          rows={entries}
          rowKey={(entry) => entry.domain}
          rowTestId={(entry) => `W-MOD-07.entry-${entry.domain}`}
          sort={{ key: 'date', direction: 'descending', arrow: 'up' }}
          currentKey={added}
          rowHeight="s"
          empty={
            <TableEmpty icon="link_off" title="No domains are blocked." testId="W-MOD-07.empty" />
          }
        />
      )}

      {removing && (
        <StaffConfirmation
          eyebrow="Blocked domains"
          testId="W-MOD-07.remove-dialog"
          title={`Remove ${removing.domain}?`}
          text={`Links to ${removing.domain} and its subdomains will be allowed again in new content. Removed content stays removed.`}
          confirmLabel="Remove domain"
          destructive
          busy={busy}
          onConfirm={() => void remove(removing)}
          onCancel={() => setRemoving(null)}
        />
      )}
    </StaffPage>
  );
}
