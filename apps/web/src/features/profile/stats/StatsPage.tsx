import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useSearchParams } from 'react-router';
import { paths } from '../../../app/paths.ts';
import {
  Button,
  ButtonLink,
  cx,
  EmptyState,
  ErrorState,
  Icon,
  NotFound,
  PersonLink,
  PosterCard,
  Skeleton,
  useToast,
} from '../../../design/index.ts';
import {
  cinemaOf,
  endpoints,
  MONTHS,
  ratingText,
  sameUser,
  today,
  toPoster,
  useMe,
  useResource,
  watchDay,
  watchYears,
  FIRST_YEAR,
  type YearStats,
} from '../data.ts';
import { useCinemaName } from '../hooks.ts';
import { BackLink } from '../parts.tsx';

const ID = 'W-STATS-01';

const LEVEL_NAMES: Record<Schemas['PrivacyLevel'], string> = {
  public: 'Everyone',
  matches_only: 'Matches only',
  private: 'Only you',
};

const WHO_CAN_OPEN: Record<Schemas['PrivacyLevel'], string> = {
  public: 'Anyone with it can open it.',
  matches_only: 'Your matches can open it.',
  private: 'Only you can open it.',
};

/**
 * W-STATS-01 · a user's year in film: films and hours, films per month, how they rated, top
 * genres and directors. The owner sees who may open the page (the Statistics privacy level)
 * and shares its link. Statistics the owner keeps private answer 404: not found.
 */
export default function StatsPage({ username }: { username: string }) {
  const me = useMe();
  const owner = me !== null && sameUser(me.username, username);
  const toast = useToast();
  const name = useCinemaName(username);
  const [search, setSearch] = useSearchParams();
  const thisYear = new Date().getFullYear();
  const asked = Number(search.get('year'));
  const year = asked >= FIRST_YEAR && asked <= thisYear ? asked : thisYear;
  const [stats, reload] = useResource<YearStats>(endpoints.stats(username, year));
  const [privacy] = useResource<Schemas['PrivacySettings']>(owner ? '/api/users/me/privacy' : null);

  if (name.status === 'hidden' || stats.status === 'hidden') return <NotFound />;
  const shownName = name.status === 'ready' ? name.data : username;
  const level = privacy.status === 'ready' ? privacy.data.stats : null;

  function go(next: number) {
    const params = new URLSearchParams(search);
    if (next === thisYear) params.delete('year');
    else params.set('year', String(next));
    setSearch(params);
  }

  async function share() {
    const link = `${window.location.origin}/u/${encodeURIComponent(username)}?tab=stats&year=${year}`;
    try {
      await navigator.clipboard.writeText(link);
      toast.show({
        message: `Link copied. ${level ? WHO_CAN_OPEN[level] : ''}`.trim(),
        tone: 'success',
      });
    } catch {
      toast.show({ message: 'Couldn’t copy the link.', tone: 'error' });
    }
  }

  const current = year === thisYear;
  return (
    <div data-testid={ID} className="flex flex-col gap-10">
      <div className="flex flex-col gap-4 bg-[radial-gradient(ellipse_70%_60%_at_30%_0%,var(--color-surface-2),transparent_70%)]">
        <BackLink to={paths.cinema(username)}>{cinemaOf(shownName)}</BackLink>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="s"
            variant="ghost"
            icon="chevron_left"
            label="Previous year"
            testId={`${ID}.previous-year`}
            disabled={year <= FIRST_YEAR}
            onClick={() => go(year - 1)}
          />
          <label htmlFor="stats-year" className="sr-only">
            Year
          </label>
          <select
            id="stats-year"
            value={year}
            onChange={(event) => go(Number(event.target.value))}
            className="h-10 rounded-m border border-outline-subtle bg-surface-1 px-3 type-label-l text-text-primary"
          >
            {watchYears(thisYear).map((y) => (
              <option key={y} value={y}>
                {y === thisYear ? `${y} so far` : y}
              </option>
            ))}
          </select>
          {!current && (
            <Button
              size="s"
              variant="ghost"
              icon="chevron_right"
              label="Next year"
              testId={`${ID}.next-year`}
              onClick={() => go(year + 1)}
            />
          )}
          {owner && (
            <div className="ml-auto flex flex-wrap items-center gap-3">
              {level && (
                <span className="type-body-m text-text-secondary">
                  Visible to: <span>{LEVEL_NAMES[level]}</span> ·{' '}
                  <Link
                    to={paths.settings('privacy')}
                    className="-my-2 inline-block px-1 py-2 text-accent-text underline"
                  >
                    Change
                  </Link>
                </span>
              )}
              <Button
                variant="secondary"
                size="s"
                icon="link"
                testId={`${ID}.share`}
                onClick={() => void share()}
              >
                Share
              </Button>
            </div>
          )}
        </div>
        <div className="flex flex-col">
          <span className="type-mono-s text-accent-text uppercase">{shownName} · Year in film</span>
          <h1 data-testid={`${ID}.year`} className="type-display-xl text-text-primary uppercase">
            {year}
            {current ? ' so far' : ''}
          </h1>
        </div>
      </div>

      {stats.status === 'loading' && (
        <div aria-busy="true" className="grid gap-4 tablet:grid-cols-2">
          <Skeleton shape="row" />
          <Skeleton shape="row" />
        </div>
      )}
      {stats.status === 'failed' && (
        <ErrorState
          title="Couldn’t load your year"
          text="Check your connection and try again."
          onRetry={reload}
        />
      )}
      {stats.status === 'ready' && stats.data.films === 0 && (
        <EmptyState
          icon="calendar_month"
          title={`No films logged in ${year}`}
          text={
            owner
              ? `Log films with a ${year} watch date and your year appears here.`
              : `${shownName} hasn’t logged a film in ${year}.`
          }
          action={
            owner ? (
              <ButtonLink to={paths.cinema(username, 'diary')} variant="secondary">
                Open your diary
              </ButtonLink>
            ) : undefined
          }
        />
      )}
      {stats.status === 'ready' && stats.data.films > 0 && (
        <Year stats={stats.data} current={current} />
      )}
      <p className="flex items-center gap-3 border-t border-outline-subtle pt-4 type-body-m text-text-tertiary">
        <span className="rounded-xs border border-dashed border-outline-strong px-2 py-0.5 type-mono-s">
          TMDB
        </span>
        This product uses the TMDB API but is not endorsed or certified by TMDB.
      </p>
    </div>
  );
}

