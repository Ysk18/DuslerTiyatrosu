import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  Button,
  ErrorState,
  Icon,
  NotFound,
  PersonLink,
  PosterCard,
  Shelf,
  Skeleton,
  tmdbImage,
  useLayout,
  fadeInImage,
} from '../../design/index.ts';
import {
  calendarDate,
  type FilmState,
  filmStatePath,
  formatRuntime,
  parseId,
  useApi,
  useCountry,
  useMember,
  personInitials,
} from './data.ts';
import { MyLogs, SolarisRating, WhereToWatch } from './film/Aside.tsx';
import { FilmActions } from './film/FilmActions.tsx';
import { Reviews } from './film/Reviews.tsx';
import { Attribution, BackButton, Eyebrow } from './parts.tsx';

type FilmPage = Schemas['FilmPageDto'];

// The phone and tablet frames draw no top bar: the back arrow sits on the backdrop.
const SHELL_WIDE = { bleed: true } as const;
const SHELL_NARROW = { bleed: true, topBar: false } as const;

/**
 * W-FILM-01 · Film page (FR-05.3, FR-05.7–FR-05.11, FR-08.7, FR-10.2), open to guests. The
 * header (backdrop, poster, title, directors), the action row, the facts and overview, then
 * cast, "People who liked this also liked" and reviews; the side column holds Where to watch,
 * the Solaris rating and my logs (below 1024 px they move under the overview, as drawn).
 */
export default function FilmScreen() {
  const layout = useLayout();
  const narrow = layout === 'phone' || layout === 'tablet';
  useShellOptions(narrow ? SHELL_NARROW : SHELL_WIDE);
  const { id } = useParams();
  const filmId = parseId(id);
  const country = useCountry();
  const member = useMember();
  const [film, retry] = useApi<FilmPage>(
    filmId === null ? null : `/api/films/${filmId}?country=${encodeURIComponent(country)}`,
  );

  if (film.status === 'not-found') return <NotFound />;
  if (film.status === 'error') {
    return (
      <div data-testid="W-FILM-01" className="px-4 py-6 laptop-compact:px-8">
        <ErrorState variant="page" onRetry={retry} />
      </div>
    );
  }
  if (film.status === 'loading' || filmId === null) return <FilmSkeleton />;
  return (
    <Film
      key={filmId}
      filmId={filmId}
      page={film.data}
      country={country}
      member={member}
      narrow={narrow}
      retry={retry}
    />
  );
}

