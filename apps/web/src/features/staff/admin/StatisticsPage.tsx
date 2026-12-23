import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Button, cx, Icon, NotFound, Skeleton } from '../../../design/index.ts';
import { badgeCount, formatCount, paths } from '../adminData.ts';
import { useCrumbs } from '../crumbs.ts';
import { useLoad } from '../load.ts';
import { StaffError, StaffPage } from '../parts.tsx';
import { useStaffFrame } from '../staffContext.ts';
import { staffPaths } from '../staffPaths.ts';

type Statistics = Schemas['PlatformStatistics'];

const COUNTS: [keyof Statistics, string, string][] = [
  ['users', 'Users', 'group'],
  ['logged_films', 'Logged films', 'menu_book'],
  ['reviews', 'Reviews', 'rate_review'],
  ['rooms', 'Rooms', 'forum'],
  ['movie_nights', 'Movie Nights', 'movie'],
  ['film_events', 'Film Events', 'confirmation_number'],
  ['reports', 'Reports', 'flag'],
];

/** "Updated just now", "Updated 3 min ago". */
function useUpdated(at: number | null) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000);
    return () => clearInterval(timer);
  }, []);
  if (at === null) return null;
  const minutes = Math.floor((now - at) / 60_000);
  return minutes < 1 ? 'Updated just now' : `Updated ${minutes} min ago`;
}

/** W-ADMIN-01: the platform's counts and the quick links (FR-04.1). */
export default function StatisticsPage() {
  useCrumbs('Statistics');
  const [state, reload, , loadedAt] = useLoad<Statistics>(paths.statistics);
  const { pending, pendingMore } = useStaffFrame();
  const ready = state.kind === 'ready' ? state.data : null;
  const updated = useUpdated(loadedAt);

  if (state.kind === 'not-found') return <NotFound />;

  return (
    <StaffPage
      id="W-ADMIN-01"
      title="Statistics"
      busy={state.kind === 'loading'}
      subtitle={
        updated && state.kind === 'ready' ? (
          <span className="inline-flex items-center gap-1.5">
            <Icon name="schedule" size={16} />
            {updated}
          </span>
        ) : undefined
      }
      actions={
        state.kind === 'failed' ? undefined : (
          <Button
            variant="secondary"
            icon="refresh"
            testId="W-ADMIN-01.reload"
            loading={state.kind === 'loading'}
            loadingLabel="Reloading"
            onClick={() => reload(true)}
          >
            Reload
          </Button>
        )
      }
    >
      {state.kind === 'failed' ? (
        <StaffError
          testId="W-ADMIN-01.error"
          title="Statistics couldn't be loaded"
          onReload={() => reload()}
        />
      ) : (
        <>
          <ul className="grid grid-cols-2 gap-3 tablet:grid-cols-3 laptop-compact:grid-cols-4 wide:grid-cols-7">
            {COUNTS.map(([key, label, icon]) => (
              <li
                key={key}
                data-testid={`W-ADMIN-01.count-${key.replace('_', '-')}`}
                className="flex min-w-0 flex-col gap-2 rounded-l border border-outline-subtle bg-surface-1 p-4"
              >
                <p className="flex items-center gap-2 type-body-m text-text-secondary">
                  <Icon name={icon} size={18} />
                  {label}
                </p>
                {ready ? (
                  <p
                    className={cx(
                      'type-display-xl [overflow-wrap:anywhere]',
                      ready[key] === 0 ? 'text-text-tertiary' : 'text-text-primary',
                    )}
                  >
                    {formatCount(ready[key])}
                  </p>
                ) : (
                  <Skeleton className="h-11 w-24" />
                )}
              </li>
            ))}
          </ul>
          <p className="type-body-m text-text-tertiary">
            Suspended users' content is counted; content removed by moderation is not.
          </p>
          <div className="grid gap-3 laptop-compact:grid-cols-2">
            <QuickLink
              to={staffPaths.verification()}
              testId="W-ADMIN-01.verification-link"
              icon="verified_user"
              title="Verification requests"
              text={pending ? 'Pending applications, oldest first' : 'No pending applications'}
              count={pending}
              countMore={pendingMore}
            />
            <QuickLink
              to={staffPaths.users()}
              testId="W-ADMIN-01.users-link"
              icon="group"
              title="Users"
              text="Search by username or e-mail"
            />
          </div>
        </>
      )}
    </StaffPage>
  );
}

function QuickLink({
  to,
  testId,
  icon,
  title,
  text,
  count,
  countMore = false,
}: {
  to: string;
  testId: string;
  icon: string;
  title: string;
  text: string;
  count?: number | null;
  countMore?: boolean;
}) {
  return (
    <Link
      to={to}
      data-testid={testId}
      className="flex min-h-16 items-center gap-4 rounded-l border border-outline-subtle bg-surface-1 px-4 py-3 transition-colors duration-fast hover:bg-surface-2"
    >
      <Icon name={icon} size={24} className="shrink-0 text-text-secondary" />
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="type-title-m text-text-primary">{title}</span>
        <span className="type-body-m text-text-secondary">{text}</span>
      </span>
      {count ? (
        <span className="grid h-6 min-w-6 place-items-center rounded-full bg-warning-text px-1.5 type-label-m text-surface-0">
          {badgeCount(count, countMore)}
        </span>
      ) : null}
      <Icon name="chevron_right" size={20} className="shrink-0 text-text-tertiary" />
    </Link>
  );
}
