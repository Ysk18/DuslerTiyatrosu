import type { Schemas } from '@solaris/api-types';
import RelationButton from './RelationButton.tsx';
import { Avatar, UserName } from './parts.tsx';

type Entry = Schemas['RequestEntry'];

function sentOn(at: string): string {
  return new Date(at).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
}

function Row({
  entry,
  relation,
  onChange,
}: {
  entry: Entry;
  relation: Schemas['Relation'];
  onChange: () => void;
}) {
  return (
    <li className="flex flex-wrap items-center gap-3 rounded-lg bg-neutral-900 p-4">
      <Avatar user={entry.user} />
      <div className="flex min-w-0 flex-1 flex-col">
        <UserName user={entry.user} />
        <span className="text-sm text-neutral-400">Sent {sentOn(entry.sent_at)}</span>
      </div>
      <RelationButton user={entry.user} relation={relation} onChange={onChange} />
    </li>
  );
}

/**
 * The Requests tab (W-TWINS-02.requests-desktop): requests to the viewer, newest first, with
 * Accept / Decline, and the viewer's own requests with Withdraw. `onChange` reloads them.
 */
export default function RequestsTab({
  requests,
  onChange,
}: {
  requests: Schemas['MatchRequests'];
  onChange: () => void;
}) {
  return (
    <div className="flex flex-col gap-6">
      <section className="flex flex-col gap-3">
        <h2 className="text-lg font-semibold">Received</h2>
        {requests.received.length === 0 ? (
          <p data-testid="W-TWINS-02.no-requests" className="text-neutral-400">
            When someone sends you a match request, it shows up here.
          </p>
        ) : (
          <ul aria-label="Received" className="flex flex-col gap-2">
            {requests.received.map((entry) => (
              <Row
                key={entry.user.id}
                entry={entry}
                relation="request_received"
                onChange={onChange}
              />
            ))}
          </ul>
        )}
      </section>
      <section className="flex flex-col gap-3">
        <h2 className="text-lg font-semibold">Sent</h2>
        {requests.sent.length === 0 ? (
          <p className="text-neutral-400">You haven't sent any match requests.</p>
        ) : (
          <ul aria-label="Sent" className="flex flex-col gap-2">
            {requests.sent.map((entry) => (
              <Row key={entry.user.id} entry={entry} relation="request_sent" onChange={onChange} />
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