function Film({
  filmId,
  page,
  country,
  member,
  narrow,
  retry,
}: {
  filmId: number;
  page: FilmPage;
  country: string;
  member: string | null;
  narrow: boolean;
  retry: () => void;
}) {
  const { film, details } = page;
  const [state, setState] = useState<FilmState | null>(null);
  const [stateAttempt, setStateAttempt] = useState(0);
  const [reviewsVersion, setReviewsVersion] = useState(0);
  const reloadReviews = () => setReviewsVersion((n) => n + 1);
  const [rating, setRating] = useState<{
    average: number | null;
    count: number;
    distribution: Schemas['RatingBucketDto'][];
  } | null>(null);
  const onAverage = useCallback(
    (average: number | null, count: number, distribution: Schemas['RatingBucketDto'][]) =>
      setRating({ average, count, distribution }),
    [],
  );
  const release = film.upcoming ? calendarDate(film.release_date) : null;
  // `film.upcoming` is only about the date shown, the Turkish one. A film already out in another
  // country can be logged and rated.
  const unreleased = page.upcoming?.released === false;

  useEffect(() => {
    if (!member) return;
    const controller = new AbortController();
    api<FilmState>(filmStatePath(filmId), { signal: controller.signal })
      .then(setState)
      .catch(() => {});
    return () => controller.abort();
  }, [filmId, member, stateAttempt]);

  const backdrop = tmdbImage(details?.backdrop_path, 'w780');
  const poster = tmdbImage(film.poster_path, 'w342');
  const watched = Boolean(member && state?.logged);
  const diaryFilm = {
    id: film.id,
    title: film.title,
    year: film.release_year,
    poster_path: film.poster_path,
  };

  return (
    <article data-testid="W-FILM-01" className="flex flex-col pb-12">
      <title>{`${film.title} · Solaris`}</title>
      <div className="relative isolate">
        <div
          aria-hidden="true"
          className="absolute inset-x-0 top-0 -z-10 h-72 overflow-hidden bg-surface-1 tablet:h-96"
        >
          {backdrop && (
            <img
              ref={fadeInImage}
              src={backdrop}
              alt=""
              className="size-full object-cover opacity-60"
            />
          )}
          <span className="absolute inset-0 bg-(image:--gradient-scrim-poster)" />
          <span className="absolute inset-x-0 bottom-0 h-24 bg-linear-to-b from-transparent to-surface-0" />
        </div>
        {narrow && <BackButton className="absolute top-2 left-2" />}
        <div className="mx-auto flex w-full max-w-300 items-end gap-4 px-4 pt-28 tablet:gap-6 tablet:px-8 tablet:pt-44 laptop-compact:pt-36">
          <div className="relative w-28 shrink-0 overflow-hidden rounded-poster bg-surface-2 shadow-2 tablet:w-44 laptop-compact:w-52">
            {poster ? (
              <img
                ref={fadeInImage}
                src={poster}
                alt=""
                className="aspect-poster w-full object-cover"
              />
            ) : (
              <span className="grid aspect-poster w-full place-items-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_8px,var(--color-surface-1)_8px_16px)] text-text-tertiary">
                <Icon name="movie" size={40} />
              </span>
            )}
            {watched && (
              <span className="absolute top-2 right-2 grid size-7 place-items-center rounded-full bg-success-container text-success-text shadow-1">
                <Icon name="check" size={18} />
                <span className="sr-only">Watched</span>
              </span>
            )}
          </div>
          <div className="flex min-w-0 flex-col gap-1 pb-1">
            <h1
              data-testid="W-FILM-01.title"
              className="type-display-l text-text-primary [overflow-wrap:anywhere] tablet:text-[length:calc(var(--text-display-xl)*1.25)] laptop-compact:text-[length:calc(var(--text-display-xl)*1.67)] laptop-compact:leading-[0.92]"
            >
              {film.title}
            </h1>
            {film.directors.length > 0 && (
              <p className="type-body-l text-text-secondary">
                Directed by{' '}
                {film.directors.map((director, index) => (
                  <span key={director.id}>
                    {index > 0 && ', '}
                    <PersonLink
                      id={director.id}
                      testId={`W-FILM-01.director.${director.id}`}
                      className="inline-flex min-h-8 items-center text-accent-text underline underline-offset-2 [overflow-wrap:anywhere]"
                    >
                      {director.name}
                    </PersonLink>
                  </span>
                ))}
              </p>
            )}
            {release && (
              <p
                data-testid="W-FILM-01.release"
                className="inline-flex items-center gap-2 self-start rounded-full bg-surface-2 px-3 py-1 type-label-l text-text-primary"
              >
                <Icon name="event" size={18} className="text-accent-text" />
                {film.turkish_date
                  ? `Releases in Turkey on ${release.full}`
                  : `Releases on ${release.full} · Worldwide date`}
              </p>
            )}
          </div>
        </div>
      </div>

      <div className="mx-auto grid w-full max-w-300 grid-cols-1 gap-8 px-4 pt-6 tablet:px-8 laptop-compact:grid-cols-[minmax(0,1fr)_minmax(0,21rem)] laptop-compact:gap-x-10">
        <div className="flex min-w-0 flex-col gap-6 laptop-compact:col-start-1 laptop-compact:row-start-1">
          <FilmActions
            film={diaryFilm}
            member={member}
            state={state}
            unreleased={unreleased}
            onState={setState}
            onRated={reloadReviews}
            onSaved={() => {
              setStateAttempt((n) => n + 1);
              reloadReviews();
            }}
          />
          <dl
            data-testid="W-FILM-01.facts"
            aria-label="Film facts"
            className="grid grid-cols-2 gap-4 rounded-l bg-surface-1 p-4 laptop-compact:grid-cols-4"
          >
            <Fact term="Year" value={film.release_year ? String(film.release_year) : '—'} />
            <Fact
              term="Runtime"
              value={film.runtime_minutes ? formatRuntime(film.runtime_minutes) : '—'}
            />
            <Fact term="Genres" value={film.genres.join(', ') || '—'} />
            <Fact term="Original title" value={film.original_title} />
          </dl>
          {details ? (
            details.overview && (
              <p
                data-testid="W-FILM-01.overview"
                className="type-body-l text-text-secondary [overflow-wrap:anywhere]"
              >
                {details.overview}
              </p>
            )
          ) : (
            <div
              role="status"
              data-testid="W-FILM-01.details-unavailable"
              className="flex flex-col items-start gap-3 rounded-l border border-outline-subtle bg-surface-1 p-4"
            >
              <p className="type-body-m text-text-secondary">
                The overview, cast and where to watch can't be loaded right now.
              </p>
              <Button variant="secondary" size="s" icon="refresh" onClick={retry}>
                Try again
              </Button>
            </div>
          )}
        </div>

        <aside
          aria-label="Where to watch and ratings"
          className="flex min-w-0 flex-col gap-4 self-start laptop-compact:col-start-2 laptop-compact:row-span-2 laptop-compact:row-start-1"
        >
          {details && (
            <WhereToWatch platforms={details.platforms} country={country} member={member} />
          )}
          {rating && (
            <SolarisRating
              average={rating.average}
              count={rating.count}
              distribution={rating.distribution}
            />
          )}
          {member && state && <MyLogs state={state} member={member} />}
        </aside>

        <div className="flex min-w-0 flex-col gap-10 laptop-compact:col-start-1 laptop-compact:row-start-2">
          {details && film.directors.length + details.cast.length > 0 && (
            <Shelf title="Cast" testId="W-FILM-01.cast">
              {film.directors.map((director) => (
                <CastCard
                  key={`director-${director.id}`}
                  testId={`W-FILM-01.cast.director-${director.id}`}
                  // The details carry the directors' photos; the film card's directors do not.
                  person={{
                    ...director,
                    character: 'Director',
                    profile_path:
                      details.directors.find((person) => person.id === director.id)?.profile_path ??
                      null,
                  }}
                />
              ))}
              {details.cast.map((person) => (
                <CastCard key={person.id} person={person} />
              ))}
            </Shelf>
          )}
          <AlsoLiked filmId={filmId} />
          <Reviews
            filmId={filmId}
            title={film.title}
            member={member}
            version={reviewsVersion}
            onAverage={onAverage}
          />
          <Attribution testId="W-FILM-01.attribution" />
        </div>
      </div>
    </article>
  );
}