function Year({ stats, current }: { stats: YearStats; current: boolean }) {
  const hours = Math.round(stats.minutes_watched / 60);
  const days = Math.round(stats.minutes_watched / 60 / 24);
  return (
    <>
      <div data-testid={`${ID}.figures`} className="grid gap-4 tablet:grid-cols-2">
        <Figure
          value={stats.films}
          label="Films watched"
          note={
            current
              ? `Up to ${watchDay(today())}`
              : `${stats.viewings} ${stats.viewings === 1 ? 'viewing' : 'viewings'}`
          }
        />
        <Figure
          value={hours}
          label="Hours"
          tone="warm"
          note={
            stats.viewings_without_runtime > 0
              ? `${stats.viewings_without_runtime} without a known runtime`
              : days >= 1
                ? `About ${days} ${days === 1 ? 'day' : 'days'} in the dark`
                : 'Less than a day in the dark'
          }
        />
      </div>
      <PerMonth stats={stats} current={current} />
      <Ratings stats={stats} />
      <div className="grid gap-10 laptop-compact:grid-cols-2">
        <section
          data-testid={`${ID}.top-genres`}
          aria-labelledby="genres-heading"
          className="flex flex-col gap-4"
        >
          <h2 id="genres-heading" className="type-display-m uppercase">
            Top genres
          </h2>
          {stats.genres.length === 0 ? (
            <p className="type-body-m text-text-secondary">No genres known for these films.</p>
          ) : (
            <ol className="flex flex-col gap-3">
              {stats.genres.slice(0, 5).map((genre, index) => (
                <li key={genre.name} className="flex flex-col gap-1">
                  <span className="flex justify-between gap-3">
                    <span className="type-title-m">
                      {index + 1}. {genre.name}
                    </span>
                    <span className="type-mono-s text-text-secondary">{genre.films} films</span>
                  </span>
                  <span
                    aria-hidden="true"
                    className={cx(
                      'h-2 rounded-full',
                      index === 0 ? 'bg-accent-text' : 'bg-surface-3',
                    )}
                    style={{
                      width: `${Math.max(4, (genre.films / stats.genres[0].films) * 100)}%`,
                    }}
                  />
                </li>
              ))}
            </ol>
          )}
        </section>
        <section
          data-testid={`${ID}.top-directors`}
          aria-labelledby="directors-heading"
          className="flex flex-col gap-4"
        >
          <h2 id="directors-heading" className="type-display-m uppercase">
            Top directors
          </h2>
          {stats.directors.length === 0 ? (
            <p className="type-body-m text-text-secondary">No directors known for these films.</p>
          ) : (
            <ol className="flex flex-col">
              {stats.directors.slice(0, 5).map((director, index) => (
                <li key={director.id} className="border-b border-outline-subtle">
                  <PersonLink
                    id={director.id}
                    className="flex min-h-14 items-center gap-4 rounded-s px-1 hover:bg-surface-1"
                  >
                    <span className="w-5 type-mono-s text-text-tertiary">{index + 1}</span>
                    <span className="flex-1 type-title-m [overflow-wrap:anywhere]">
                      {director.name}
                    </span>
                    <span className="type-mono-s text-text-secondary">
                      {director.films} {director.films === 1 ? 'film' : 'films'}
                    </span>
                    <Icon name="chevron_right" size={20} className="text-text-tertiary" />
                  </PersonLink>
                </li>
              ))}
            </ol>
          )}
        </section>
      </div>
      {stats.top_rated && stats.top_rated.length > 0 && (
        // BG-PROF-16 (UI-076): missing when the diary is hidden from the viewer (`null`).
        <section
          data-testid={`${ID}.top-rated`}
          aria-labelledby="top-rated-heading"
          className="flex flex-col gap-4"
        >
          <h2 id="top-rated-heading" className="type-display-m uppercase">
            Highest rated this year
          </h2>
          <ol className="grid grid-cols-3 gap-4 tablet:grid-cols-6">
            {stats.top_rated.map((item) => (
              <li key={item.film.id} className="min-w-0">
                <PosterCard
                  film={toPoster(item.film)}
                  size="grid"
                  showTitle
                  myRating={item.rating}
                />
              </li>
            ))}
          </ol>
        </section>
      )}
    </>
  );
}

