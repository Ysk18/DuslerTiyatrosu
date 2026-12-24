import { motion } from 'motion/react';
import { type KeyboardEvent, type ReactNode, useRef, useState } from 'react';
import { cx, fadeInImage, FilmLink, Icon, Menu, tmdbImage } from '../../../design/index.ts';
import { useEntering, useFocusAfter } from '../hooks.ts';
import type { FilmCard } from '../data.ts';
import { FAVORITES } from './FavoritesPicker.tsx';

/** The bulbs along a frame's top edge. */
function Bulbs({ lit }: { lit: boolean }) {
  return (
    <span aria-hidden="true" className="flex justify-between px-2 py-1.5">
      {Array.from({ length: 7 }, (_, index) => (
        <span
          key={index}
          className={cx(
            'size-1 rounded-full tablet:size-1.5',
            lit ? 'bg-warning-text' : 'bg-outline-strong',
          )}
        />
      ))}
    </span>
  );
}

function Poster({ film, editing = false }: { film: FilmCard; editing?: boolean }) {
  const src = tmdbImage(film.poster_path, 'w342');
  return src ? (
    <img ref={fadeInImage} src={src} alt={film.title} className="size-full object-cover" />
  ) : (
    <span
      role="img"
      aria-label={film.title}
      className={cx(
        'flex size-full bg-[repeating-linear-gradient(135deg,var(--color-surface-3)_0_10px,var(--color-surface-2)_10px_20px)] type-title-m text-text-secondary [overflow-wrap:anywhere]',
        // Between the edit controls, not under Replace (WPR-036).
        editing ? 'items-center overflow-hidden px-2 py-12' : 'items-end p-3',
      )}
    >
      {/* A phone's frame is too narrow for title and controls: its plaque names it. */}
      <span className={editing ? 'hidden tablet:block' : undefined}>{film.title}</span>
    </span>
  );
}

/** The round handle and × at a frame's upper corners in edit mode. */
const CONTROL =
  'absolute top-4 size-8 rounded-full bg-surface-0/85 text-text-primary hover:bg-surface-0 tablet:top-6 tablet:size-9';

export interface FrameControls {
  onAdd?: (slot: number) => void;
  onMove?: (index: number, step: number) => void;
  onRemove?: (index: number) => void;
  onReplace?: (index: number) => void;
}

