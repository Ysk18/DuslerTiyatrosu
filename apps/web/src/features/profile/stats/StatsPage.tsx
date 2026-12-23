import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useCallback, useState } from 'react';
import { Link, useSearchParams } from 'react-router';
import { paths } from '../../../app/paths.ts';
import {
  Button,
  ButtonLink,
  cx,
  FilmLink,
  Icon,
  initials,
  NotFound,
  PersonLink,
  PosterCard,
  RatingStars,
  tmdbImage,
  useLayout,
  useToast,
} from '../../../design/index.ts';
import {
  countOf,
  endpoints,
  grouped,
  MONTHS,
  ratingText,
  sameUser,
  today,
  toPoster,
  useMe,
  useResource,
  watchDay,
  FIRST_YEAR,
  type YearStats,
} from '../data.ts';
import { useCinemaName } from '../hooks.ts';
import LogFilmDialog from '../diary/LogFilmDialog.tsx';
import { useShelfShell } from '../shelfShell.tsx';
import { YearPicker } from './YearPicker.tsx';

const ID = 'W-STATS-01';
/** The year and the two figures: twice the largest token, poster size (W-STATS-01.desktop). */
const HERO =
  'font-display font-extrabold uppercase text-[length:calc(var(--text-display-xl)*1.5)] leading-[0.85] tablet:text-[length:calc(var(--text-display-xl)*2.5)]';
const FIGURE =
  'font-display font-extrabold tabular-nums text-[length:calc(var(--text-display-xl)*1.8)] leading-[0.9] tablet:text-[length:calc(var(--text-display-xl)*2.5)] [overflow-wrap:anywhere]';
const HEADING = 'type-display-m text-text-primary uppercase tablet:type-display-l';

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
  const [logging, setLogging] = useState(false);
  const openLog = useCallback(() => setLogging(true), []);
  useShelfShell({ title: 'Year in film', username, onLog: owner ? openLog : undefined });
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
    <div data-testid={ID} className="flex flex-col gap-12">
      <section className="flex flex-col gap-4 rounded-sheet bg-[radial-gradient(60%_60%_at_50%_0%,var(--color-surface-3),transparent_70%)] py-2 tablet:p-6">
        <div className="flex flex-wrap items-center gap-2">
          <YearPicker username={username} year={year} thisYear={thisYear} onPick={go} />
          <Button
            size="s"
            variant="ghost"
            icon="chevron_left"
            label="Previous year"
            testId={`${ID}.previous-year`}
            disabled={year <= FIRST_YEAR}
            onClick={() => go(year - 1)}
          />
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
            <div className="flex flex-wrap items-center gap-x-2.5 gap-y-2 tablet:ml-auto">
              {level && (
                <span className="type-body-m text-text-secondary">
                  Visible to: <span>{LEVEL_NAMES[level]}</span> ·{' '}
                  <Link
                    to={paths.settings('privacy')}
                    className="-my-2 inline-block py-2 font-semibold text-accent-text underline"
                  >
                    Change
                  </Link>
                </span>
              )}
              <Button
                variant="secondary"
                size="s"
                icon="link"
                className="h-11 px-3.5"
                testId={`${ID}.share`}
                onClick={() => void share()}
              >
                Share
              </Button>
            </div>
          )}
        </div>
        <span className="type-mono-s tracking-widest text-accent-text uppercase">
          <Link to={paths.cinema(username)} className="[overflow-wrap:anywhere] hover:underline">
            {shownName}
          </Link>{' '}
          · Year in film
        </span>
        <h1 data-testid={`${ID}.year`} className={cx(HERO, 'text-text-primary')}>
          {year}
          {current ? ' so far' : ''}
        </h1>
        {stats.status === 'loading' && (
          <>
            <div aria-busy="true" className="grid gap-4 tablet:grid-cols-2">
              <span className="h-35 rounded-l bg-surface-1 motion-safe:animate-pulse" />
              <span className="h-35 rounded-l bg-surface-1 motion-safe:animate-pulse" />
            </div>
            <span role="status" className="type-body-m text-text-tertiary">
              {owner ? 'Counting your year…' : 'Counting the year…'}
            </span>
          </>
        )}
        {stats.status === 'failed' && (
          <Message
            icon="cloud_off"
            alert
            title={owner ? 'Couldn’t load your year' : `Couldn’t load ${shownName}’s year`}
            text="Check your connection and try again."
            action={
              <Button variant="secondary" onClick={reload}>
                Try again
              </Button>
            }
          />
        )}
        {stats.status === 'ready' && stats.data.films === 0 && (
          <Message
            icon="movie_off"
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
          <Figures stats={stats.data} current={current} />
        )}
      </section>
      {stats.status === 'ready' && stats.data.films === 1 && (
        <OneFilm username={username} stats={stats.data} whose={owner ? 'Your' : `${shownName}’s`} />
      )}
      {stats.status === 'ready' && stats.data.films > 1 && (
        <Year stats={stats.data} current={current} />
      )}
      <p className="flex items-center gap-3 border-t border-outline-subtle pt-4 type-label-m font-regular text-text-tertiary">
        <span className="shrink-0 rounded-xs border border-dashed border-outline-strong px-2 py-0.5 type-mono-s">
          TMDB
        </span>
        This product uses the TMDB API but is not endorsed or certified by TMDB.
      </p>
      {logging && (
        <LogFilmDialog username={username} onClose={() => setLogging(false)} onLogged={reload} />
      )}
    </div>
  );
}

