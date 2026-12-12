import type { Schemas } from '@solaris/api-types';
import { Avatar, UserName } from './parts.tsx';
import RelationButton from './RelationButton.tsx';
import { useApiData } from './useApiData.ts';

/**
 * The Matches tab: everyone the viewer is matched with, newest first (FR-09.4), each with
 * Message, which opens the private conversation (FR-11.12), as in the app.
 */
export default function MatchesTab() {
  const [state, reload] = useApiData<Schemas['MatchList']>('/api/matches', true);

  if (state.status === 'loading') return <p className="text-neutral-400">Loading…</p>;
  if (state.status === 'failed') {
    return <p role="alert">Something went wrong. Please try again in a moment.</p>;
  }
  if (state.data.matches.length === 0) {
    return <p className="text-neutral-400">You don't have any matches yet.</p>;
  }
  return (
    <ul aria-label="Your matches" className="flex flex-col gap-2">
      {state.data.matches.map((entry) => (
        <li key={entry.user.id} className="flex items-center gap-3 rounded-lg bg-neutral-900 p-4">
          <Avatar user={entry.user} />
          <div className="flex min-w-0 flex-1 flex-col">
            <UserName user={entry.user} />
            <span className="text-sm text-neutral-400">
              Matched {new Date(entry.matched_at).toLocaleDateString()}
            </span>
          </div>
          <RelationButton user={entry.user} relation="matched" onChange={reload} />
        </li>
      ))}
    </ul>
  );
}
