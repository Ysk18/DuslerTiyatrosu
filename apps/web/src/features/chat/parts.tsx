import { Link } from 'react-router';
import type { ChatUser } from './data.ts';
import { buttonStyles } from './styles.ts';

/** The blue tick next to a verified user's name (FR-03.4). */
export function Tick() {
  return (
    <svg
      role="img"
      aria-label="Verified"
      viewBox="0 0 16 16"
      className="inline size-4 shrink-0 fill-sky-400 align-[-2px]"
    >
      <title>Verified</title>
      <path d="M8 0l2 1.6 2.5-.2.7 2.4 2.1 1.4-.9 2.4.9 2.4-2.1 1.4-.7 2.4-2.5-.2L8 16l-2-1.6-2.5.2-.7-2.4L.7 10.8l.9-2.4-.9-2.4 2.1-1.4.7-2.4 2.5.2zM6.8 11.2l5-5-1.1-1.1-3.9 3.9-1.9-1.9-1.1 1.1z" />
    </svg>
  );
}

/** A user's name with the blue tick when verified. */
export function UserName({ user }: { user: ChatUser }) {
  return (
    <span className="inline-flex items-center gap-1">
      {user.username}
      {user.verified && <Tick />}
    </span>
  );
}

/** The unread counter of a room or a tab; `testId` names it for the acceptance tests. */
export function Unread({ count, testId }: { count: number; testId?: string }) {
  if (count <= 0) return null;
  return (
    <span
      aria-label={`${count} unread`}
      data-testid={testId}
      className="min-w-5 rounded-full bg-rose-600 px-1.5 text-center text-xs font-bold text-white"
    >
      {count > 99 ? '99+' : count}
    </span>
  );
}

/** W-SYSTEM-01: what a missing or hidden page shows. */
export function NothingHere() {
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-2 p-8 text-center">
      <h2 className="text-xl font-bold">Nothing here</h2>
      <p className="text-neutral-400">This page doesn't exist, or it's no longer available.</p>
      <Link to="/rooms" className={buttonStyles.secondary}>
        Go back
      </Link>
    </div>
  );
}

/** W-SYSTEM-02: a load that failed, with a retry. */
export function LoadFailed({ retry }: { retry: () => void }) {
  return (
    <div role="alert" className="flex flex-col items-start gap-2 p-4">
      <p>
        <strong>Couldn't load this.</strong> Check your connection and try again.
      </p>
      <button type="button" className={buttonStyles.secondary} onClick={retry}>
        Try again
      </button>
    </div>
  );
}

export function Loading() {
  return (
    <p role="status" className="p-4 text-neutral-400">
      Loading…
    </p>
  );
}
