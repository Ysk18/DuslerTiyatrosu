import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import NotFoundPage from '../../app/NotFoundPage.tsx';
import { useCrumbs } from './crumbs.ts';
import { failedLoad, formatCount, paths, type Load } from './data.ts';
import { LoadError, PageTitle, smallButton } from './parts.tsx';

const id = 'W-ADMIN-01';

type Statistics = Schemas['PlatformStatistics'];

const COUNTS: [keyof Statistics, string, string][] = [
  ['users', 'users', 'Users'],
  ['logged_films', 'logged-films', 'Logged films'],
  ['reviews', 'reviews', 'Reviews'],
  ['rooms', 'rooms', 'Rooms'],
  ['movie_nights', 'movie-nights', 'Movie Nights'],
  ['film_events', 'film-events', 'Film Events'],
  ['reports', 'reports', 'Reports'],
];

/** "Updated just now", "Updated 2 min ago". */
function updatedText(loadedAt: number, now: number) {
  const minutes = Math.floor((now - loadedAt) / 60_000);
  return minutes < 1 ? 'Updated just now' : `Updated ${minutes} min ago`;
}

/**
 * W-ADMIN-01: the admin home (FR-04.7): seven platform counts, each from the area that owns the
 * records (ADR 0026), a note on what they include, and a quick link to Users. All or nothing: a failure is one message with
 * Reload, never partial numbers.
 */
export default function StatisticsPage() {
  useCrumbs('Statistics');
  const [load, setLoad] = useState<Load<{ stats: Statistics; at: number }>>({ kind: 'loading' });
  const [version, setVersion] = useState(0);
  const [now, setNow] = useState(0);

  useEffect(() => {
    const controller = new AbortController();
    api<Statistics>(paths.statistics, { signal: controller.signal })
      .then((stats) => {
        const at = Date.now();
        setNow(at);
        setLoad({ kind: 'ready', data: { stats, at } });
      })
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setLoad(failedLoad(error));
      });
    return () => controller.abort();
  }, [version]);

  // Keeps "Updated … min ago" current.
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000);
    return () => clearInterval(timer);
  }, []);

  function reload() {
    setLoad({ kind: 'loading' });
    setVersion((v) => v + 1);
  }

  if (load.kind === 'not-found') return <NotFoundPage />;
  return (
    <section data-testid={id} className="flex flex-col gap-4">
      <PageTitle
        actions={
          load.kind !== 'failed' && (
            <button
              type="button"
              data-testid={`${id}.reload`}
              onClick={reload}
              disabled={load.kind === 'loading'}
              className={smallButton}
            >
              Reload
            </button>
          )
        }
      >
        Statistics
      </PageTitle>
      {load.kind === 'failed' && (
        <LoadError testId={`${id}.error`} title="Statistics couldn't be loaded" onReload={reload} />
      )}
      {load.kind === 'loading' && (
        <p role="status" className="text-neutral-300">
          Loading…
        </p>
      )}
      {load.kind === 'ready' && (
        <>
          <p className="text-sm text-neutral-300">{updatedText(load.data.at, now)}</p>
          <dl className="grid grid-cols-4 gap-3 2xl:grid-cols-7">
            {COUNTS.map(([key, testKey, label]) => {
              const value = load.data.stats[key];
              return (
                <div
                  key={key}
                  data-testid={`${id}.count-${testKey}`}
                  className="flex flex-col gap-1.5 rounded-xl border border-neutral-800 bg-neutral-900 p-4"
                >
                  <dt className="text-sm text-neutral-300">{label}</dt>
                  <dd
                    className={`text-4xl leading-none font-extrabold ${
                      value === 0 ? 'text-neutral-400' : 'text-neutral-100'
                    }`}
                  >
                    {formatCount(value)}
                  </dd>
                </div>
              );
            })}
          </dl>
          <p className="text-sm text-neutral-400">
            Suspended users' content is counted; content removed by moderation is not.
          </p>
        </>
      )}
      <Link
        to="/admin/users"
        className="flex min-h-16 max-w-md items-center gap-3 rounded-xl border border-neutral-800 bg-neutral-900 px-4 hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
      >
        <span className="flex flex-1 flex-col">
          <span className="font-semibold">Users</span>
          <span className="text-sm text-neutral-400">Search by username or e-mail</span>
        </span>
        <span aria-hidden="true">›</span>
      </Link>
      <Link
        to="/admin/verification"
        data-testid={`${id}.verification-requests`}
        className="flex min-h-16 max-w-md items-center gap-3 rounded-xl border border-neutral-800 bg-neutral-900 px-4 hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
      >
        <span className="flex flex-1 flex-col">
          <span className="font-semibold">Verification requests</span>
          <span className="text-sm text-neutral-400">Approve or reject blue tick applications</span>
        </span>
        <span aria-hidden="true">›</span>
      </Link>
    </section>
  );
}