function Fact({ term, value }: { term: string; value: string }) {
  return (
    <div className="flex min-w-0 flex-col gap-1">
      <dt>
        <Eyebrow>{term}</Eyebrow>
      </dt>
      <dd className="type-label-l text-text-primary [overflow-wrap:anywhere]">{value}</dd>
    </div>
  );
}

/** A cast member: photo (or initials), name and character; the whole card opens the person. */
function CastCard({
  person,
  testId = `W-FILM-01.cast.${person.id}`,
}: {
  person: Schemas['CastMemberDto'];
  testId?: string;
}) {
  const photo = tmdbImage(person.profile_path, 'w185');
  return (
    <PersonLink
      id={person.id}
      testId={testId}
      className="group flex w-28 shrink-0 flex-col gap-2 rounded-poster"
    >
      <span className="block aspect-poster w-full overflow-hidden rounded-poster bg-surface-2 shadow-1">
        {photo ? (
          <img
            ref={fadeInImage}
            src={photo}
            alt=""
            loading="lazy"
            className="size-full object-cover"
          />
        ) : (
          <span className="grid size-full place-items-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_8px,var(--color-surface-1)_8px_16px)] type-display-s text-text-tertiary">
            {personInitials(person.name)}
          </span>
        )}
      </span>
      <span className="flex min-w-0 flex-col">
        <span className="line-clamp-2 type-label-l text-text-primary group-hover:underline [overflow-wrap:anywhere]">
          {person.name}
        </span>
        {person.character && (
          <span className="line-clamp-1 type-body-m text-text-tertiary">{person.character}</span>
        )}
      </span>
    </PersonLink>
  );
}

/** "People who liked this also liked" (FR-10.2): hidden while loading, when empty or failed. */
function AlsoLiked({ filmId }: { filmId: number }) {
  const [films] = useApi<Schemas['AlsoLikedFilms']>(
    `/api/recommendations/films/${filmId}/also-liked`,
  );
  if (films.status !== 'ok' || films.data.films.length === 0) return null;
  return (
    <Shelf title="People who liked this also liked" testId="W-FILM-01.also-liked">
      {films.data.films.map((film) => (
        <PosterCard
          key={film.id}
          film={{ ...film, year: film.release_year }}
          size="l"
          showTitle
          testId={`W-FILM-01.also-liked.${film.id}`}
        />
      ))}
    </Shelf>
  );
}

/** The page while the film loads: the header's shape and the side column's. */
function FilmSkeleton() {
  return (
    <div data-testid="W-FILM-01" aria-busy="true" className="flex flex-col gap-6 pb-12">
      <div className="h-56 bg-surface-1 tablet:h-80" />
      <div className="mx-auto flex w-full max-w-300 flex-col gap-4 px-4 tablet:px-8">
        <Skeleton className="h-10 w-2/3" />
        <Skeleton className="h-5 w-1/3" />
        <Skeleton shape="row" className="h-20" />
        <Skeleton className="w-full" />
        <Skeleton className="w-5/6" />
        <p className="sr-only" role="status">
          Loading film
        </p>
      </div>
    </div>
  );
}
