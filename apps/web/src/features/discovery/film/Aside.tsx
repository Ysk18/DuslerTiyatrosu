import type { Schemas } from '@solaris/api-types';
import { Link, useLocation } from 'react-router';
import { paths } from '../../../app/paths.ts';
import { loginPath } from '../../../auth/next.ts';
import { Icon, RatingStars, Skeleton, tmdbImage } from '../../../design/index.ts';
import { calendarDate, countryName, type FilmState, formatStars, useApi } from '../data.ts';
import { Eyebrow } from '../parts.tsx';

const CARD = 'flex flex-col gap-3 rounded-l bg-surface-1 p-4';

/** The two letters of a platform's tile ("NF" for Netflix) when TMDB has no logo for it. */
function monogram(name: string) {
  const words = name
    .replace(/[^\p{L}\p{N}\s+]/gu, '')
    .split(/\s+/)
    .filter(Boolean);
  const letters = words.length > 1 ? words[0][0] + words[1][0] : name.slice(0, 2);
  return letters.toUpperCase();
}

/**
 * "Where to watch" (FR-05.7–FR-05.11): the platforms in the viewer's country, each opening the
 * platform's site in a new tab; the country with Change (Region settings) or, for a guest,
 * "Log in to change". When the country has no platform, one quiet line says so, so the region
 * stays visible and can be changed from here (RR-029, W-FILM-01.no-where-to-watch-data).
 */
export function WhereToWatch({
  platforms,
  country,
  member,
}: {
  platforms: Schemas['PlatformDto'][];
  country: string;
  member: string | null;
}) {
  const location = useLocation();
  const none = platforms.length === 0;
  return (
    <section
      aria-labelledby="where-to-watch"
      data-testid="W-FILM-01.where-to-watch"
      className={CARD}
    >
      <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <h2 id="where-to-watch" className="flex-1 type-display-s text-text-primary">
          Where to watch
        </h2>
        <p className="type-body-m text-text-secondary">
          <span>{countryName(country)}</span>
          <span aria-hidden="true"> · </span>
          {member ? (
            <Link
              to={paths.settings('region')}
              className="inline-flex min-h-8 items-center text-accent-text underline underline-offset-2"
            >
              Change
            </Link>
          ) : (
            <Link
              to={loginPath(`${location.pathname}${location.search}`)}
              className="inline-flex min-h-8 items-center text-accent-text underline underline-offset-2"
            >
              Log in to change
            </Link>
          )}
        </p>
      </div>
      {none ? (
        <p data-testid="W-FILM-01.not-streaming" className="type-body-m text-text-secondary">
          Not streaming in {countryName(country)} right now.
        </p>
      ) : (
        <>
          {groups(platforms).map((group) => (
            <div key={group.kind} className="flex flex-col gap-2">
              <Eyebrow>{group.label}</Eyebrow>
              <ul className="flex flex-wrap gap-3">
                {group.platforms.map((platform) => (
                  <li key={platform.key}>
                    <PlatformTile platform={platform} kind={group.kind} />
                  </li>
                ))}
              </ul>
            </div>
          ))}
          <p className="flex items-center gap-2 border-t border-outline-subtle pt-3 type-body-m text-text-tertiary">
            Data by
            <span className="rounded-xs border border-dashed border-outline-strong px-2 py-0.5 type-mono-s text-text-secondary">
              JustWatch
            </span>
          </p>
        </>
      )}
    </section>
  );
}

const KINDS: { kind: Schemas['WatchKind']; label: string }[] = [
  { kind: 'stream', label: 'Stream' },
  { kind: 'rent', label: 'Rent' },
  { kind: 'buy', label: 'Buy' },
];

/**
 * The platforms grouped as drawn: Stream, Rent, Buy (BG-CAT-08; a platform can be in several).
 * A platform whose kinds the server does not say yet stays under Stream, as before.
 */
function groups(platforms: Schemas['PlatformDto'][]) {
  return KINDS.map(({ kind, label }) => ({
    kind,
    label,
    platforms: platforms.filter((platform) =>
      platform.kinds.length === 0 ? kind === 'stream' : platform.kinds.includes(kind),
    ),
  })).filter((group) => group.platforms.length > 0);
}

/** The platform's address when it is `https`, as on mobile; anything else opens nothing. */
function safeLink(url: string): string | undefined {
  try {
    return new URL(url).protocol === 'https:' ? url : undefined;
  } catch {
    return undefined;
  }
}

/** A platform's tile: TMDB's logo when known, else its monogram; opens its site. */
function PlatformTile({
  platform,
  kind,
}: {
  platform: Schemas['PlatformDto'];
  kind: Schemas['WatchKind'];
}) {
  const logo = tmdbImage(platform.logo_path, 'w92');
  return (
    <a
      href={safeLink(platform.search_url)}
      target="_blank"
      rel="noopener noreferrer"
      aria-label={`${platform.name}, opens in a new tab`}
      title={`${platform.name} · opens in a new tab`}
      data-testid={
        kind === 'stream'
          ? `W-FILM-01.platform.${platform.key}`
          : `W-FILM-01.platform.${platform.key}.${kind}`
      }
      className="group flex w-16 flex-col items-center gap-1.5 rounded-m text-center"
    >
      <span className="relative grid size-12 place-items-center overflow-visible rounded-m border border-outline-subtle bg-surface-2 type-label-l text-text-primary group-hover:border-accent-text">
        {logo ? (
          <img src={logo} alt="" className="size-full rounded-m object-cover" />
        ) : (
          monogram(platform.name)
        )}
        <Icon
          name="open_in_new"
          size={14}
          className="absolute -top-1.5 -right-1.5 rounded-full bg-surface-1 text-text-secondary"
        />
      </span>
      <span className="type-label-m text-text-secondary">{platform.name}</span>
    </a>
  );
}

