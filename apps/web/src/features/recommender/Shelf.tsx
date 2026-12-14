import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useId, useRef } from 'react';
import { Link } from 'react-router';
import { Poster } from './parts.tsx';

/** A film on a shelf; "For you" films also carry the user's own predicted rating. */
export type ShelfFilm = Schemas['FilmCard'] & { predicted_rating?: number | null };

/**
 * A titled row of poster tiles with arrow buttons, as on W-HOME-01 (and the film page's
 * "also liked"). `chip` sits next to the title; `children` between the title and the row.
 * `linked` makes every tile a link to its film page (the film page's "also liked"), with the
 * test id `<testId>.<film id>`.
 */
export function Shelf({
  title,
  chip,
  films,
  testId,
  linked = false,
  children,
}: {
  title: string;
  /** The shelf's test id (`W-HOME-01.for-you`). */
  testId?: string;
  chip?: string;
  films: ShelfFilm[];
  linked?: boolean;
  children?: ReactNode;
}) {
  const titleId = useId();
  const row = useRef<HTMLUListElement>(null);

  const scroll = (direction: 1 | -1) => {
    const list = row.current;
    if (!list) return;
    const reduce = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    // Most of a screen at a time, so the next films come into view.
    const step = Math.max(list.clientWidth * 0.8, 300);
    list.scrollBy({ left: direction * step, behavior: reduce ? 'auto' : 'smooth' });
  };

  return (
    <section aria-labelledby={titleId} data-testid={testId} className="flex w-full flex-col gap-3">
      <div className="flex items-center gap-3">
        <h2 id={titleId} className="text-3xl font-extrabold tracking-tight uppercase">
          {title}
        </h2>
        {chip && (
          <span className="rounded-full border border-neutral-600 px-2.5 py-0.5 font-mono text-[11px] tracking-wider text-neutral-300 uppercase">
            {chip}
          </span>
        )}
        <div className="ml-auto flex gap-2">
          <ArrowButton label={`Previous films in ${title}`} onClick={() => scroll(-1)}>
            ‹
          </ArrowButton>
          <ArrowButton label={`Next films in ${title}`} onClick={() => scroll(1)}>
            ›
          </ArrowButton>
        </div>
      </div>
      {children}
      <ul ref={row} className="flex gap-3 overflow-x-auto pb-2">
        {films.map((film) => (
          <li key={film.id} className="w-36 shrink-0">
            {linked ? (
              <Link
                to={`/film/${film.id}`}
                data-testid={testId ? `${testId}.${film.id}` : undefined}
                className="group flex flex-col gap-1 rounded focus-visible:outline-2 focus-visible:outline-rose-500"
              >
                <Tile film={film} />
              </Link>
            ) : (
              <div className="flex flex-col gap-1">
                <Tile film={film} />
              </div>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}

/** A film's poster and title; the poster's text names the film, so the title is not read twice. */
function Tile({ film }: { film: ShelfFilm }) {
  return (
    <>
      <div className="relative group-hover:opacity-80">
        <Poster film={film} width="w-36" />
        {film.predicted_rating != null && <Prediction rating={film.predicted_rating} />}
      </div>
      <span className="truncate text-sm font-semibold group-hover:underline" aria-hidden="true">
        {film.title}
      </span>
    </>
  );
}

function ArrowButton({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className="flex size-10 items-center justify-center rounded-full bg-neutral-800 text-2xl leading-none text-neutral-100 hover:bg-neutral-700 focus-visible:outline-2 focus-visible:outline-rose-500"
    >
      <span aria-hidden="true">{children}</span>
    </button>
  );
}

/** "FOR YOU 4.6★" over the poster's bottom edge; a screen reader hears it in words. */
function Prediction({ rating }: { rating: number }) {
  const value = rating.toFixed(1);
  return (
    <>
      <span
        aria-hidden="true"
        className="absolute inset-x-0 bottom-0 rounded-b bg-gradient-to-t from-black/90 to-transparent px-1.5 pt-4 pb-1 font-mono text-[10px] font-semibold tracking-wider text-white uppercase"
      >
        For you {value}★
      </span>
      <span className="sr-only">Your predicted rating: {value} stars</span>
    </>
  );
}
