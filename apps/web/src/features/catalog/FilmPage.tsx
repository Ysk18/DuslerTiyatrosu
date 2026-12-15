import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useParams } from 'react-router';
import Icon from '../../design/Icon.tsx';
import PersonArt from '../../design/PersonArt.tsx';
import PosterArt from '../../design/PosterArt.tsx';
import ScrollRow from '../../design/ScrollRow.tsx';
import { linkClass } from '../../design/styles.ts';
import { useCurrentUser, useSession } from '../../api/session.ts';
import { DEFAULT_COUNTRY, countryName } from '../identity/countries.ts';
import { loginPath } from '../identity/next.ts';
import { FilmActions, MyFilmCard } from '../profile/FilmActions.tsx';
import { GuestFilmActions } from '../profile/GuestFilmActions.tsx';
import { useFilmReviews } from '../profile/filmReviewList.ts';
import { FilmReviews, SolarisRating } from '../profile/FilmReviews.tsx';
import { useFilmState } from '../profile/filmState.ts';
import FilmAlsoLikedShelf from '../recommender/FilmAlsoLikedShelf.tsx';
import { calendarDate, formatRuntime, parseId, tmdbImage, useApi } from './data.ts';
import { LoadFailed, Loading, NothingHere, TmdbAttribution } from './parts.tsx';

type FilmPageDto = Schemas['FilmPageDto'];
type FilmInfo = Schemas['FilmInfoDto'];
type FilmDetails = Schemas['FilmDetailsDto'];
type Upcoming = Schemas['UpcomingReleaseDto'];

/**
 * The film page (W-FILM-01; FR-05.3, FR-05.7, FR-05.8, FR-05.11, FR-05.14, UC-05.1): the film,
 * its directors, facts, overview and cast, "Where to watch" with a search link per platform,
 * "People who liked this also liked" (FR-10.2, from the recommender) and the TMDB attribution.
 * Public: guests see Turkey's platforms, the API's default, and members those of their country
 * (FR-05.10). The profile area adds the actions of a signed-in viewer (log, rate, watchlist,
 * lists) and the Solaris average with the reviews (FR-08.1, FR-08.2, FR-08.7). A film that is not
 * out yet has its release date on top and no log or rating.
 */
export default function FilmPage() {
  const { id } = useParams();
  const filmId = parseId(id);
  const session = useSession();
  const country = useCurrentUser()?.country;
  const path =
    country === undefined
      ? `/api/films/${filmId}`
      : `/api/films/${filmId}?country=${encodeURIComponent(country)}`;
  // After a reload the country is known only once the session is: do not ask for Turkey first.
  const waiting = session.status === 'unknown';
  const [film, retry] = useApi<FilmPageDto>(filmId === null || waiting ? null : path);

  if (filmId !== null && waiting) return <Loading />;
  switch (film.status) {
    case 'loading':
      return <Loading />;
    case 'not-found':
      return <NothingHere />;
    case 'error':
      return <LoadFailed retry={retry} />;
    case 'ok':
      return <Film key={film.data.film.id} page={film.data} />;
  }
}

