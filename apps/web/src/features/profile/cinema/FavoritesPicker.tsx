import { type DragEvent, type KeyboardEvent, useLayoutEffect, useRef, useState } from 'react';
import { Button, Confirmation, cx, Dialog, Icon, TextField } from '../../../design/index.ts';
import { type FilmCard, filmCardOf, moved, sameFilms } from '../data.ts';
import { resultLine, useFilmSearch, useFocusAfter } from '../hooks.ts';
import { Thumb } from '../parts.tsx';

const ID = 'W-PROFILE-03';
export const FAVORITES = 4;

/** What is being dragged: a frame (`from` its place) or a search result (`from` null). */
interface Dragged {
  film: FilmCard;
  from: number | null;
}

/**
 * W-PROFILE-03 · the four favorites: four frames in one row, the film search beside them. A
 * result or a frame is dragged into a slot; from the keyboard a frame is selected, moved with
 * ← → and removed with Delete; the small buttons do the same by touch. A film added while the
 * four are full asks which frame to swap (`.all-four-full-replace`); with `replacing` the
 * chosen film goes straight into that frame. Closing with changes asks first. Done hands the
 * four back in order; the caller saves them (my cinema) or keeps them in the edit draft.
 */
export default function FavoritesPicker({
  initial,
  replacing = null,
  saving = false,
  error,
  onDone,
  onClose,
}: {
  initial: FilmCard[];
  replacing?: number | null;
  saving?: boolean;
  error?: string | null;
  onDone: (films: FilmCard[]) => void;
  onClose: () => void;
}) {
  const [films, setFilms] = useState(initial);
  const [query, setQuery] = useState('');
  const [target, setTarget] = useState(replacing);
  const [selected, setSelected] = useState<number | null>(null);
  const [swapping, setSwapping] = useState<FilmCard | null>(null);
  const [dragged, setDragged] = useState<Dragged | null>(null);
  const [over, setOver] = useState<number | null>(null);
  const [leaving, setLeaving] = useState(false);
  const [announcement, setAnnouncement] = useState('');
  const { results, searching } = useFilmSearch(query);
  const body = useRef<HTMLDivElement>(null);
  const search = useRef<(HTMLInputElement & HTMLTextAreaElement) | null>(null);
  const focusAfter = useFocusAfter();
  const full = films.length >= FAVORITES;
  const changed = !sameFilms(films, initial);

  // Drawn 900 px wide; C-DIALOG's widest size is 640 px.
  useLayoutEffect(() => {
    const dialog = body.current?.closest<HTMLElement>('[data-presentation="dialog"]');
    if (dialog) dialog.style.maxWidth = '900px';
  }, []);

  const frame = (index: number) =>
    body.current?.querySelector<HTMLElement>(`[data-frame="${index}"]`);

  function put(film: FilmCard, index: number) {
    const old = films[index];
    const next = [...films];
    next[old ? index : films.length] = film;
    setFilms(next);
    setQuery('');
    setTarget(null);
    setSwapping(null);
    setSelected(null);
    setAnnouncement(
      old
        ? `${film.title} replaced ${old.title} in frame ${index + 1}.`
        : `${film.title} added to frame ${next.length}.`,
    );
    focusAfter(() => search.current);
  }

  function add(film: FilmCard) {
    if (films.some((f) => f.id === film.id)) return;
    if (target !== null) return put(film, target);
    if (!full) return put(film, films.length);
    setSwapping(film);
    setSelected(null);
    // On a phone the question is above the search: the focus brings it into view (WPR-050).
    focusAfter(() => {
      const first = frame(0);
      first?.closest('[role="dialog"]')?.scrollTo?.({ top: 0 });
      return first;
    });
  }

  function move(index: number, step: number, keepSelected = false) {
    const next = moved(films, index, step);
    if (next === films) return;
    setFilms(next);
    setTarget(null);
    setSelected(keepSelected ? index + step : null);
    setAnnouncement(`${films[index].title} moved to frame ${index + step + 1} of ${films.length}.`);
    if (keepSelected) focusAfter(() => frame(index + step));
  }

  function remove(index: number) {
    setFilms(films.filter((_, i) => i !== index));
    setTarget(null);
    setSelected(null);
    setAnnouncement(`${films[index].title} removed.`);
    focusAfter(() =>
      films.length > 1 ? frame(Math.min(index, films.length - 2)) : search.current,
    );
  }

  function onFrameKey(event: KeyboardEvent, index: number) {
    if (selected !== index) return;
    if (event.key === 'ArrowLeft') move(index, -1, true);
    else if (event.key === 'ArrowRight') move(index, 1, true);
    else if (event.key === 'Delete' || event.key === 'Backspace') remove(index);
    else if (event.key === 'Escape') setSelected(null);
    else return;
    event.preventDefault();
    event.stopPropagation();
  }

  function drag(event: DragEvent, film: FilmCard, from: number | null) {
    event.dataTransfer.effectAllowed = 'move';
    // Firefox starts a drag only with data.
    event.dataTransfer.setData('text/plain', film.title);
    setDragged({ film, from });
    setSelected(null);
  }

  function drop(event: DragEvent, index: number) {
    event.preventDefault();
    setOver(null);
    setDragged(null);
    if (!dragged) return;
    if (dragged.from === null) put(dragged.film, index);
    else move(dragged.from, Math.min(index, films.length - 1) - dragged.from);
  }

  function keepFour() {
    setSwapping(null);
    focusAfter(() => search.current);
  }

  function close() {
    if (swapping) keepFour();
    else if (changed) setLeaving(true);
    else onClose();
  }

  const picked = selected === null ? undefined : films[selected];
  const replaced = target === null ? undefined : films[target];
  return (
    <>
      <Dialog
        title={swapping ? 'Replace which one?' : 'Your four favorites'}
        description={
          swapping
            ? `Your four are full. Pick a frame to swap for ${swapping.title}.`
            : replaced && `Pick a film to swap for ${replaced.title}.`
        }
        size="l"
        testId={ID}
        initialFocus={search}
        onClose={close}
        actionsInRow
        actions={
          <>
            <Button variant="secondary" testId={`${ID}.cancel`} onClick={close}>
              Cancel
            </Button>
            {!swapping && (
              <Button
                variant="primary"
                testId={`${ID}.save`}
                loading={saving}
                loadingLabel="Saving"
                onClick={() => onDone(films)}
              >
                Done
              </Button>
            )}
          </>
        }
      >
        <div ref={body} className="flex flex-col gap-5 tablet:flex-row">
          <section aria-label="Your frames" className="flex min-w-0 flex-1 flex-col gap-3">
            <ol className="grid grid-cols-4 gap-2 tablet:gap-3">
              {Array.from({ length: FAVORITES }, (_, index) => {
                const film = films[index];
                const marked = selected === index || target === index;
                return (
                  <li
                    key={film?.id ?? `empty-${index}`}
                    className="flex min-w-0 flex-col items-center gap-1"
                    onDragOver={(event) => {
                      if (!dragged) return;
                      event.preventDefault();
                      setOver(index);
                    }}
                    onDragLeave={() => setOver((now) => (now === index ? null : now))}
                    onDrop={(event) => drop(event, index)}
                  >
                    <div className="relative w-full">
                      {film ? (
                        <button
                          type="button"
                          data-frame={index}
                          draggable={!swapping}
                          aria-label={
                            swapping
                              ? `Replace ${film.title} with ${swapping.title}`
                              : `Slot ${index + 1}, ${film.title}`
                          }
                          aria-pressed={swapping ? undefined : selected === index}
                          onClick={() =>
                            swapping
                              ? put(swapping, index)
                              : setSelected(selected === index ? null : index)
                          }
                          onKeyDown={(event) => onFrameKey(event, index)}
                          onBlur={() => setSelected((now) => (now === index ? null : now))}
                          onDragStart={(event) => drag(event, film, index)}
                          onDragEnd={() => setDragged(null)}
                          className={cx(
                            'relative block w-full rounded-xs outline-offset-3',
                            swapping
                              ? 'outline-2 outline-warning-text outline-dashed'
                              : 'cursor-grab',
                            (marked || over === index) && 'outline-2 outline-accent-text',
                          )}
                        >
                          <Thumb film={film} className="w-full" />
                          {!film.poster_path && (
                            <span className="absolute inset-x-1 bottom-1 line-clamp-3 text-left type-label-m text-text-secondary [overflow-wrap:anywhere] tablet:inset-x-2 tablet:bottom-2">
                              {film.title}
                            </span>
                          )}
                        </button>
                      ) : (
                        <span
                          className={cx(
                            'grid aspect-poster w-full place-items-center rounded-xs border-2 border-dashed text-text-secondary',
                            over === index
                              ? 'border-accent-text bg-accent-container'
                              : 'border-outline-strong',
                          )}
                        >
                          <Icon name={over === index ? 'download' : 'add'} size={24} />
                          <span className="sr-only">Slot {index + 1}, empty</span>
                        </span>
                      )}
                      {film && !swapping && (
                        <button
                          type="button"
                          aria-label={`Remove favorite: ${film.title}`}
                          onClick={() => remove(index)}
                          className="absolute top-1 right-1 grid size-7 place-items-center rounded-full bg-surface-0/85 text-text-primary hover:bg-surface-0 tablet:size-9"
                        >
                          <Icon name="close" size={18} />
                        </button>
                      )}
                    </div>
                    <span
                      className={cx(
                        'flex w-full flex-wrap items-center justify-center',
                        film && !swapping && 'tablet:justify-between',
                      )}
                    >
                      <span
                        className={cx(
                          'w-full text-center type-mono-s tablet:order-2 tablet:w-auto',
                          marked ? 'text-accent-text' : 'text-text-tertiary',
                        )}
                      >
                        NO. {index + 1}
                      </span>
                      {film && !swapping && (
                        <>
                          <MoveButton
                            icon="chevron_left"
                            label={`Move left: ${film.title}`}
                            className="tablet:order-1"
                            disabled={index === 0}
                            onClick={() => move(index, -1)}
                          />
                          <MoveButton
                            icon="chevron_right"
                            label={`Move right: ${film.title}`}
                            className="tablet:order-3"
                            disabled={index === films.length - 1}
                            onClick={() => move(index, 1)}
                          />
                        </>
                      )}
                    </span>
                  </li>
                );
              })}
            </ol>
            {picked && selected !== null && (
              <p
                role="status"
                className="flex gap-1.5 rounded-m bg-surface-1 px-3 py-2.5 type-body-m text-text-secondary"
              >
                <Icon name="keyboard" size={18} className="shrink-0" />
                {picked.title} selected in slot {selected + 1}. Use ← → to move it, Delete to
                remove, Esc to cancel.
              </p>
            )}
            <p aria-live="polite" className="sr-only">
              {announcement}
            </p>
          </section>
          <section
            aria-label="Find films"
            className="flex min-w-0 flex-col gap-2 tablet:min-h-80 tablet:w-75"
          >
            <TextField
              label="Search films"
              hideLabel
              icon="search"
              placeholder="Search films"
              value={query}
              onChange={setQuery}
              testId={`${ID}.search`}
              inputRef={search}
            />
            {searching && <p className="type-body-m text-text-secondary">Searching…</p>}
            {results === 'failed' && (
              <p role="alert" className="type-body-m text-danger-text">
                Couldn’t search right now. Try again.
              </p>
            )}
            {Array.isArray(results) && results.length === 0 && (
              <p className="type-body-m text-text-secondary">No films match “{query.trim()}”.</p>
            )}
            {Array.isArray(results) && results.length > 0 && (
              <ul className="flex flex-col tablet:max-h-80 tablet:overflow-y-auto">
                {results.map((result) => {
                  const chosen = films.some((f) => f.id === result.id);
                  const card = filmCardOf(result);
                  const swaps = target !== null || full;
                  return (
                    <li
                      key={result.id}
                      draggable={!chosen && !swapping}
                      onDragStart={(event) => drag(event, card, null)}
                      onDragEnd={() => setDragged(null)}
                      className={cx(
                        'flex min-h-16 items-center gap-2.5 rounded-m px-1.5 py-1',
                        !chosen && !swapping && 'cursor-grab',
                        dragged?.film.id === result.id && 'bg-surface-2 opacity-50',
                      )}
                    >
                      <Thumb film={card} className="w-9" />
                      <span className="flex min-w-0 flex-1 flex-col">
                        <span className="line-clamp-2 type-title-m [overflow-wrap:anywhere]">
                          {result.title}
                        </span>
                        <span className="truncate type-label-m font-regular text-text-tertiary">
                          {resultLine(result)}
                        </span>
                      </span>
                      <Button
                        size="s"
                        variant={chosen ? 'ghost' : 'secondary'}
                        className="h-9 px-2.5 type-label-m"
                        testId={`${ID}.result-${result.id}`}
                        disabled={chosen}
                        aria-label={`${chosen ? 'In your four' : swaps ? 'Replace a frame with' : 'Add'}: ${result.title}`}
                        onClick={() => add(card)}
                      >
                        {chosen ? 'In your four' : swaps ? 'Replace…' : 'Add'}
                      </Button>
                    </li>
                  );
                })}
              </ul>
            )}
            {error && (
              <p role="alert" className="type-body-m text-danger-text">
                {error}
              </p>
            )}
          </section>
        </div>
      </Dialog>
      {leaving && (
        <Confirmation
          title="Leave without saving?"
          text="Your changes to the lobby will be lost."
          cancelLabel="Keep editing"
          confirmLabel="Leave"
          destructive
          testId={`${ID}.leave-dialog`}
          cancelTestId={`${ID}.leave-dialog.cancel`}
          confirm={{ testId: `${ID}.leave-dialog.confirm` }}
          onCancel={() => setLeaving(false)}
          onConfirm={onClose}
        />
      )}
    </>
  );
}

function MoveButton({
  icon,
  label,
  disabled,
  className,
  onClick,
}: {
  icon: string;
  label: string;
  disabled: boolean;
  className: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      disabled={disabled}
      onClick={onClick}
      className={cx(
        'grid size-8 place-items-center rounded-full text-text-secondary hover:bg-surface-2 hover:text-text-primary disabled:opacity-40',
        className,
      )}
    >
      <Icon name={icon} size={20} />
    </button>
  );
}