function Figure({
  value,
  label,
  note,
  tone = 'plain',
}: {
  value: number;
  label: string;
  note: string;
  tone?: 'plain' | 'warm';
}) {
  return (
    <div className="flex flex-col gap-1 rounded-l bg-surface-1 px-5 py-4">
      <span
        className={cx(
          'type-display-xl leading-none tabular-nums',
          tone === 'warm' ? 'text-warning-text' : 'text-text-primary',
        )}
      >
        {value.toLocaleString('en-GB')}
      </span>
      <span className="type-mono-s text-text-secondary uppercase">{label}</span>
      <span className="type-body-m text-text-tertiary">{note}</span>
    </div>
  );
}

interface Bar {
  key: string;
  label: string;
  short: string;
  value: number;
  highlight?: boolean;
  future?: boolean;
}

/**
 * A single-series bar chart: value labels on every bar, the highlighted bar striped as well as
 * coloured, a tooltip per bar on hover or focus, and "View as table" as the text alternative.
 */
function Bars({
  title,
  summary,
  bars,
  unit,
  testId,
  headingId,
}: {
  title: string;
  summary: string;
  bars: Bar[];
  unit: string;
  testId: string;
  headingId: string;
}) {
  const [table, setTable] = useState(false);
  const max = Math.max(1, ...bars.map((bar) => bar.value));
  return (
    <section data-testid={testId} aria-labelledby={headingId} className="flex flex-col gap-3">
      <div className="flex flex-wrap items-baseline justify-between gap-3">
        <h2 id={headingId} className="type-display-m uppercase">
          {title}
        </h2>
        <button
          type="button"
          onClick={() => setTable(!table)}
          className="min-h-11 type-label-l text-accent-text underline underline-offset-4"
        >
          {table ? 'View as chart' : 'View as table'}
        </button>
      </div>
      <p className="type-body-m text-text-secondary">{summary}</p>
      {table ? (
        <table className="w-full max-w-md type-body-m">
          <thead>
            <tr className="border-b border-outline-subtle text-left">
              <th scope="col" className="py-2 type-mono-s text-text-tertiary uppercase">
                {title === 'How you rated' ? 'Stars' : 'Month'}
              </th>
              <th scope="col" className="py-2 text-right type-mono-s text-text-tertiary uppercase">
                {unit}
              </th>
            </tr>
          </thead>
          <tbody>
            {bars.map((bar) => (
              <tr key={bar.key} className="border-b border-outline-subtle">
                <th scope="row" className="py-1.5 text-left font-regular">
                  {bar.label}
                </th>
                <td className="py-1.5 text-right tabular-nums">{bar.future ? '–' : bar.value}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <div aria-hidden="true" className="flex h-56 items-end gap-1 tablet:gap-2">
          {bars.map((bar) => (
            <div
              key={bar.key}
              className="group relative flex h-full min-w-0 flex-1 flex-col items-center justify-end gap-1"
            >
              <span className="pointer-events-none absolute -top-8 z-10 hidden rounded-s bg-text-primary px-2 py-1 type-label-m whitespace-nowrap text-surface-0 group-hover:block">
                {bar.label} · {bar.value} {unit.toLowerCase()}
              </span>
              <span
                className={cx(
                  'type-mono-s',
                  bar.highlight ? 'text-accent-text' : 'text-text-secondary',
                )}
              >
                {bar.future ? '–' : bar.value}
              </span>
              <span
                className={cx(
                  'w-full rounded-t-xs',
                  bar.future
                    ? 'h-1 border border-dashed border-outline-strong'
                    : bar.highlight
                      ? 'bg-[repeating-linear-gradient(135deg,var(--color-accent-text)_0_4px,var(--color-accent-fill)_4px_8px)]'
                      : 'bg-outline-strong group-hover:bg-text-tertiary',
                )}
                style={
                  bar.future
                    ? undefined
                    : { height: `${Math.max(2, (bar.value / max) * 100) * 0.8}%` }
                }
              />
              <span className="type-mono-s text-text-tertiary">{bar.short}</span>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

function PerMonth({ stats, current }: { stats: YearStats; current: boolean }) {
  const thisMonth = new Date().getMonth() + 1;
  const counts = new Map(stats.per_month.map((m) => [m.month, m.viewings]));
  const busiest = stats.per_month.reduce((best, m) => (m.viewings > best.viewings ? m : best), {
    month: 0,
    viewings: 0,
  });
  const bars = MONTHS.map((name, index) => ({
    key: name,
    label: name,
    short: name.charAt(0),
    value: counts.get(index + 1) ?? 0,
    highlight: index + 1 === busiest.month,
    future: current && index + 1 > thisMonth,
  }));
  return (
    <Bars
      title="Films per month"
      headingId="per-month-heading"
      testId={`${ID}.viewings-per-month`}
      unit="Films"
      summary={
        busiest.month
          ? `Busiest: ${MONTHS[busiest.month - 1]}, with ${busiest.viewings} ${busiest.viewings === 1 ? 'film' : 'films'}.`
          : 'No films logged by month yet.'
      }
      bars={bars}
    />
  );
}

function Ratings({ stats }: { stats: YearStats }) {
  const counts = new Map(stats.ratings.map((r) => [r.stars, r.films]));
  const steps = Array.from({ length: 10 }, (_, index) => (index + 1) / 2);
  const rated = stats.ratings.reduce((sum, r) => sum + r.films, 0);
  const top = stats.ratings.reduce((best, r) => (r.films > best.films ? r : best), {
    stars: 0,
    films: 0,
  });
  const average = rated ? stats.ratings.reduce((sum, r) => sum + r.stars * r.films, 0) / rated : 0;
  const bars = steps.map((stars) => ({
    key: String(stars),
    label: `${ratingText(stars)} ${stars === 1 ? 'star' : 'stars'}`,
    short: ratingText(stars)
      .replace(/^0\.5$/, '½')
      .replace('.5', '½'),
    value: counts.get(stars) ?? 0,
  }));
  return (
    <Bars
      title="How you rated"
      headingId="ratings-heading"
      testId={`${ID}.ratings`}
      unit="Films"
      summary={
        rated
          ? `Most often: ${ratingText(top.stars)} stars (${top.films} ${top.films === 1 ? 'film' : 'films'}). Average ${average.toFixed(1)}.` +
            (stats.unrated_films ? ` ${stats.unrated_films} unrated.` : '')
          : 'No ratings this year.'
      }
      bars={bars}
    />
  );
}
