import type { CSSProperties } from 'react';
import { cx, fadeInImage, tmdbImage, type TmdbSize } from '../../design/index.ts';

/** The hues of the poster tiles, in the order of the frames (W-AUTH-01, W-AUTH-02 …). */
const HUES = [
  30, 200, 120, 300, 60, 170, 10, 350, 140, 250, 330, 50, 80, 230, 90, 280, 190, 15, 220, 100, 160,
  40, 310, 260, 70,
];

/** The posters of a column before it repeats. */
const ROWS = 5;

/** Seconds a column takes to move up by its own posters: 10 to 20 px a second, never in step. */
const SECONDS = [64, 84, 72, 92];

/**
 * One tile of the wall: a hue at the lightness and strength of the frames' posters, as
 * `avatarColour` does for people, under the light stripes of a poster without a picture.
 */
const tile = (hue: number) =>
  'repeating-linear-gradient(135deg, color-mix(in srgb, var(--color-text-primary) 6%, transparent) 0 2px, transparent 2px 9px), ' +
  `linear-gradient(165deg, oklch(0.64 0.13 ${hue}), oklch(0.36 0.09 ${(hue + 20) % 360}))`;

/**
 * The poster wall (W-AUTH-01, W-AUTH-02 …): tilted columns of film posters that drift up without
 * an end and run past every edge of their box, so only the page's own fade ends them. Each poster
 * fades in over its coloured tile. Still under reduced motion. Decorative, hidden from screen
 * readers. `className` places the grid and sets its columns, gap and strength (the gap also as
 * `--wall-gap`); the parent clips it. A column shows its posters `copies` times: one copy more
 * than it takes to fill the box.
 */
export function PosterWall({
  posters,
  columns,
  copies = 2,
  size = 'w185',
  className,
}: {
  posters: string[];
  columns: number;
  copies?: number;
  size?: TmdbSize;
  className: string;
}) {
  return (
    <div
      aria-hidden="true"
      className={cx('pointer-events-none absolute grid gap-(--wall-gap)', className)}
    >
      {Array.from({ length: columns }, (_, column) => (
        <div
          key={column}
          className="wall-drift"
          style={
            {
              '--wall-copies': copies,
              '--wall-time': `${SECONDS[column % SECONDS.length]}s`,
            } as CSSProperties
          }
        >
          {Array.from({ length: ROWS * copies }, (_, row) => {
            // From the fifth column on the films come again, two rows lower than beside them.
            const place = column * ROWS + ((row + 2 * Math.floor(column / 4)) % ROWS);
            const src =
              posters.length > 0 ? tmdbImage(posters[place % posters.length], size) : null;
            return (
              <div
                key={row}
                className="mb-(--wall-gap) aspect-poster overflow-hidden rounded-poster"
                style={{ background: tile(HUES[place % HUES.length]) }}
              >
                {src && (
                  <img
                    ref={fadeInImage}
                    src={src}
                    alt=""
                    decoding="async"
                    className="size-full object-cover"
                  />
                )}
              </div>
            );
          })}
        </div>
      ))}
    </div>
  );
}

/** The TMDB credit under the posters of the wall (NFR-28). */
export function PosterCredit({ testId, className }: { testId: string; className?: string }) {
  return (
    <p data-testid={testId} className={cx('type-body-m text-text-tertiary', className)}>
      This product uses the TMDB API but is not endorsed or certified by TMDB.
    </p>
  );
}