function Film({ page }: { page: FilmPageDto }) {
  const { film, details, upcoming } = page;
  const unreleased = upcoming?.released === false;
  const backdrop = tmdbImage(details?.backdrop_path, 'w1280');
  // A log can change the viewer's own state (it takes the film off the watchlist), and a log or a
  // rating the film's Solaris average: they load again.
  const [logs, setLogs] = useState(0);
  const [ratings, setRatings] = useState(0);
  const guest = useSession().status === 'anonymous';
  const [state, changeState] = useFilmState(film.id, logs);
  const reviews = useFilmReviews(film.id, logs + ratings);

  return (
    <article data-testid="W-FILM-01" className="-mx-4 lg:-mx-8">
      <div className="relative h-[200px] overflow-hidden md:h-[300px] lg:h-[380px]">
        {backdrop ? (
          <img src={backdrop} alt="" className="size-full object-cover object-[50%_25%]" />
        ) : (
          <div className="size-full bg-surface-2 stripes" />
        )}
        <div className="absolute inset-0 bg-[linear-gradient(90deg,rgba(13,10,10,.75),transparent_60%),linear-gradient(transparent_40%,var(--color-surface-0))]" />
      </div>
      <div className="relative -mt-[90px] flex max-w-[1200px] flex-col gap-6 px-4 pb-8 md:-mt-[150px] md:px-8 lg:-mt-[230px] lg:px-10">
        {upcoming && <ReleaseBanner upcoming={upcoming} />}
        <header className="flex items-end gap-4 lg:gap-7">
          <div className="relative w-[110px] shrink-0 md:w-[180px] lg:w-[220px]">
            <PosterArt
              src={tmdbImage(film.poster_path, 'w342')}
              title={film.title}
              alt={`${film.title} poster`}
              className="w-full rounded-[6px] shadow-[0_16px_40px_rgba(0,0,0,.6)]"
            />
            {state?.logged && (
              <span
                role="img"
                aria-label="Watched"
                className="absolute top-2 right-2 grid size-7 place-items-center rounded-full bg-surface-0/85 text-success-text"
              >
                <Icon name="check" className="size-[18px]" />
              </span>
            )}
          </div>
          <div className="flex min-w-0 flex-1 flex-col gap-2 pb-1">
            <h1
              data-testid="W-FILM-01.title"
              className="text-[34px] leading-[.95] text-balance [overflow-wrap:anywhere] md:text-[56px] xl:text-[72px]"
            >
              {film.title}
            </h1>
            {film.directors.length > 0 && (
              <p className="text-[15px] text-secondary">
                Directed by{' '}
                {film.directors.map((director, index) => (
                  <span key={director.id}>
                    {index > 0 && ', '}
                    <Link
                      to={`/person/${director.id}`}
                      data-testid={`W-FILM-01.director.${director.id}`}
                      className={linkClass}
                    >
                      {director.name}
                    </Link>
                  </span>
                ))}
              </p>
            )}
          </div>
        </header>

        {/* One column in reading order; from 1024 px the aside stands beside both parts. The second
            row takes the height a long aside leaves, so no gap opens under the overview. */}
        <div className="relative grid grid-cols-[minmax(0,1fr)] items-start gap-x-10 gap-y-7 lg:grid-cols-[minmax(0,1fr)_340px] lg:grid-rows-[auto_1fr]">
          <div className="flex min-w-0 flex-col gap-5 lg:col-start-1">
            {guest ? (
              <GuestFilmActions film={film} unreleased={unreleased} />
            ) : (
              <FilmActions
                film={film}
                unreleased={unreleased}
                state={state}
                onState={changeState}
                onLogged={() => setLogs((count) => count + 1)}
                onRated={() => setRatings((count) => count + 1)}
              />
            )}
            <Facts film={film} />
            {details?.overview && (
              <p
                data-testid="W-FILM-01.overview"
                className="max-w-[680px] text-base leading-[25px] text-pretty text-secondary"
              >
                {details.overview}
              </p>
            )}
            {!details && (
              <p className="rounded-ticket bg-surface-1 p-4 text-sm text-secondary">
                The overview, cast and where to watch can't be loaded right now. Try again later.
              </p>
            )}
          </div>
          <aside className="flex min-w-0 flex-col gap-4 empty:hidden lg:col-start-2 lg:row-span-2 lg:row-start-1">
            {details && <WhereToWatch details={details} filmId={film.id} />}
            <SolarisRating reviews={reviews} />
            <MyFilmCard state={state} />
          </aside>
          <div className="flex min-w-0 flex-col gap-7 lg:col-start-1">
            {details && <Cast cast={details.cast} />}
            {/* FR-10.2: loads on its own and is simply absent while loading, empty or failed. Keyed
                by film, so a tile that opens another film never shows the old film's list. */}
            <FilmAlsoLikedShelf key={film.id} filmId={film.id} />
            <FilmReviews
              filmId={film.id}
              reviews={reviews}
              unreleased={unreleased}
              logged={state?.logged}
            />
          </div>
        </div>

        {/* Last on the page: the shelf's posters and titles come from TMDB too (FR-05.3). */}
        <TmdbAttribution screenId="W-FILM-01" />
      </div>
    </article>
  );
}

/** When a film that is still to come is released (W-FILM-01), in Turkey if that date is known. */
function ReleaseBanner({ upcoming }: { upcoming: Upcoming }) {
  const date = calendarDate(upcoming.release_date)?.full ?? upcoming.release_date;
  return (
    <p
      data-testid="W-FILM-01.release"
      className="flex items-center gap-2.5 self-start rounded-m border border-[#6b2a2e] bg-accent-container px-3.5 py-2.5 text-sm font-semibold"
    >
      <Icon name="event_upcoming" className="size-5 text-accent-text" />
      {upcoming.turkish_date
        ? `Releases in Turkey on ${date}`
        : `Releases on ${date} · worldwide date`}
    </p>
  );
}