/** A state of the whole year, at the left under the year as the frames draw it. */
function Message({
  icon,
  title,
  text,
  action,
  alert = false,
}: {
  icon: string;
  title: string;
  text: string;
  action?: ReactNode;
  alert?: boolean;
}) {
  return (
    <div role={alert ? 'alert' : undefined} className="flex flex-col items-start gap-2.5 py-8">
      <Icon name={icon} size={40} className="text-outline-strong" />
      <p className="type-title-l text-text-primary">{title}</p>
      <p className="max-w-md type-body-l text-text-secondary">{text}</p>
      {action}
    </div>
  );
}

/** "2 h 4 min", "45 min". */
function duration(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  return [hours > 0 && `${hours} h`, (rest > 0 || hours === 0) && `${rest} min`]
    .filter(Boolean)
    .join(' ');
}

function Figures({ stats, current }: { stats: YearStats; current: boolean }) {
  const hours = Math.round(stats.minutes_watched / 60);
  const days = Math.round(stats.minutes_watched / 60 / 24);
  return (
    <div data-testid={`${ID}.figures`} className="grid gap-4 tablet:grid-cols-2">
      <Figure
        value={stats.films}
        label={stats.films === 1 ? 'Film watched' : 'Films watched'}
        note={
          current
            ? `Up to ${watchDay(today())}`
            : stats.films === 1
              ? String(stats.year)
              : countOf(stats.viewings, false, 'viewing')
        }
      />
      <Figure
        value={hours}
        label={hours === 1 ? 'Hour' : 'Hours'}
        tone="warm"
        note={
          stats.viewings_without_runtime > 0
            ? `${grouped(stats.viewings_without_runtime)} without a known runtime`
            : stats.films === 1
              ? duration(stats.minutes_watched)
              : days >= 1
                ? `About ${countOf(days, false, 'day')} in the dark`
                : 'Less than a day in the dark'
        }
      />
    </div>
  );
}

/**
 * W-STATS-01.a-single-film · one film makes no chart: the film itself instead. It is read from
 * the diary; when that is hidden from the viewer only the sentence stays.
 */
