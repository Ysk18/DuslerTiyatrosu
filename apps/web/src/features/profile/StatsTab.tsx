import type { Schemas } from '@solaris/api-types';
import type { ReactNode } from 'react';
import { Link, useSearchParams } from 'react-router';
import type { TabProps } from './CinemaTabs.tsx';
import { paths, useResource } from './data.ts';
import { EmptyState, LoadState } from './parts.tsx';
import { buttonStyles } from './styles.ts';

type YearStats = Schemas['YearStatsDto'];

/** How far back the year picker goes; a shared link to an older year still opens. */
const PICKER_YEARS = 25;

/** Height of the tallest column; the column box keeps room above it for the value. */
const BAR_REM = 7;

const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

const count = (n: number, one: string, many: string) =>
  `${n.toLocaleString('en-GB')} ${n === 1 ? one : many}`;

/** The year in the address (`?year=`), or this year when it is missing or not a year. */
function yearFrom(value: string | null, thisYear: number): number {
  if (value === null || !/^\d{1,4}$/.test(value)) return thisYear;
  const year = Number(value);
  return year >= 1 && year <= 9999 ? year : thisYear;
}

/** 495 minutes as "8 h 15 min". */
function duration(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `${rest} min`;
  return rest === 0
    ? `${hours.toLocaleString('en-GB')} h`
    : `${hours.toLocaleString('en-GB')} h ${rest} min`;
}

/** 4.5 as "4½", for the narrow labels under the rating columns. */
function starLabel(stars: number): string {
  const whole = Math.floor(stars);
  return stars % 1 === 0 ? String(whole) : `${whole === 0 ? '' : whole}½`;
}

/**
 * W-STATS-01: a cinema's statistics for one year (FR-08.8). The year lives in the address
 * (`?tab=stats&year=2025`), so the owner can share the page (SC-08.1). Statistics have their
 * own privacy level (FR-02.3): hidden ones answer `404`, like a user who does not exist.
 */
export function StatsTab({ username, own }: TabProps) {
  const [searchParams, setSearchParams] = useSearchParams();
  const thisYear = new Date().getFullYear();
  const year = yearFrom(searchParams.get('year'), thisYear);
  const [stats, retry] = useResource<YearStats>(paths.stats(username, year));

  function choose(next: number) {
    setSearchParams((previous) => {
      const params = new URLSearchParams(previous);
      params.set('tab', 'stats');
      params.set('year', String(next));
      return params;
    });
  }

  const years = Array.from({ length: PICKER_YEARS }, (_, n) => thisYear - n);
  if (!years.includes(year)) years.push(year);
  years.sort((a, b) => b - a);

  return (
    <div data-testid="W-STATS-01" className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-xl font-semibold">
          {own ? `Your ${year} in film` : `${username}’s ${year} in film`}
        </h2>
        <div className="flex items-center gap-1 text-sm">
          <button
            type="button"
            aria-label="Previous year"
            data-testid="W-STATS-01.previous-year"
            disabled={year <= 1}
            onClick={() => choose(year - 1)}
            className={buttonStyles.quiet}
          >
            <span aria-hidden="true">‹</span>
          </button>
          <label className="flex items-center gap-2">
            Year
            <select
              data-testid="W-STATS-01.year"
              value={year}
              onChange={(event) => choose(Number(event.target.value))}
              className="rounded border border-neutral-700 bg-neutral-900 px-2 py-1"
            >
              {years.map((y) => (
                <option key={y} value={y}>
                  {y}
                </option>
              ))}
            </select>
          </label>
          <button
            type="button"
            aria-label="Next year"
            data-testid="W-STATS-01.next-year"
            disabled={year >= thisYear}
            onClick={() => choose(year + 1)}
            className={buttonStyles.quiet}
          >
            <span aria-hidden="true">›</span>
          </button>
        </div>
      </div>
      <LoadState
        loaded={stats}
        hiddenText={`${username} keeps their statistics private.`}
        retry={retry}
      >
        {(data) =>
          data.viewings === 0 ? (
            <EmptyState
              title={`No films logged in ${data.year}`}
              text={
                own ? 'Log a film with a watch date in this year and it counts here.' : undefined
              }
            />
          ) : (
            <YearFigures stats={data} />
          )
        }
      </LoadState>
    </div>
  );
}

