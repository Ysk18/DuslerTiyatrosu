import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useParams } from 'react-router';
import { useCurrentUser, useSession } from '../../api/session.ts';
import { DEFAULT_COUNTRY, countryName } from '../identity/countries.ts';
import { loginPath } from '../identity/next.ts';
import { FilmActions, MyFilmCard } from '../profile/FilmActions.tsx';
import { GuestFilmActions } from '../profile/GuestFilmActions.tsx';
import { FilmReviews } from '../profile/FilmReviews.tsx';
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

  return (
    <article data-testid="W-FILM-01" className="pb-12">
      <header className="relative -mx-4 overflow-hidden">
        {backdrop && (
          <img
            src={backdrop}
            alt=""
            className="absolute inset-0 h-full w-full object-cover opacity-40"
          />
        )}
        <div className="absolute inset-0 bg-gradient-to-b from-neutral-950/30 via-neutral-950/70 to-neutral-950" />
        <div className="relative space-y-6 px-4 pt-16 pb-6">
          {upcoming && <ReleaseBanner upcoming={upcoming} />}
          <div className="flex flex-col gap-6 sm:flex-row sm:items-end">
            <Poster film={film} />
            <div className="space-y-2">
              <h1
                data-testid="W-FILM-01.title"
                className="text-4xl font-black tracking-tight uppercase sm:text-6xl"
              >
                {film.title}
              </h1>
              {film.directors.length > 0 && (
                <p className="text-neutral-300">
                  Directed by{' '}
                  {film.directors.map((director, index) => (
                    <span key={director.id}>
                      {index > 0 && ', '}
                      <Link
                        to={`/person/${director.id}`}
                        data-testid={`W-FILM-01.director.${director.id}`}
                        className="font-semibold text-rose-400 underline underline-offset-4 hover:text-rose-300"
                      >
                        {director.name}
                      </Link>
                    </span>
                  ))}
                </p>
              )}
              {guest ? (
                <GuestFilmActions filmId={film.id} unreleased={unreleased} />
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
            </div>
          </div>
        </div>
      </header>

      {/* One column in reading order; from 1024 px the aside stands beside both parts. The second
          row takes the height a long aside leaves, so no gap opens under the overview. */}
      <div className="mt-6 grid gap-8 lg:grid-cols-[minmax(0,1fr)_20rem] lg:grid-rows-[auto_1fr]">
        <div className="min-w-0 space-y-8 lg:col-start-1">
          <Facts film={film} />
          {details?.overview && (
            <p
              data-testid="W-FILM-01.overview"
              className="max-w-prose text-lg leading-relaxed text-neutral-200"
            >
              {details.overview}
            </p>
          )}
          {!details && (
            <p className="rounded-lg border border-neutral-800 bg-neutral-900 p-4 text-neutral-300">
              The overview, cast and where to watch can't be loaded right now. Try again later.
            </p>
          )}
        </div>
        <aside className="space-y-6 empty:hidden lg:col-start-2 lg:row-span-2 lg:row-start-1">
          {details && <WhereToWatch details={details} filmId={film.id} />}
          <MyFilmCard state={state} />
        </aside>
        <div className="min-w-0 space-y-8 lg:col-start-1">
          {details && <Cast cast={details.cast} />}
          <FilmReviews
            filmId={film.id}
            unreleased={unreleased}
            logged={state?.logged}
            version={logs + ratings}
          />
        </div>
      </div>

      {/* FR-10.2: loads on its own and is simply absent while loading, empty or failed. Keyed by
          film, so a tile that opens another film never shows the old film's list. */}
      <FilmAlsoLikedShelf key={film.id} filmId={film.id} />

      {/* Last on the page: the shelf's posters and titles come from TMDB too (FR-05.3). */}
      <TmdbAttribution screenId="W-FILM-01" />
    </article>
  );
}

/** When a film that is still to come is released (W-FILM-01), in Turkey if that date is known. */
function ReleaseBanner({ upcoming }: { upcoming: Upcoming }) {
  const date = calendarDate(upcoming.release_date)?.full ?? upcoming.release_date;
  return (
    <p
      data-testid="W-FILM-01.release"
      className="w-fit rounded-lg border border-rose-900 bg-rose-950 px-4 py-2 text-sm font-semibold"
    >
      {upcoming.turkish_date
        ? `Releases in Turkey on ${date}`
        : `Releases on ${date} · worldwide date`}
    </p>
  );
}

function Poster({ film }: { film: FilmInfo }) {
  const poster = tmdbImage(film.poster_path, 'w342');
  if (!poster) {
    return (
      <div className="flex aspect-[2/3] w-40 shrink-0 items-center justify-center rounded-lg border border-neutral-700 bg-neutral-900 p-3 text-center font-bold text-neutral-300 sm:w-56">
        {film.title}
      </div>
    );
  }
  return (
    <img
      src={poster}
      alt={`${film.title} poster`}
      className="aspect-[2/3] w-40 shrink-0 rounded-lg object-cover shadow-2xl sm:w-56"
    />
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
      className="flex flex-wrap gap-x-10 gap-y-4 rounded-lg border border-neutral-800 bg-neutral-900 px-4 py-3"
    >
      {facts.map(([label, value]) => (
        <li key={label}>
          <span className="block font-mono text-xs tracking-widest text-neutral-400 uppercase">
            {label}
          </span>
          <span className="font-semibold">{value}</span>
        </li>
      ))}
    </ul>
  );
}

function Cast({ cast }: { cast: FilmDetails['cast'] }) {
  if (cast.length === 0) return null;
  return (
    <section aria-labelledby="cast-heading">
      <h2 id="cast-heading" className="mb-3 text-2xl font-black uppercase">
        Cast
      </h2>
      <ul className="flex gap-4 overflow-x-auto pb-2">
        {cast.map((member) => {
          const photo = tmdbImage(member.profile_path, 'w185');
          return (
            <li key={member.id} className="w-28 shrink-0">
              <Link
                to={`/person/${member.id}`}
                data-testid={`W-FILM-01.cast.${member.id}`}
                className="group block space-y-1"
              >
                {photo ? (
                  <img
                    src={photo}
                    alt=""
                    className="aspect-[2/3] w-full rounded-md object-cover group-hover:opacity-80"
                  />
                ) : (
                  <span className="block aspect-[2/3] w-full rounded-md bg-neutral-800" />
                )}
                <span className="block text-sm font-semibold group-hover:underline">
                  {member.name}
                </span>
              </Link>
              {member.character && (
                <span className="block text-xs text-neutral-400">{member.character}</span>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}

/** One colour per platform key for its badge, until the platforms' own logos are added. */
const PLATFORM_COLORS: Record<string, string> = {
  netflix: 'bg-red-700',
  prime_video: 'bg-sky-700',
  disney_plus: 'bg-indigo-800',
  apple_tv: 'bg-neutral-600',
  hbo_max: 'bg-violet-800',
};

/**
 * "Where to watch" in the viewer's country (FR-05.7, FR-05.8, FR-05.10): one row per platform,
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
      className="space-y-3 rounded-lg border border-neutral-800 bg-neutral-900 p-4"
    >
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 id="where-heading" className="text-xl font-black uppercase">
          Where to watch
        </h2>
        <p className="text-sm whitespace-nowrap text-neutral-400">
          <span>{countryName(country)}</span>
          {' · '}
          <Link
            to={signedIn ? '/settings/region' : loginPath(`/film/${filmId}`)}
            data-testid="W-FILM-01.change-country"
            aria-label={signedIn ? 'Change country' : undefined}
            className="text-neutral-200 underline underline-offset-4 hover:text-white"
          >
            {signedIn ? 'Change' : 'Log in to change'}
          </Link>
        </p>
      </div>
      <ul className="space-y-2">
        {details.platforms.map((platform) => (
          <li key={platform.key}>
            <a
              href={platform.search_url}
              data-testid={`W-FILM-01.platform.${platform.key.replaceAll('_', '-')}`}
              target="_blank"
              rel="noopener noreferrer"
              aria-label={`${platform.name}, search opens in a new tab`}
              className="flex items-center gap-3 rounded-md px-2 py-2 font-semibold hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
            >
              <span
                aria-hidden="true"
                className={`size-8 shrink-0 rounded-md ${PLATFORM_COLORS[platform.key] ?? 'bg-neutral-700'}`}
              />
              {platform.name}
            </a>
          </li>
        ))}
      </ul>
      <p className="font-mono text-xs text-neutral-400">Where to watch data by JustWatch</p>
    </section>
  );
}
