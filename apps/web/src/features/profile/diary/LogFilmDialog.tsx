import type { Schemas } from '@solaris/api-types';
import { type KeyboardEvent, useEffect, useId, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { paths } from '../../../app/paths.ts';
import { Button, Confirmation, Dialog, Icon, TextField, useToast } from '../../../design/index.ts';
import {
  endpoints,
  type FilmCard,
  failureText,
  filmCardOf,
  rateLimitUntil,
  today,
} from '../data.ts';
import { resultLine, useFilmSearch, useFocusAfter } from '../hooks.ts';
import { useFilmStates, watchedLabel } from '../filmStates.ts';
import { Thumb } from '../parts.tsx';
import { Stars, Switch, WatchedDate } from './fields.tsx';

const ID = 'W-DIARY-01';

export interface Logged {
  id: string;
  film: FilmCard;
  watched_on: string;
  rating: number | null;
  rewatch: boolean;
}

const typing = (target: EventTarget) =>
  target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;

/**
 * W-DIARY-01 · log a film: pick the film (search, or given from a film page), the watch date
 * (today; no future dates), an optional rating and Rewatch; Save works with only the date.
 * Keys: 1–5 stars, Shift+N the half, 0 clears, D the date, R the review, Ctrl/⌘+Enter saves.
 * "Add a review" saves the log, then opens the review editor (W-DIARY-02).
 *
 * Exported for the film page (discovery) as the one log dialog of the web.
 */
export default function LogFilmDialog({
  username,
  initialFilm,
  onClose,
  onLogged,
  onReview,
}: {
  /** The signed-in user's username, for "View in diary". */
  username: string;
  initialFilm?: FilmCard;
  onClose: () => void;
  onLogged?: (entry: Logged) => void;
  /** Called after "Add a review" saved the log; opens the review editor for it. */
  onReview?: (entry: Logged) => void;
}) {
  const navigate = useNavigate();
  const toast = useToast();
  const [film, setFilm] = useState<FilmCard | null>(initialFilm ?? null);
  const [query, setQuery] = useState('');
  const [date, setDate] = useState(today);
  const [rating, setRating] = useState<number | null>(null);
  const [rewatch, setRewatch] = useState(false);
  const [state, setState] = useState<Schemas['FilmStateDto'] | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The last save did not get through (no refusal of what was typed): Save reads "Try again".
  const [failed, setFailed] = useState(false);
  const [limited, setLimited] = useState<number | null>(null);
  const [leaving, setLeaving] = useState(false);
  const dateInput = useRef<HTMLInputElement>(null);
  // Where the keyboard starts: the search, or the stars once a film is chosen (WPR-006, 016).
  const first = useRef<HTMLElement | null>(null);
  const focusAfter = useFocusAfter();
  // Set at once, unlike `saving`: a second Ctrl/⌘+Enter or "Add a review" press in the same
  // tick must not log the film twice.
  const busy = useRef(false);
  const { results, searching } = useFilmSearch(film ? '' : query);
  // The highlighted result (RR-010): ↑/↓ move it, Enter chooses it, as in the top-bar search.
  const [active, setActive] = useState(0);
  const [shownResults, setShownResults] = useState(results);
  if (shownResults !== results) {
    setShownResults(results);
    setActive(0);
  }
  const listId = useId();
  const found = Array.isArray(results) ? results : [];
  // "Watched 2×" on the results, from one call for the shown films (BG-PROF-09, UI-049).
  const states = useFilmStates(
    username,
    found.map((result) => result.id),
  );
  // A film the caller gave (the film page) is not a change of the user's.
  const dirty =
    (film !== null && film.id !== initialFilm?.id) ||
    rating !== null ||
    rewatch ||
    date !== today();

  // A film already in the diary starts as a rewatch; one on the watchlist leaves it once logged.
  useEffect(() => {
    if (!film) return;
    const controller = new AbortController();
    api<Schemas['FilmStateDto']>(endpoints.filmState(film.id), { signal: controller.signal })
      .then((answer) => {
        setState(answer);
        if (answer.logged) setRewatch(true);
      })
      .catch(() => {
        // Not knowing only changes the default of Rewatch and the toast's words.
      });
    return () => controller.abort();
  }, [film]);

  function choose(next: FilmCard) {
    setFilm(next);
    setQuery('');
    setError(null);
    focusAfter(() => first.current);
  }

  async function save(thenReview = false) {
    if (busy.current) return;
    if (!film) {
      setError('Choose the film you watched.');
      first.current?.focus();
      return;
    }
    // The typed date cannot be read: its field says so, and nothing is saved (WPR-001).
    if (!date) {
      dateInput.current?.focus();
      return;
    }
    busy.current = true;
    setSaving(true);
    setError(null);
    setFailed(false);
    try {
      const created = await api<{ id: string }>(endpoints.log, {
        method: 'POST',
        body: { film_id: film.id, watched_on: date, rating, rewatch },
      });
      const entry = { id: created.id, film, watched_on: date, rating, rewatch };
      onLogged?.(entry);
      // The editor is asked for before the close, so a caller knows at `onClose` that a
      // review follows (the film page keeps its dialog open for it).
      const reviewing = thenReview && onReview !== undefined;
      if (reviewing) onReview(entry);
      onClose();
      if (!reviewing) {
        toast.show({
          message: state?.on_watchlist ? 'Logged. Removed from your watchlist.' : 'Logged.',
          tone: 'success',
          action: {
            label: 'View in diary',
            // The entry itself, in the year it was watched (WPR-004).
            onClick: () =>
              navigate(`${paths.diaryEntry(username, created.id)}&year=${date.slice(0, 4)}`),
          },
        });
      }
    } catch (failure) {
      setLimited(rateLimitUntil(failure));
      setFailed(!(failure instanceof ApiError && failure.status >= 400 && failure.status < 500));
      setError(failureText(failure, 'Couldn’t save. Your log is still here.'));
    } finally {
      busy.current = false;
      setSaving(false);
    }
  }

  function onKeyDown(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
      event.preventDefault();
      void save();
      return;
    }
    if (typing(event.target) || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.key === '0') {
      event.preventDefault();
      setRating(null);
    } else if (event.key === 'd' || event.key === 'D') {
      event.preventDefault();
      dateInput.current?.focus();
      dateInput.current?.select();
    } else if ((event.key === 'r' || event.key === 'R') && onReview) {
      event.preventDefault();
      void save(true);
    }
  }

  const close = () => (dirty && !saving ? setLeaving(true) : onClose());

  return (
    <>
      <Dialog
        title={film ? 'Log film' : 'Log a film'}
        // With a film chosen, its kicker reads LOG FILM next to the poster (RR-039).
        hideTitle={film !== null}
        testId={ID}
        onClose={close}
        initialFocus={first}
        showClose={false}
        actions={
          <>
            <p className="mr-auto hidden type-mono-s text-text-tertiary uppercase laptop-compact:block">
              {film ? (
                <>
                  1–5 stars · Shift+N = N–½ · 0 clears
                  <br />D date · Ctrl/⌘+Enter saves · Esc closes
                </>
              ) : (
                '↑↓ Move · Enter choose · Esc close'
              )}
            </p>
            <Button
              variant="primary"
              testId={`${ID}.save`}
              loading={saving}
              loadingLabel="Saving"
              rateLimitedUntil={limited}
              onClick={() => void save()}
            >
              {failed ? 'Try again' : 'Save'}
            </Button>
          </>
        }
      >
        <Button
          variant="ghost"
          size="s"
          icon="close"
          label="Close"
          testId={`${ID}.close`}
          onClick={close}
          className="absolute top-3 right-3"
        />
        <div
          ref={(box) => {
            first.current =
              box?.querySelector<HTMLElement>('[role="combobox"], [role="slider"]') ?? null;
          }}
          className="flex flex-col gap-4"
          onKeyDown={onKeyDown}
        >
          {film ? (
            <div className="flex items-center gap-3.5 pr-9">
              <Thumb film={film} className="w-13" />
              <div className="flex min-w-0 flex-1 flex-col">
                <span className="type-mono-s text-accent-text uppercase">Log film</span>
                <span className="type-display-m text-text-primary uppercase [overflow-wrap:anywhere]">
                  {film.title}
                </span>
                <span className="type-body-m text-text-tertiary">
                  {[film.release_year, film.directors[0]?.name].filter(Boolean).join(' · ')}
                </span>
              </div>
              {!initialFilm && (
                <Button
                  size="s"
                  variant="secondary"
                  testId={`${ID}.change-film`}
                  onClick={() => {
                    focusAfter(() => first.current);
                    setFilm(null);
                    setState(null);
                    setRewatch(false);
                  }}
                >
                  Change
                </Button>
              )}
            </div>
          ) : (
            <div className="flex flex-col gap-2">
              <TextField
                label="Film"
                hideLabel
                icon="search"
                placeholder="Search for the film you watched"
                value={query}
                onChange={(value) => {
                  setQuery(value);
                  setError(null);
                }}
                testId={`${ID}.search`}
                combobox={{
                  controls: listId,
                  expanded: found.length > 0,
                  activeId: found.length > 0 ? `${listId}-${active}` : undefined,
                }}
                onKeyDown={(event) => {
                  if (found.length === 0) return;
                  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                    event.preventDefault();
                    const step = event.key === 'ArrowDown' ? 1 : -1;
                    setActive((at) => (at + step + found.length) % found.length);
                  } else if (event.key === 'Enter') {
                    event.preventDefault();
                    const result = found[Math.min(active, found.length - 1)];
                    choose(filmCardOf(result));
                  }
                }}
              />
              {searching && <p className="type-body-m text-text-secondary">Searching…</p>}
              {results === 'failed' && (
                <p className="type-body-m text-danger-text">
                  Couldn’t search right now. Try again.
                </p>
              )}
              {Array.isArray(results) && results.length === 0 && (
                <p className="type-body-m text-text-secondary">No films match “{query.trim()}”.</p>
              )}
              {Array.isArray(results) && results.length > 0 && (
                <ul
                  id={listId}
                  role="listbox"
                  className="flex max-h-72 flex-col overflow-y-auto"
                  aria-label="Films"
                >
                  {results.map((result, index) => (
                    <li key={result.id} role="presentation">
                      <button
                        type="button"
                        id={`${listId}-${index}`}
                        role="option"
                        aria-selected={index === active}
                        tabIndex={-1}
                        onMouseEnter={() => setActive(index)}
                        data-testid={`${ID}.result-${result.id}`}
                        onClick={() => choose(filmCardOf(result))}
                        className="flex w-full items-center gap-3 rounded-m p-2 text-left hover:bg-surface-2 focus-visible:bg-surface-2 aria-selected:bg-surface-2"
                      >
                        <Thumb film={result} className="w-10" />
                        <span className="flex min-w-0 flex-1 flex-col">
                          <span className="type-title-m [overflow-wrap:anywhere]">
                            {result.title}
                          </span>
                          <span className="type-body-m text-text-tertiary">
                            {resultLine(result)}
                          </span>
                        </span>
                        <Watched
                          label={watchedLabel(states.get(result.id))}
                          testId={`${ID}.result-${result.id}.watched`}
                        />
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          )}
          <WatchedDate value={date} onChange={setDate} testId={`${ID}.date`} inputRef={dateInput} />
          <Stars value={rating} onChange={setRating} testId={`${ID}.rating`} />
          <Switch
            label="Rewatch"
            icon="replay"
            checked={rewatch}
            onChange={setRewatch}
            testId={`${ID}.rewatch`}
          />
          {onReview && (
            <button
              type="button"
              data-testid={`${ID}.add-review`}
              aria-disabled={saving}
              onClick={() => void save(true)}
              className="flex min-h-12 items-center gap-3 border-t border-outline-subtle pt-3 text-left"
            >
              <Icon name="rate_review" size={22} className="text-text-secondary" />
              <span className="flex-1 type-title-m">Add a review</span>
              <span className="type-mono-s text-text-tertiary uppercase">
                Opens the editor
                <span className="hidden laptop-compact:inline"> · R</span>
              </span>
              <Icon name="chevron_right" size={20} className="text-text-secondary" />
            </button>
          )}
          {error && (
            <p
              role="alert"
              data-testid={`${ID}.error`}
              className="flex items-start gap-2.5 rounded-m border border-danger-fill bg-danger-container px-3 py-2.5 type-body-m text-text-primary"
            >
              <Icon
                name={failed ? 'cloud_off' : 'error'}
                size={20}
                className="shrink-0 text-danger-text"
              />
              {error}
            </p>
          )}
        </div>
      </Dialog>
      {leaving && (
        <Confirmation
          title="Discard this log?"
          text="The film, date and rating you picked will be lost."
          cancelLabel="Keep editing"
          confirmLabel="Discard"
          destructive
          onCancel={() => setLeaving(false)}
          onConfirm={onClose}
        />
      )}
    </>
  );
}

/** "✓ Watched 2×" at the end of a search result I watched (W-DIARY-01). */
function Watched({ label, testId }: { label: string | null; testId: string }) {
  if (!label) return null;
  return (
    <span
      data-testid={testId}
      className="ml-auto flex shrink-0 items-center gap-1 type-label-m text-success-text"
    >
      <Icon name="check_circle" size={18} />
      {label}
    </span>
  );
}
