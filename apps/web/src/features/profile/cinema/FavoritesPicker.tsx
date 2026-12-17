import { useState } from 'react';
import { Button, cx, Dialog, Icon, TextField } from '../../../design/index.ts';
import { type FilmCard, filmCardOf, moved } from '../data.ts';
import { resultLine, useFilmSearch } from '../hooks.ts';
import { Thumb } from '../parts.tsx';

const ID = 'W-PROFILE-03';
export const FAVORITES = 4;

/**
 * W-PROFILE-03 · the four favorites: the frames on the left (move with the arrow buttons,
 * remove with ×), the film search on the right. A film added while the four are full asks
 * which frame to swap (`.all-four-full-replace`). Done hands the four back in order; the
 * caller saves them (my cinema) or keeps them in the lobby's edit draft.
 */
export default function FavoritesPicker({
  initial,
  saving = false,
  error,
  onDone,
  onClose,
}: {
  initial: FilmCard[];
  saving?: boolean;
  error?: string | null;
  onDone: (films: FilmCard[]) => void;
  onClose: () => void;
}) {
  const [films, setFilms] = useState(initial);
  const [query, setQuery] = useState('');
  const [swapping, setSwapping] = useState<FilmCard | null>(null);
  const [announcement, setAnnouncement] = useState('');
  const { results, searching } = useFilmSearch(query);
  const full = films.length >= FAVORITES;

  function add(film: FilmCard) {
    if (films.some((f) => f.id === film.id)) return;
    if (full) {
      setSwapping(film);
      return;
    }
    setFilms([...films, film]);
    setQuery('');
    setAnnouncement(`${film.title} added to frame ${films.length + 1}.`);
  }

  function move(index: number, step: number) {
    const next = moved(films, index, step);
    setFilms(next);
    setAnnouncement(`${films[index].title} moved to frame ${index + step + 1} of ${films.length}.`);
  }

  function replace(index: number) {
    if (!swapping) return;
    const next = [...films];
    const old = next[index];
    next[index] = swapping;
    setFilms(next);
    setSwapping(null);
    setQuery('');
    setAnnouncement(`${swapping.title} replaced ${old.title} in frame ${index + 1}.`);
  }

  return (
    <Dialog
      title="Your four favorites"
      description="They hang in your lobby, in this order."
      size="l"
      testId={ID}
      onClose={onClose}
      actions={
        <>
          <Button variant="secondary" testId={`${ID}.cancel`} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            testId={`${ID}.save`}
            loading={saving}
            loadingLabel="Saving"
            onClick={() => onDone(films)}
          >
            Done
          </Button>
        </>
      }
    >
      <div className="grid gap-5 tablet:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
        <section aria-label="Your frames" className="flex flex-col gap-3">
          {swapping && (
            <div role="status" className="flex flex-col gap-1 rounded-m bg-warning-container p-3">
              <span className="type-mono-s text-warning-text uppercase">Replace which one?</span>
              <span className="type-body-m text-text-primary [overflow-wrap:anywhere]">
                Your four are full. Pick a frame to swap for {swapping.title}.
              </span>
              <Button
                size="s"
                variant="ghost"
                className="self-start"
                onClick={() => setSwapping(null)}
              >
                Keep my four
              </Button>
            </div>
          )}
          <ol className="grid grid-cols-2 gap-3">
            {Array.from({ length: FAVORITES }, (_, index) => {
              const film = films[index];
              return (
                <li
                  key={film?.id ?? `empty-${index}`}
                  className={cx(
                    'flex flex-col gap-2 rounded-m border p-2',
                    film
                      ? 'border-outline-subtle bg-surface-2'
                      : 'border-dashed border-outline-strong',
                  )}
                >
                  <span className="type-mono-s text-text-tertiary">NO. {index + 1}</span>
                  {film ? (
                    swapping ? (
                      <button
                        type="button"
                        aria-label={`Replace ${film.title} with ${swapping.title}`}
                        onClick={() => replace(index)}
                        className="flex flex-col gap-2 rounded-s text-left outline-2 outline-offset-2 outline-warning-text hover:outline"
                      >
                        <Thumb film={film} className="w-full" />
                        <span className="type-label-m [overflow-wrap:anywhere]">{film.title}</span>
                      </button>
                    ) : (
                      <>
                        <Thumb film={film} className="w-full" />
                        <span className="line-clamp-2 type-label-m [overflow-wrap:anywhere]">
                          {film.title}
                        </span>
                        <span className="flex gap-1">
                          <Button
                            size="s"
                            variant="ghost"
                            icon="arrow_back"
                            label={`Move left: ${film.title}`}
                            disabled={index === 0}
                            onClick={() => move(index, -1)}
                          />
                          <Button
                            size="s"
                            variant="ghost"
                            icon="arrow_forward"
                            label={`Move right: ${film.title}`}
                            disabled={index === films.length - 1}
                            onClick={() => move(index, 1)}
                          />
                          <Button
                            size="s"
                            variant="ghost"
                            icon="close"
                            label={`Remove favorite: ${film.title}`}
                            className="ml-auto"
                            onClick={() => {
                              setFilms(films.filter((f) => f.id !== film.id));
                              setAnnouncement(`${film.title} removed.`);
                            }}
                          />
                        </span>
                      </>
                    )
                  ) : (
                    <span className="grid aspect-poster place-items-center rounded-s text-text-tertiary">
                      <Icon name="add" size={24} />
                      <span className="sr-only">Empty frame</span>
                    </span>
                  )}
                </li>
              );
            })}
          </ol>
          <p aria-live="polite" className="sr-only">
            {announcement}
          </p>
        </section>
        <section aria-label="Find films" className="flex min-w-0 flex-col gap-3">
          <TextField
            label="Search films"
            hideLabel
            icon="search"
            placeholder="Search films"
            value={query}
            onChange={setQuery}
            testId={`${ID}.search`}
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
            <ul className="flex flex-col gap-1">
              {results.map((result) => {
                const chosen = films.some((f) => f.id === result.id);
                const card = filmCardOf(result);
                return (
                  <li key={result.id} className="flex items-center gap-3 rounded-m p-1.5">
                    <Thumb film={card} className="w-10" />
                    <span className="flex min-w-0 flex-1 flex-col">
                      <span className="type-title-m [overflow-wrap:anywhere]">{result.title}</span>
                      <span className="type-body-m text-text-tertiary">{resultLine(result)}</span>
                    </span>
                    <Button
                      size="s"
                      variant={chosen ? 'ghost' : 'secondary'}
                      testId={`${ID}.result-${result.id}`}
                      disabled={chosen}
                      aria-label={`${chosen ? 'In your four' : full ? 'Replace a frame with' : 'Add'}: ${result.title}`}
                      onClick={() => add(card)}
                    >
                      {chosen ? 'In your four' : full ? 'Replace…' : 'Add'}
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
  );
}
