import type { Schemas } from '@solaris/api-types';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import PosterArt from '../../design/PosterArt.tsx';
import ScrollRow from '../../design/ScrollRow.tsx';
import { posterUrl } from './posters.ts';

/** A film on a shelf; "For you" films also carry the user's own predicted rating. */
export type ShelfFilm = Schemas['FilmCard'] & { predicted_rating?: number | null };

/**
 * A titled row of poster tiles with arrow buttons, as on W-HOME-01 and the film page's "also
 * liked". `chip` sits next to the title; `children` between the title and the row.
 * Every tile is a link to its film page, with the test id `<testId>.<film id>`. `heading` is the
 * title with a link in it (the liked film of "People who liked X also liked").
 */
export function Shelf({
  title,
  heading,
  headingClass,
  chip,
  films,
  testId,
  children,
}: {
  title: string;
  heading?: ReactNode;
  headingClass?: string;
  /** The shelf's test id (`W-HOME-01.for-you`). */
  testId?: string;
  chip?: string;
  films: ShelfFilm[];
  children?: ReactNode;
}) {
  return (
    <ScrollRow
      title={title}
      heading={heading}
      headingClass={headingClass}
      what="films"
      note={chip}
      intro={children}
      testId={testId}
      className="gap-2.5 lg:gap-3.5"
    >
      {films.map((film) => (
        <li key={film.id} className="w-[104px] shrink-0 lg:w-[140px]">
          <Link
            to={`/film/${film.id}`}
            data-testid={testId ? `${testId}.${film.id}` : undefined}
            className="group flex flex-col gap-1 rounded-poster focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
          >
            <Tile film={film} />
          </Link>
        </li>
      ))}
    </ScrollRow>
  );
}

/** A film's poster and title; the poster's text names the film, so the title is not read twice. */
function Tile({ film }: { film: ShelfFilm }) {
  return (
    <>
      <span className="relative block">
        <PosterArt
          src={posterUrl(film.poster_path)}
          title={film.title}
          alt={film.release_year ? `${film.title} (${film.release_year})` : film.title}
          className="w-full rounded-poster"
        />
        {film.predicted_rating != null && <Prediction rating={film.predicted_rating} />}
      </span>
      <span className="truncate text-[13px] font-semibold group-hover:underline" aria-hidden="true">
        {film.title}
      </span>
      {film.release_year != null && (
        <span className="text-xs text-tertiary" aria-hidden="true">
          {film.release_year}
        </span>
      )}
    </>
  );
}

/** "FOR YOU 4.6★" over the poster's bottom edge; a screen reader hears it in words. */
function Prediction({ rating }: { rating: number }) {
  const value = rating.toFixed(1);
  return (
    <>
      <span
        aria-hidden="true"
        className="absolute inset-x-0 bottom-0 rounded-b-poster bg-gradient-to-t from-surface-0/90 to-transparent px-1.5 pt-3.5 pb-1 font-mono text-[10px] font-semibold uppercase"
      >
        For you {value}★
      </span>
      <span className="sr-only">Your predicted rating: {value} stars</span>
    </>
  );
}
