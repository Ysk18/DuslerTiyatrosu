import { motion } from 'motion/react';
import type { ReactNode } from 'react';
import { Button, cx, FilmLink, Icon, tmdbImage } from '../../../design/index.ts';
import { useEntering } from '../hooks.ts';
import type { FilmCard } from '../data.ts';
import { FAVORITES } from './FavoritesPicker.tsx';

/** The bulbs along a frame's top edge. */
function Bulbs({ lit }: { lit: boolean }) {
  return (
    <span aria-hidden="true" className="flex justify-between px-2 py-1.5">
      {Array.from({ length: 7 }, (_, index) => (
        <span
          key={index}
          className={cx('size-1.5 rounded-full', lit ? 'bg-warning-text' : 'bg-outline-strong')}
        />
      ))}
    </span>
  );
}

function Poster({ film }: { film: FilmCard }) {
  const src = tmdbImage(film.poster_path, 'w342');
  return src ? (
    <img src={src} alt={film.title} className="size-full object-cover" />
  ) : (
    <span
      role="img"
      aria-label={film.title}
      className="flex size-full items-end bg-[repeating-linear-gradient(135deg,var(--color-surface-3)_0_10px,var(--color-surface-2)_10px_20px)] p-3 type-title-m text-text-secondary [overflow-wrap:anywhere]"
    >
      {film.title}
    </span>
  );
}

export interface FrameControls {
  onAdd?: (slot: number) => void;
  onMove?: (index: number, step: number) => void;
  onRemove?: (index: number) => void;
  onReplace?: (index: number) => void;
}

/**
 * "NOW SHOWING · FAVORITES": the four favorites as lit lobby frames with bulbs and a brass
 * plaque. Empty frames invite the owner to add one; in edit mode each frame has move, remove
 * and replace controls.
 */
export function Marquee({
  films,
  screen,
  owner,
  editing = false,
  controls = {},
  headerAction,
}: {
  films: FilmCard[];
  screen: string;
  owner: boolean;
  editing?: boolean;
  controls?: FrameControls;
  headerAction?: ReactNode;
}) {
  const play = useEntering();
  const slots = owner ? FAVORITES : Math.max(films.length, 0);
  return (
    <section
      aria-labelledby="favorites-heading"
      data-testid={`${screen}.favorites`}
      className="flex flex-col gap-4"
    >
      <div className="flex items-center gap-3">
        <h2 id="favorites-heading" className="type-mono-s text-warning-text uppercase">
          Now showing · Favorites
        </h2>
        <span aria-hidden="true" className="h-px flex-1 bg-outline-subtle" />
        {editing ? (
          <span className="hidden type-body-m text-text-secondary tablet:inline">
            Use the arrows to reorder
          </span>
        ) : (
          headerAction
        )}
      </div>
      {/* Phones show the four frames in one row; edit mode keeps two per row for its buttons. */}
      <ol
        className={cx(
          'grid tablet:grid-cols-4 tablet:gap-4 laptop:gap-7',
          editing ? 'grid-cols-2 gap-4' : 'grid-cols-4 gap-2',
        )}
      >
        {Array.from({ length: slots }, (_, index) => {
          const film = films[index];
          return (
            <motion.li
              key={film?.id ?? `empty-${index}`}
              initial={play ? { filter: 'brightness(0.35)' } : false}
              animate={{ filter: 'brightness(1)' }}
              transition={{ delay: 0.16 + index * 0.08, duration: 0.16, ease: [0.05, 0.7, 0.1, 1] }}
              className="flex min-w-0 flex-col items-center gap-1 tablet:gap-2"
            >
              <div
                className={cx(
                  'relative w-full rounded-s border bg-surface-1 p-1 pt-0 tablet:p-2 tablet:pt-0',
                  film
                    ? 'border-warning-text/40 shadow-[0_0_32px_var(--color-accent-container)]'
                    : 'border-outline-subtle',
                )}
              >
                <Bulbs lit={Boolean(film)} />
                <div className="relative aspect-poster overflow-hidden rounded-xs">
                  {film ? (
                    editing ? (
                      <Poster film={film} />
                    ) : (
                      <FilmLink
                        id={film.id}
                        className="block size-full transition-transform duration-fast hover:scale-102"
                      >
                        <Poster film={film} />
                      </FilmLink>
                    )
                  ) : owner ? (
                    <button
                      type="button"
                      data-testid={`${screen}.favorite-${index + 1}`}
                      onClick={() => controls.onAdd?.(index)}
                      className="flex size-full flex-col items-center justify-center gap-2 rounded-xs border border-dashed border-outline-strong bg-[repeating-linear-gradient(135deg,var(--color-surface-1)_0_8px,var(--color-surface-0)_8px_16px)] type-label-l text-text-secondary hover:text-text-primary"
                    >
                      <Icon name="add" size={28} />
                      <span className={editing ? undefined : 'sr-only tablet:not-sr-only'}>
                        Add a favorite
                      </span>
                    </button>
                  ) : null}
                  {film && editing && (
                    <>
                      <span className="absolute top-2 left-2 flex gap-1">
                        <Button
                          size="s"
                          variant="secondary"
                          icon="arrow_back"
                          label={`Move left: ${film.title}`}
                          disabled={index === 0}
                          onClick={() => controls.onMove?.(index, -1)}
                        />
                        <Button
                          size="s"
                          variant="secondary"
                          icon="arrow_forward"
                          label={`Move right: ${film.title}`}
                          disabled={index === films.length - 1}
                          onClick={() => controls.onMove?.(index, 1)}
                        />
                      </span>
                      <Button
                        size="s"
                        variant="secondary"
                        icon="close"
                        label={`Remove favorite: ${film.title}`}
                        className="absolute top-2 right-2"
                        onClick={() => controls.onRemove?.(index)}
                      />
                      <Button
                        size="s"
                        variant="secondary"
                        icon="swap_horiz"
                        className="absolute bottom-3 left-1/2 -translate-x-1/2 rounded-full"
                        aria-label={`Replace: ${film.title}`}
                        onClick={() => controls.onReplace?.(index)}
                      >
                        Replace
                      </Button>
                    </>
                  )}
                </div>
              </div>
              <span className="type-mono-s text-warning-text">NO. {index + 1}</span>
              <span
                className={cx(
                  'line-clamp-2 text-center text-text-primary [overflow-wrap:anywhere] tablet:type-title-m',
                  editing ? 'type-title-m' : 'type-label-m',
                )}
              >
                {film ? film.title : 'Empty frame'}
              </span>
            </motion.li>
          );
        })}
      </ol>
    </section>
  );
}