/**
 * The Solaris average, how many ratings it has and, when the server gives it, the bars of the
 * half-star distribution (BG-PROF-17).
 */
export function SolarisRating({
  average,
  count,
  distribution = [],
}: {
  average: number | null;
  count: number;
  distribution?: Schemas['RatingBucketDto'][];
}) {
  const highest = Math.max(0, ...distribution.map((bucket) => bucket.ratings));
  return (
    <section aria-labelledby="solaris-rating" className={CARD}>
      <h2 id="solaris-rating">
        <Eyebrow>Solaris rating</Eyebrow>
      </h2>
      {average !== null && count > 0 ? (
        <div
          data-testid="W-FILM-01.average"
          className="flex flex-wrap items-end gap-x-3 gap-y-2 text-text-primary"
        >
          <span className="type-display-xl">
            {formatStars(average)}
            <span className="sr-only"> out of 5 stars</span>
          </span>
          {highest > 0 && (
            <span
              data-testid="W-FILM-01.distribution"
              role="img"
              aria-label={distribution
                .map((bucket) => `${formatStars(bucket.stars)} stars: ${bucket.ratings}`)
                .join(', ')}
              className="flex h-12 flex-1 items-end gap-1"
            >
              {[...distribution]
                .sort((a, b) => a.stars - b.stars)
                .map((bucket) => (
                  <span
                    key={bucket.stars}
                    className="flex-1 rounded-t-xs bg-surface-3"
                    style={{ height: `${Math.max(4, (bucket.ratings / highest) * 100)}%` }}
                  />
                ))}
            </span>
          )}
          <span className="w-full type-mono-s text-text-secondary uppercase">
            {count.toLocaleString('en')} {count === 1 ? 'rating' : 'ratings'}
          </span>
        </div>
      ) : (
        <p className="type-body-m text-text-secondary">No ratings yet.</p>
      )}
    </section>
  );
}

/**
 * My logs of this film: that I watched it and my current rating (copy: "Each diary entry
 * keeps the rating you gave that time."), then the last entry as a row with its own date and
 * rating. The API names only the last entry of a film, so the earlier ones are in my diary.
 */
export function MyLogs({ state, member }: { state: FilmState; member: string }) {
  if (!state.logged) return null;
  return (
    <section data-testid="W-FILM-01.my-logs" className={CARD}>
      <div className="flex items-start gap-3">
        <Icon name="history" size={22} className="mt-0.5 text-success-text" />
        <div className="flex min-w-0 flex-col gap-1">
          <p data-testid="W-FILM-01.my-logs.headline" className="type-title-m text-text-primary">
            {watchedHeadline(state)}
          </p>
          <p className="type-body-m text-text-secondary">
            {state.rating !== null && state.rating !== undefined ? (
              <>
                Your current rating: {formatStars(state.rating)} stars. Each diary entry keeps the
                rating you gave that time.
              </>
            ) : (
              'Each diary entry keeps the rating you gave that time.'
            )}
          </p>
        </div>
      </div>
      <div className="flex flex-col">
        {state.last_entry_id && <LastEntry id={state.last_entry_id} member={member} />}
        {(!state.last_entry_id || state.viewings > 1) && (
          <Link to={paths.diary(member)} className={LOG_ROW}>
            <span className="flex-1">Open your diary</span>
            <Icon name="chevron_right" size={20} />
          </Link>
        )}
      </div>
    </section>
  );
}

const LOG_ROW =
  'flex min-h-11 items-center gap-3 border-t border-outline-subtle pl-8 type-body-m text-text-primary hover:text-accent-text';

/** The last diary entry: its date and the rating given that time; it opens the entry. */
function LastEntry({ id, member }: { id: string; member: string }) {
  const [entry] = useApi<Schemas['DiaryEntryViewDto']>(`/api/diary/${encodeURIComponent(id)}`);
  if (entry.status === 'loading') return <Skeleton className="my-3 ml-8 w-2/3" />;
  const data = entry.status === 'ok' ? entry.data.entry : null;
  return (
    <Link to={paths.diaryEntry(member, id)} className={LOG_ROW}>
      <span className="flex-1">
        {calendarDate(data?.watched_on)?.full ?? 'Open the last entry'}
      </span>
      {data?.rating != null && <RatingStars value={data.rating} size={14} />}
      <Icon name="chevron_right" size={20} />
    </Link>
  );
}

/**
 * "You watched this 2 times, last on 3 Nov 2026" (BG-PROF-08); "You watched this" while the
 * server does not count the viewings.
 */
function watchedHeadline(state: FilmState): string {
  const last = calendarDate(state.last_watched);
  if (state.viewings <= 0) return 'You watched this';
  const times = state.viewings === 1 ? 'once' : `${state.viewings} times`;
  return last ? `You watched this ${times}, last on ${last.short}` : `You watched this ${times}`;
}
