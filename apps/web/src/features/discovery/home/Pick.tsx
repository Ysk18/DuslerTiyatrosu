import type { Schemas } from '@solaris/api-types';
import { paths } from '../../../app/paths.ts';
import { ButtonLink, Skeleton, tmdbImage } from '../../../design/index.ts';
import { fadeInImage } from '../../../design/motion.ts';
import type { FilmStates } from '../../profile/filmStates.ts';
import { useApi } from '../data.ts';
import { WatchlistButton } from '../film/QuickActions.tsx';

type Film = Schemas['RecommendedFilms']['films'][number];

const BOX =
  'relative isolate flex min-h-62 flex-col justify-end overflow-hidden rounded-l bg-surface-1 tablet:min-h-85';

/** The place of the pick while For you is read, so the page does not jump. */
export function PickSkeleton() {
  return (
    <div aria-hidden="true">
      <Skeleton shape="line" className="h-62 rounded-l tablet:h-85" />
    </div>
  );
}

/**
 * W-HOME-01.pick: "Today's pick for you", one film of For you over its picture, with its page
 * and my watchlist. `personal`: the list is mine; on the popular films of a new taste it says
 * "Today's pick" only. The picture, the director and the runtime come from the film page's
 * answer; until then, and without them, the poster stands behind the title.
 */
export function Pick({
  film,
  personal,
  member,
  states,
}: {
  film: Film;
  personal: boolean;
  member: string;
  states: FilmStates;
}) {
  const [page] = useApi<Schemas['FilmPageDto']>(`/api/films/${film.id}`);
  const info = page.status === 'ok' ? page.data.film : null;
  const details = page.status === 'ok' ? page.data.details : null;
  const backdrop = tmdbImage(details?.backdrop_path, 'w1280');
  const poster = page.status === 'loading' ? null : tmdbImage(film.poster_path, 'w500');
  const facts = [
    film.release_year,
    info?.directors.map((director) => director.name).join(', '),
    info?.runtime_minutes ? `${info.runtime_minutes} min` : null,
  ].filter(Boolean);
  return (
    <section aria-labelledby="home-pick" data-testid="W-HOME-01.pick" className={BOX}>
      {(backdrop ?? poster) && (
        <img
          key={backdrop ?? poster}
          ref={fadeInImage}
          src={backdrop ?? poster ?? undefined}
          alt=""
          className="absolute inset-0 -z-10 size-full object-cover object-[50%_25%]"
        />
      )}
      {/*
       * The words stay readable over any picture: on a phone the shade is as high as they are and
       * fades out above them; from 600 px it comes from the left and the bottom.
       */}
      <span
        aria-hidden="true"
        className="absolute inset-x-0 bottom-0 -z-10 hidden h-3/5 bg-linear-to-t from-surface-0/80 to-transparent tablet:block"
      />
      <span
        aria-hidden="true"
        className="absolute inset-0 -z-10 hidden bg-linear-to-r from-surface-0/95 via-surface-0/65 via-45% to-transparent to-75% tablet:block"
      />
      <div className="flex w-full flex-col items-start gap-2 bg-linear-to-t from-surface-0 via-surface-0/75 via-[calc(100%-4rem)] to-transparent px-5 pt-16 pb-5 tablet:max-w-3/4 tablet:bg-none tablet:px-8 tablet:pb-7">
        <p className="type-mono-s text-warning-text uppercase">
          {personal ? "Today's pick for you" : "Today's pick"}
        </p>
        <h2
          id="home-pick"
          className="line-clamp-2 type-display-l text-text-primary [overflow-wrap:anywhere] laptop-compact:type-display-xl"
        >
          {film.title}
        </h2>
        <p className="line-clamp-1 type-body-m text-text-secondary">{facts.join(' · ')}</p>
        <div className="mt-1 flex flex-wrap gap-2.5">
          <ButtonLink to={paths.film(film.id)} variant="primary" testId="W-HOME-01.pick.film">
            See film
          </ButtonLink>
          <WatchlistButton
            film={{ ...film, year: film.release_year }}
            member={member}
            state={states.get(film.id)}
            onChange={(change) => states.set(film.id, change)}
            testId="W-HOME-01.pick.watchlist"
          />
        </div>
      </div>
    </section>
  );
}