function Facts({ film }: { film: FilmInfo }) {
  const facts: [string, string][] = [];
  if (film.release_year != null) facts.push(['Year', String(film.release_year)]);
  if (film.runtime_minutes != null) facts.push(['Runtime', formatRuntime(film.runtime_minutes)]);
  if (film.genres.length > 0) facts.push(['Genres', film.genres.join(', ')]);
  if (film.original_title && film.original_title !== film.title) {
    facts.push(['Original title', film.original_title]);
  }
  return (
    <ul
      data-testid="W-FILM-01.facts"
      aria-label="Film facts"
      className="grid grid-cols-2 gap-x-5 gap-y-3 rounded-ticket bg-surface-1 px-4 py-3.5 xl:auto-cols-auto xl:grid-flow-col xl:grid-cols-none"
    >
      {facts.map(([label, value]) => (
        <li key={label} className="flex min-w-0 flex-col gap-[3px]">
          <span className="font-mono text-[10px] font-medium tracking-[.08em] text-tertiary uppercase">
            {label}
          </span>
          <span className="text-[15px] font-semibold">{value}</span>
        </li>
      ))}
    </ul>
  );
}

function Cast({ cast }: { cast: FilmDetails['cast'] }) {
  if (cast.length === 0) return null;
  return (
    <ScrollRow title="Cast" what="people">
      {cast.map((member) => (
        <li key={member.id} className="flex w-24 shrink-0 flex-col gap-1 lg:w-28">
          <Link
            to={`/person/${member.id}`}
            data-testid={`W-FILM-01.cast.${member.id}`}
            className="group flex flex-col gap-1 rounded-s focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
          >
            <PersonArt
              src={tmdbImage(member.profile_path, 'w185')}
              name={member.name}
              className="aspect-[2/3] w-full rounded-s"
            />
            <span
              title={member.name}
              className="truncate text-[13px] leading-[17px] font-semibold group-hover:underline"
            >
              {member.name}
            </span>
          </Link>
          {member.character && (
            <span title={member.character} className="truncate text-xs text-tertiary">
              {member.character}
            </span>
          )}
        </li>
      ))}
    </ScrollRow>
  );
}

/** The short name on a platform's tile, until the platforms' own logos are added. */
const monogram = (name: string) =>
  name
    .split(/\s+/)
    .map((word) => word[0])
    .join('')
    .slice(0, 2);

/**
 * "Where to watch" in the viewer's country (FR-05.7, FR-05.8, FR-05.10): one tile per platform,
 * opening the platform's website on a search for the film in a new tab. Hidden without platforms
 * (FR-05.11).
 */
function WhereToWatch({ details, filmId }: { details: FilmDetails; filmId: number }) {
  const signedIn = useSession().status === 'authenticated';
  const country = useCurrentUser()?.country ?? DEFAULT_COUNTRY;
  if (details.platforms.length === 0) return null;
  return (
    <section
      data-testid="W-FILM-01.where-to-watch"
      aria-labelledby="where-heading"
      className="flex flex-col gap-3.5 rounded-ticket bg-surface-1 p-4"
    >
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 id="where-heading" className="text-[22px] leading-none">
          Where to watch
        </h2>
        <p className="text-[13px] whitespace-nowrap text-secondary">
          <span>{countryName(country)}</span>
          {' · '}
          <Link
            to={signedIn ? '/settings/region' : loginPath(`/film/${filmId}`)}
            data-testid="W-FILM-01.change-country"
            aria-label={signedIn ? 'Change country' : undefined}
            className={linkClass}
          >
            {signedIn ? 'Change' : 'Log in to change'}
          </Link>
        </p>
      </div>
      <ul className="flex flex-wrap gap-2.5">
        {details.platforms.map((platform) => (
          <li key={platform.key}>
            <a
              href={platform.search_url}
              data-testid={`W-FILM-01.platform.${platform.key.replaceAll('_', '-')}`}
              target="_blank"
              rel="noopener noreferrer"
              aria-label={`${platform.name}, search opens in a new tab`}
              title={`Search on ${platform.name} · opens in a new tab`}
              className="group relative flex w-14 flex-col items-center gap-1 rounded-m text-secondary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
            >
              <span
                aria-hidden="true"
                className="grid size-12 place-items-center rounded-m border border-outline-subtle bg-surface-2 font-display text-lg font-extrabold text-primary uppercase group-hover:bg-surface-3"
              >
                {monogram(platform.name)}
              </span>
              <span className="absolute -top-1 right-0 grid size-[18px] place-items-center rounded-full bg-surface-0">
                <Icon name="open_in_new" className="size-3" />
              </span>
              <span className="text-center text-[11px] leading-[13px]">{platform.name}</span>
            </a>
          </li>
        ))}
      </ul>
      <p className="border-t border-surface-3 pt-2 text-xs text-tertiary">
        Where to watch data by JustWatch
      </p>
    </section>
  );
}