/**
 * "NOW SHOWING · FAVORITES": the four favorites as lit lobby frames with bulbs and a brass
 * plaque. Empty frames invite the owner to add one. In edit mode a frame is dragged to its new
 * place, or selected and moved with ← → (Delete removes it); the handle's menu does the same by
 * touch.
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
  const [selected, setSelected] = useState<number | null>(null);
  const [dragged, setDragged] = useState<number | null>(null);
  const [over, setOver] = useState<number | null>(null);
  const [announcement, setAnnouncement] = useState('');
  const row = useRef<HTMLOListElement>(null);
  const focusAfter = useFocusAfter();
  const frame = (index: number) =>
    row.current?.querySelector<HTMLElement>(`[data-frame="${index}"]`);

  function move(index: number, step: number) {
    const to = index + step;
    if (step === 0 || to < 0 || to >= films.length) return;
    controls.onMove?.(index, step);
    setSelected(to);
    setAnnouncement(`${films[index].title} moved to frame ${to + 1} of ${films.length}.`);
    focusAfter(() => frame(to));
  }

  function remove(index: number) {
    controls.onRemove?.(index);
    setSelected(null);
    setAnnouncement(`${films[index].title} removed.`);
    focusAfter(() => frame(Math.min(index, films.length - 1)));
  }

  function onFrameKey(event: KeyboardEvent, index: number) {
    if (selected !== index) return;
    if (event.key === 'ArrowLeft') move(index, -1);
    else if (event.key === 'ArrowRight') move(index, 1);
    else if (event.key === 'Delete' || event.key === 'Backspace') remove(index);
    else if (event.key === 'Escape') setSelected(null);
    else return;
    event.preventDefault();
  }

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
          <span className="type-label-m font-regular text-text-secondary">
            Drag to reorder · or select a frame and use ← →
          </span>
        ) : (
          headerAction
        )}
      </div>
      <p aria-live="polite" className="sr-only">
        {announcement}
      </p>
      <ol ref={row} className="grid grid-cols-4 gap-2 tablet:gap-4 laptop:gap-7">
        {Array.from({ length: slots }, (_, index) => {
          const film = films[index];
          return (
            <motion.li
              key={film?.id ?? `empty-${index}`}
              initial={play && !editing ? { filter: 'brightness(0.35)' } : false}
              animate={{ filter: 'brightness(1)' }}
              transition={{ delay: 0.16 + index * 0.08, duration: 0.16, ease: [0.05, 0.7, 0.1, 1] }}
              className="flex min-w-0 flex-col items-center gap-1 tablet:gap-2"
              onDragOver={(event) => {
                if (dragged === null || !film) return;
                event.preventDefault();
                setOver(index);
              }}
              onDragLeave={() => setOver((now) => (now === index ? null : now))}
              onDrop={(event) => {
                event.preventDefault();
                setOver(null);
                setDragged(null);
                if (dragged !== null && film) move(dragged, index - dragged);
              }}
            >
              <div
                className={cx(
                  'relative w-full rounded-s border bg-surface-1 p-1 pt-0 tablet:p-2 tablet:pt-0',
                  film
                    ? 'border-warning-text/40 shadow-[0_0_32px_var(--color-accent-container)]'
                    : 'border-outline-subtle',
                  editing &&
                    film &&
                    (selected === index || (over === index && dragged !== index)) &&
                    'outline-2 outline-offset-4 outline-accent-text',
                  dragged === index && 'opacity-50',
                )}
              >
                <Bulbs lit={Boolean(film)} />
                <div className="relative aspect-poster overflow-hidden rounded-xs">
                  {film ? (
                    editing ? (
                      <button
                        type="button"
                        data-frame={index}
                        draggable
                        aria-label={`Slot ${index + 1}, ${film.title}`}
                        aria-pressed={selected === index}
                        onClick={() => setSelected(selected === index ? null : index)}
                        onKeyDown={(event) => onFrameKey(event, index)}
                        onBlur={() => setSelected((now) => (now === index ? null : now))}
                        onDragStart={(event) => {
                          event.dataTransfer.setData('text/plain', film.title);
                          event.dataTransfer.effectAllowed = 'move';
                          setSelected(null);
                          setDragged(index);
                        }}
                        onDragEnd={() => setDragged(null)}
                        className="block size-full cursor-grab text-left"
                      >
                        <Poster film={film} editing />
                      </button>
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
                      data-frame={index}
                      onClick={() => controls.onAdd?.(index)}
                      className="flex size-full flex-col items-center justify-center gap-2 rounded-xs border border-dashed border-outline-strong bg-[repeating-linear-gradient(135deg,var(--color-surface-1)_0_8px,var(--color-surface-0)_8px_16px)] type-label-l text-text-secondary hover:text-text-primary"
                    >
                      <Icon name="add" size={28} />
                      <span className="sr-only tablet:not-sr-only">Add a favorite</span>
                    </button>
                  ) : null}
                </div>
                {film && editing && (
                  <>
                    {films.length > 1 && (
                      <span
                        className={cx(CONTROL, 'left-0 laptop-compact:left-1.5')}
                        title="Drag to reorder"
                      >
                        <Menu
                          label={`Reorder: ${film.title}`}
                          entries={[
                            ...(index > 0
                              ? [
                                  {
                                    kind: 'button' as const,
                                    label: 'Move left',
                                    icon: 'arrow_back',
                                    onSelect: () => move(index, -1),
                                  },
                                ]
                              : []),
                            ...(index < films.length - 1
                              ? [
                                  {
                                    kind: 'button' as const,
                                    label: 'Move right',
                                    icon: 'arrow_forward',
                                    onSelect: () => move(index, 1),
                                  },
                                ]
                              : []),
                          ]}
                          buttonClassName="grid size-8 cursor-grab place-items-center rounded-full tablet:size-9"
                          button={<Icon name="drag_indicator" size={20} />}
                        />
                      </span>
                    )}
                    <button
                      type="button"
                      aria-label={`Remove favorite: ${film.title}`}
                      onClick={() => remove(index)}
                      className={cx(
                        CONTROL,
                        'right-0 grid place-items-center laptop-compact:right-1.5',
                      )}
                    >
                      <Icon name="close" size={20} />
                    </button>
                    <button
                      type="button"
                      aria-label={`Replace: ${film.title}`}
                      onClick={() => controls.onReplace?.(index)}
                      className="absolute bottom-3 left-1/2 flex h-9 -translate-x-1/2 items-center gap-1 rounded-full border border-outline-strong bg-surface-0/90 px-2 type-label-m whitespace-nowrap text-text-primary hover:bg-surface-0 tablet:px-3"
                    >
                      <Icon name="swap_horiz" size={16} className="hidden tablet:inline-block" />
                      Replace
                    </button>
                  </>
                )}
              </div>
              <span className="type-mono-s text-warning-text">NO. {index + 1}</span>
              <span className="line-clamp-2 text-center type-label-m text-text-primary [overflow-wrap:anywhere] tablet:type-title-m">
                {film ? film.title : 'Empty frame'}
              </span>
            </motion.li>
          );
        })}
      </ol>
    </section>
  );
}
