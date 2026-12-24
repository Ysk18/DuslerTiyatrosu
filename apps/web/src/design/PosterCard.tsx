import { posterLabel } from './labels.ts';
import type { ReactNode } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { type TmdbSize, tmdbImage } from './images.ts';
import { FilmLink } from './links.tsx';
import { fadeInImage } from './motion.ts';
import { Skeleton } from './Skeleton.tsx';

export interface PosterFilm {
  id: number;
  title: string;
  year?: number | null;
  poster_path?: string | null;
}

export type PosterSize = 's' | 'm' | 'l' | 'grid';

const SIZES: Record<PosterSize, { width: string; image: TmdbSize }> = {
  s: { width: 'w-poster-s', image: 'w154' },
  m: { width: 'w-poster-m', image: 'w185' },
  l: { width: 'w-poster-l', image: 'w342' },
  grid: { width: 'w-full', image: 'w342' },
};

/**
 * C-POSTER-CARD: a film poster, always 2:3 and always a link to the film page. Sizes S 72, M 104,
 * L 140 px wide, or `grid` (fills its column). Watched shows a check badge, my rating shows stars
 * on the poster scrim; without a poster a striped placeholder carries the title. `quickActions`
 * appear over it on hover and keyboard focus (web).
 */
export function PosterCard({
  film,
  size = 'm',
  watched = false,
  myRating,
  predicted,
  showTitle = false,
  quickActions,
  testId,
}: {
  film: PosterFilm;
  size?: PosterSize;
  watched?: boolean;
  myRating?: number | null;
  /** My predicted rating (For you, W-HOME-01): "FOR YOU 4.6★" on the poster's scrim. */
  predicted?: number | null;
  /** The title (and year) under the poster. */
  showTitle?: boolean;
  quickActions?: ReactNode;
  testId?: string;
}) {
  const look = SIZES[size];
  const src = tmdbImage(film.poster_path, look.image);
  return (
    <div className={cx('group relative flex shrink-0 flex-col gap-2', look.width)}>
      <FilmLink
        id={film.id}
        testId={testId}
        aria-label={posterLabel(film, watched, myRating, predicted)}
        className="flex flex-col gap-2 rounded-poster"
      >
        <span className="relative block aspect-poster w-full overflow-hidden rounded-poster bg-surface-2 shadow-1 transition-transform duration-fast ease-standard group-hover:-translate-y-0.5">
          {src ? (
            <img
              ref={fadeInImage}
              src={src}
              alt=""
              loading="lazy"
              decoding="async"
              className="size-full object-cover"
            />
          ) : (
            <span
              className={cx(
                'flex size-full bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_8px,var(--color-surface-1)_8px_16px)] p-2',
                // The rating sits at the bottom: the title moves up out of its way.
                myRating || predicted ? 'items-start' : 'items-end',
              )}
            >
              {!showTitle && (
                <span
                  lang="en"
                  className="line-clamp-4 type-label-m break-words hyphens-auto text-text-secondary"
                >
                  {film.title}
                </span>
              )}
            </span>
          )}
          {watched && (
            <span className="absolute top-1.5 right-1.5 grid size-6 place-items-center rounded-full bg-success-container text-success-text shadow-1">
              <Icon name="check" size={16} />
            </span>
          )}
          {myRating ? (
            <span className="absolute inset-x-0 bottom-0 flex items-center gap-0.5 bg-(image:--gradient-scrim-poster) px-2 pt-6 pb-1.5 type-mono-s text-text-primary">
              <Icon name="star" filled size={14} className="text-accent-text" />
              {myRating}
            </span>
          ) : predicted ? (
            <span className="absolute inset-x-0 bottom-0 flex items-center gap-1 bg-(image:--gradient-scrim-poster) px-2 pt-6 pb-1.5 type-mono-s text-text-primary uppercase">
              For you {predicted.toFixed(1)}
              <Icon name="star" filled size={12} className="text-accent-text" />
            </span>
          ) : null}
        </span>
        {showTitle && (
          <span className="flex min-w-0 flex-col">
            <span
              data-part="title"
              className="line-clamp-2 type-label-l break-words text-text-primary"
            >
              {film.title}
            </span>
            {film.year && <span className="type-body-m text-text-tertiary">{film.year}</span>}
          </span>
        )}
      </FilmLink>
      {quickActions && (
        <div className="absolute inset-x-1.5 top-1.5 flex justify-end gap-1 opacity-0 transition-opacity duration-fast group-focus-within:opacity-100 group-hover:opacity-100">
          {quickActions}
        </div>
      )}
    </div>
  );
}

/** A poster's place while the films load. */
export function PosterSkeleton({ size = 'm' }: { size?: PosterSize }) {
  return (
    <span className={cx('block shrink-0', SIZES[size].width)}>
      <Skeleton shape="poster" />
    </span>
  );
}