function YearFigures({ stats }: { stats: YearStats }) {
  const lowerBound = stats.viewings_without_runtime > 0;
  return (
    <div className="space-y-8">
      <dl data-testid="W-STATS-01.figures" className="grid grid-cols-3 gap-3">
        <Figure term="Films" value={stats.films.toLocaleString('en-GB')} />
        <Figure term="Viewings" value={stats.viewings.toLocaleString('en-GB')} />
        <Figure
          term="Time watched"
          value={`${lowerBound ? 'at least ' : ''}${duration(stats.minutes_watched)}`}
        />
      </dl>
      {lowerBound && (
        <p className="-mt-6 text-sm text-neutral-400">
          {count(stats.viewings_without_runtime, 'viewing has', 'viewings have')} no known runtime.
        </p>
      )}

      <Section title="Viewings per month">
        <Columns
          max={Math.max(...stats.per_month.map((m) => m.viewings))}
          bars={stats.per_month.map((m) => {
            const name = MONTHS[m.month - 1] ?? String(m.month);
            return {
              key: String(m.month),
              value: m.viewings,
              short: name.slice(0, 1),
              label: name.slice(0, 3),
              text: `${name}: ${count(m.viewings, 'viewing', 'viewings')}`,
            };
          })}
        />
      </Section>

      <Section title="Ratings">
        {stats.ratings.every((r) => r.films === 0) ? (
          <p className="text-sm text-neutral-400">None of these films has a rating yet.</p>
        ) : (
          <Columns
            max={Math.max(...stats.ratings.map((r) => r.films))}
            bars={stats.ratings.map((r) => ({
              key: String(r.stars),
              value: r.films,
              short: starLabel(r.stars),
              label: starLabel(r.stars),
              text: `${r.stars} ${r.stars === 1 ? 'star' : 'stars'}: ${count(r.films, 'film', 'films')}`,
            }))}
          />
        )}
        {stats.unrated_films > 0 && (
          <p className="mt-2 text-sm text-neutral-400">
            Not rated: {count(stats.unrated_films, 'film', 'films')}
          </p>
        )}
      </Section>

      <div className="grid gap-8 md:grid-cols-2">
        <Section title="Top genres">
          <Ranking
            rows={stats.genres.map((g) => ({ key: g.name, name: g.name, films: g.films }))}
            empty="No genres known for these films."
          />
        </Section>
        <Section title="Top directors">
          <Ranking
            rows={stats.directors.map((d) => ({
              key: String(d.id),
              name: d.name,
              films: d.films,
              to: `/person/${d.id}`,
            }))}
            empty="No directors known for these films."
          />
        </Section>
      </div>
    </div>
  );
}

function Figure({ term, value }: { term: string; value: string }) {
  return (
    <div className="flex flex-col-reverse rounded-lg border border-neutral-800 p-3">
      <dt className="text-xs tracking-widest text-neutral-400 uppercase">{term}</dt>
      <dd className="text-lg font-semibold sm:text-2xl">{value}</dd>
    </div>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  const slug = title.toLowerCase().replace(/\s+/g, '-');
  const id = `stats-${slug}`;
  return (
    <section aria-labelledby={id} data-testid={`W-STATS-01.${slug}`}>
      <h3 id={id} className="mb-3 font-mono text-xs tracking-widest text-neutral-400 uppercase">
        {title}
      </h3>
      {children}
    </section>
  );
}

interface Bar {
  key: string;
  value: number;
  /** Label under the column on phones. */
  short: string;
  /** Label under the column from `sm` up. */
  label: string;
  /** The whole bar in words, for screen readers and the hover title. */
  text: string;
}

/**
 * A column chart in plain markup: one list item per column, its value written above it. Screen
 * readers read each item's sentence ("January: 2 viewings"); the drawing is hidden from them.
 */
function Columns({ bars, max }: { bars: Bar[]; max: number }) {
  return (
    <ol className="flex items-end gap-1 sm:gap-2">
      {bars.map((bar) => (
        <li key={bar.key} title={bar.text} className="flex min-w-0 flex-1 flex-col items-center">
          <span className="sr-only">{bar.text}</span>
          <span aria-hidden="true" className="flex h-36 w-full flex-col justify-end">
            {bar.value > 0 && (
              <span className="mb-1 text-center text-xs text-neutral-300">{bar.value}</span>
            )}
            <span
              className="block w-full rounded-t bg-rose-500"
              style={{ height: max > 0 ? `${(bar.value / max) * BAR_REM}rem` : 0 }}
            />
          </span>
          <span
            aria-hidden="true"
            className="mt-1 w-full border-t border-neutral-700 pt-1 text-center text-xs text-neutral-400"
          >
            <span className="sm:hidden">{bar.short}</span>
            <span className="hidden sm:inline">{bar.label}</span>
          </span>
        </li>
      ))}
    </ol>
  );
}

/** Names with their film counts as horizontal bars, most films first (as the API sends them). */
function Ranking({
  rows,
  empty,
}: {
  /** `to` makes the name a link. */
  rows: { key: string; name: string; films: number; to?: string }[];
  empty: string;
}) {
  if (rows.length === 0) return <p className="text-sm text-neutral-400">{empty}</p>;
  const max = Math.max(...rows.map((row) => row.films));
  return (
    <ol className="space-y-2">
      {rows.map((row) => (
        <li key={row.key} className="text-sm">
          <div className="flex justify-between gap-3">
            <span className="min-w-0 truncate" title={row.name}>
              {row.to ? (
                <Link
                  to={row.to}
                  className="hover:underline focus-visible:outline-2 focus-visible:outline-rose-400"
                >
                  {row.name}
                </Link>
              ) : (
                row.name
              )}
            </span>
            <span className="shrink-0 text-neutral-400">{count(row.films, 'film', 'films')}</span>
          </div>
          <div aria-hidden="true" className="mt-1 h-1.5 rounded-full bg-neutral-800">
            <div
              className="h-full rounded-full bg-rose-500"
              style={{ width: `${(row.films / max) * 100}%` }}
            />
          </div>
        </li>
      ))}
    </ol>
  );
}