function OneFilm({
  username,
  stats,
  whose,
}: {
  username: string;
  stats: YearStats;
  whose: string;
}) {
  const [diary] = useResource<Schemas['DiaryPageDto']>(
    endpoints.diary(username, 1, String(stats.year)),
  );
  if (diary.status === 'loading') return null;
  const entry = diary.status === 'ready' ? diary.data.entries[0] : undefined;
  const poster = entry && tmdbImage(entry.film.poster_path, 'w342');
  return (
    <section
      data-testid={`${ID}.one-film`}
      aria-label={`${whose} one film of ${stats.year}`}
      className="flex items-center gap-5 rounded-l bg-surface-1 p-5"
    >
      {entry && (
        <span
          aria-hidden="true"
          className="aspect-poster w-20 shrink-0 overflow-hidden rounded-xs bg-surface-2 tablet:w-30"
        >
          {poster && <img src={poster} alt="" className="size-full object-cover" />}
        </span>
      )}
      <div className="flex min-w-0 flex-col gap-1.5">
        {entry && (
          <>
            <span className="type-mono-s text-text-tertiary uppercase [overflow-wrap:anywhere]">
              {whose} one film of {stats.year}
            </span>
            <h2 className="type-display-m uppercase [overflow-wrap:anywhere]">
              <FilmLink id={entry.film.id} className="hover:underline">
                {entry.film.title}
              </FilmLink>
            </h2>
            <span className="flex flex-wrap items-center gap-x-1 type-body-m text-text-secondary">
              Watched {watchDay(entry.watched_on)}
              {typeof entry.rating === 'number' && (
                <>
                  {' '}
                  · <RatingStars value={entry.rating} size={16} />
                </>
              )}
              {stats.viewings === 1 && stats.minutes_watched > 0 && (
                <> · {duration(stats.minutes_watched)}</>
              )}
            </span>
          </>
        )}
        <p className="type-body-m text-text-secondary">
          Charts need a few more films.{entry && ' Here’s the one that made the year.'}
        </p>
      </div>
    </section>
  );
}

function Year({ stats, current }: { stats: YearStats; current: boolean }) {
  return (
    <>
      <PerMonth stats={stats} current={current} />
      <Ratings stats={stats} />
      <div className="grid gap-12 laptop-compact:grid-cols-2 laptop-compact:gap-10">
        <section
          data-testid={`${ID}.top-genres`}
          aria-labelledby="genres-heading"
          className="flex flex-col gap-4"
        >
          <h2 id="genres-heading" className={HEADING}>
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
                    <span className="type-mono-s text-text-secondary normal-case">
                      {countOf(genre.films, false, 'film')}
                    </span>
                  </span>
                  <span
                    aria-hidden="true"
                    className={cx(
                      'h-3 rounded-xs',
                      index === 0 ? 'bg-accent-text' : 'bg-outline-strong',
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
          <h2 id="directors-heading" className={HEADING}>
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
                    className="flex min-h-15 items-center gap-3 rounded-s hover:bg-surface-1"
                  >
                    <span className="w-5 type-mono-s text-text-tertiary">{index + 1}</span>
                    <span
                      aria-hidden="true"
                      className="grid size-11 shrink-0 place-items-center rounded-full bg-surface-3 type-label-l text-text-secondary"
                    >
                      {initials(director.name)}
                    </span>
                    <span className="min-w-0 flex-1 type-title-m [overflow-wrap:anywhere]">
                      {director.name}
                    </span>
                    <span className="type-mono-s text-text-secondary normal-case">
                      {countOf(director.films, false, 'film')}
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
          <h2 id="top-rated-heading" className={HEADING}>
            Highest rated this year
          </h2>
          <ol className="grid grid-cols-3 gap-3.5 tablet:grid-cols-6">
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
    <div className="flex flex-col gap-1 rounded-l bg-surface-1 px-5 py-4.5">
      <span className={cx(FIGURE, tone === 'warm' ? 'text-warning-text' : 'text-text-primary')}>
        {grouped(value)}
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
  one = 'film',
  testId,
  headingId,
}: {
  title: string;
  summary: string;
  bars: Bar[];
  /** What a bar counts, in the singular. */
  one?: string;
  testId: string;
  headingId: string;
}) {
  const [table, setTable] = useState(false);
  const phone = useLayout() === 'phone';
  const max = Math.max(1, ...bars.map((bar) => bar.value));
  /** On a phone twelve four-digit numbers don't fit side by side: "1.1k" (WPR-049). */
  const short = (value: number) =>
    phone && value >= 1000 ? `${Number((value / 1000).toFixed(1))}k` : grouped(value);
  return (
    <section data-testid={testId} aria-labelledby={headingId} className="flex flex-col gap-3">
      <div className="flex flex-wrap items-baseline justify-between gap-x-3">
        <h2 id={headingId} className={HEADING}>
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
                {one}s
              </th>
            </tr>
          </thead>
          <tbody>
            {bars.map((bar) => (
              <tr key={bar.key} className="border-b border-outline-subtle">
                <th scope="row" className="py-1.5 text-left font-regular">
                  {bar.label}
                </th>
                <td className="py-1.5 text-right tabular-nums">
                  {bar.future ? '–' : grouped(bar.value)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <div aria-hidden="true" className="flex h-58 items-end gap-1 tablet:h-68 tablet:gap-2.5">
          {bars.map((bar, index) => (
            <div
              key={bar.key}
              className="group relative flex h-full min-w-0 flex-1 flex-col items-center justify-end"
            >
              <span
                className={cx(
                  'pointer-events-none absolute -top-8 z-10 hidden rounded-s bg-text-primary px-2.5 py-2 type-body-m font-semibold whitespace-nowrap text-surface-0 shadow-2 group-hover:block',
                  // Inside the page at both ends.
                  index < 2 && 'left-0',
                  index > bars.length - 3 && 'right-0',
                )}
              >
                {bar.label} · {countOf(bar.value, false, one)}
              </span>
              <span
                className={cx(
                  'type-mono-s',
                  bar.highlight ? 'text-accent-text' : 'text-text-secondary',
                )}
              >
                {bar.future ? '–' : short(bar.value)}
              </span>
              <span
                className={cx(
                  'w-full rounded-t-xs',
                  bar.future
                    ? 'h-1 border border-dashed border-outline-strong'
                    : bar.highlight
                      ? 'bg-[repeating-linear-gradient(135deg,var(--color-accent-text)_0_4px,var(--color-accent-fill)_4px_8px)]'
                      : 'bg-outline-strong',
                  !bar.future && 'group-hover:ring-2 group-hover:ring-text-primary',
                )}
                style={
                  bar.future
                    ? undefined
                    : { height: `${Math.max(2, (bar.value / max) * 100) * 0.78}%` }
                }
              />
              <span className="w-full border-t border-outline-subtle pt-2 text-center type-mono-s text-text-tertiary">
                {bar.short}
              </span>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

function PerMonth({ stats, current }: { stats: YearStats; current: boolean }) {
  // The API counts viewings per month: films only as long as nothing was watched twice (WPR-047).
  const one = stats.viewings === stats.films ? 'film' : 'viewing';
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
      title={one === 'film' ? 'Films per month' : 'Viewings per month'}
      headingId="per-month-heading"
      testId={`${ID}.viewings-per-month`}
      one={one}
      summary={
        busiest.month
          ? `Busiest: ${MONTHS[busiest.month - 1]}, with ${countOf(busiest.viewings, false, one)}.`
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
      summary={
        rated
          ? `Most often: ${ratingText(top.stars)} stars (${countOf(top.films, false, 'film')}). Average ${average.toFixed(1)}.` +
            (stats.unrated_films ? ` ${stats.unrated_films} unrated.` : '')
          : 'No ratings this year.'
      }
      bars={bars}
    />
  );
}
