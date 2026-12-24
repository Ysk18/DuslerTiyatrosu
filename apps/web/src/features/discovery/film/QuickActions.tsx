import { type ReactNode, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { paths } from '../../../app/paths.ts';
import { useGuestPrompt } from '../../../auth/useGuestPrompt.tsx';
import {
  Button,
  cx,
  Dialog,
  Icon,
  Menu,
  type MenuEntry,
  RatingInput,
  useToast,
} from '../../../design/index.ts';
import { type FilmStateItem, filmStatesPath } from '../../profile/filmStates.ts';
import type { Schemas } from '@solaris/api-types';
import { failureText } from '../data.ts';
import { type DiaryFilm, diaryDialogs } from './diaryPort.tsx';

interface FilmActionProps {
  film: DiaryFilm;
  member: string | null;
  /** My rating, watched mark and bookmark (`useFilmStates`); unknown until the server answers. */
  state?: FilmStateItem;
  /** What changed for this film, so the page shows it at once (`FilmStates.set`). */
  onChange?: (change: Partial<FilmStateItem>) => void;
}

/** A film of a year still to come cannot be logged or rated: the server refuses both. */
const isUpcoming = (film: DiaryFilm) => (film.year ?? 0) > new Date().getFullYear();

/** Log, the watchlist and Rate for one film of a list, with their dialogs and the guest prompt. */
function useFilmActions({ film, member, state, onChange }: FilmActionProps) {
  const navigate = useNavigate();
  const toast = useToast();
  const [prompt, askToLogIn] = useGuestPrompt();
  const [open, setOpen] = useState<'rate' | 'log' | null>(null);
  const [busy, setBusy] = useState(false);
  const onWatchlist = state?.on_watchlist ?? false;

  function log() {
    if (!member) return askToLogIn('log films', 'add_circle');
    if (diaryDialogs.log) setOpen('log');
    else navigate(paths.diary(member));
  }

  function rate() {
    if (!member) return askToLogIn('rate', 'star');
    setOpen('rate');
  }

  async function toggleWatchlist() {
    if (!member) return askToLogIn('save films', 'bookmark');
    if (busy) return;
    setBusy(true);
    try {
      await api(`/api/watchlist/${film.id}`, { method: onWatchlist ? 'DELETE' : 'PUT' });
      onChange?.({ on_watchlist: !onWatchlist });
      toast.show({
        message: onWatchlist ? 'Removed from your watchlist.' : 'Added to your watchlist.',
        tone: 'success',
      });
    } catch (error) {
      toast.show({
        message: failureText(error, "Couldn't change your watchlist. Try again."),
        tone: 'error',
      });
    } finally {
      setBusy(false);
    }
  }

  /** The log may have changed my rating, the watchlist and the viewings: read them again. */
  function logged() {
    setOpen(null);
    api<Schemas['FilmStatesDto']>(filmStatesPath([film.id]))
      .then(({ films }) => films[0] && onChange?.(films[0]))
      // The log is saved; at least the watched mark is known.
      .catch(() => onChange?.({ watched: true }));
  }

  const LogDialog = open === 'log' ? diaryDialogs.log : null;
  const dialogs: ReactNode = (
    <>
      {prompt}
      {open === 'rate' && member && (
        <RateDialog
          film={film}
          rating={state?.rating ?? null}
          onClose={() => setOpen(null)}
          onRated={(stars) =>
            onChange?.({ rating: stars, watched: stars !== null || (state?.viewings ?? 0) > 0 })
          }
        />
      )}
      {LogDialog && <LogDialog film={film} onClose={() => setOpen(null)} onSaved={logged} />}
    </>
  );
  return { log, rate, toggleWatchlist, onWatchlist, busy, dialogs };
}

const ACTION =
  'grid aspect-square max-w-11 min-w-0 flex-1 place-items-center rounded-full shadow-1 backdrop-blur-sm';
const PLAIN = 'bg-surface-2/90 text-text-primary hover:bg-surface-3 focus-visible:bg-surface-3';

/**
 * The poster's hover and focus actions (W-SEARCH-02 "poster hover"): Log, Watchlist and Rate at
 * the poster's bottom, each with a tooltip. A guest's press opens the log-in prompt. The
 * bookmark is filled while the film is on the watchlist and then takes it off.
 */
export function QuickActions(props: FilmActionProps) {
  const { film } = props;
  const { log, rate, toggleWatchlist, onWatchlist, busy, dialogs } = useFilmActions(props);
  const upcoming = isUpcoming(film);
  const watchlistLabel = onWatchlist
    ? `Remove ${film.title} from watchlist`
    : `Add ${film.title} to watchlist`;
  return (
    <>
      {/* The card gives a line at the poster's top; this box is as tall as the poster. */}
      <div className="pointer-events-none absolute inset-x-0 top-0 flex aspect-poster items-end">
        <div className="pointer-events-auto -mx-1 flex flex-1 justify-center gap-0.5">
          {!upcoming && (
            <button
              type="button"
              aria-label={`Log ${film.title}`}
              title="Log"
              onClick={log}
              className={cx(ACTION, 'bg-accent-fill text-accent-on-fill hover:bg-accent-fill/88')}
            >
              <Icon name="add_circle" size={22} />
            </button>
          )}
          <button
            type="button"
            aria-label={watchlistLabel}
            aria-pressed={props.member ? onWatchlist : undefined}
            title={onWatchlist ? 'On watchlist' : 'Watchlist'}
            aria-busy={busy || undefined}
            onClick={() => void toggleWatchlist()}
            className={cx(ACTION, PLAIN)}
          >
            <Icon
              name="bookmark"
              filled={onWatchlist}
              size={22}
              className={cx(onWatchlist && 'text-accent-text')}
            />
          </button>
          {!upcoming && (
            <button
              type="button"
              aria-label={`Rate ${film.title}`}
              title="Rate"
              onClick={rate}
              className={cx(ACTION, PLAIN)}
            >
              <Icon name="star" filled={Boolean(props.state?.rating)} size={22} />
            </button>
          )}
        </div>
      </div>
      {dialogs}
    </>
  );
}

/** The bookmark alone, as a button with its words (W-HOME-01.pick). */
export function WatchlistButton({ testId, ...props }: FilmActionProps & { testId?: string }) {
  const { toggleWatchlist, onWatchlist, busy, dialogs } = useFilmActions(props);
  return (
    <>
      <Button
        icon="bookmark"
        iconFilled={onWatchlist}
        loading={busy}
        loadingLabel="Saving"
        aria-pressed={onWatchlist}
        onClick={() => void toggleWatchlist()}
        testId={testId}
      >
        {onWatchlist ? 'On watchlist' : 'Watchlist'}
      </Button>
      {dialogs}
    </>
  );
}

/** The same actions as a ⋮ menu, for a row of the list view (W-SEARCH-02.tablet-list-view). */
export function FilmMenu({ testId, ...props }: FilmActionProps & { testId?: string }) {
  const { film } = props;
  const { log, rate, toggleWatchlist, onWatchlist, dialogs } = useFilmActions(props);
  const upcoming = isUpcoming(film);
  const entries: (MenuEntry | false)[] = [
    !upcoming && { kind: 'button', label: 'Log', icon: 'add_circle', onSelect: log },
    {
      kind: 'button',
      label: onWatchlist ? 'Remove from watchlist' : 'Add to watchlist',
      icon: 'bookmark',
      onSelect: () => void toggleWatchlist(),
    },
    !upcoming && { kind: 'button', label: 'Rate', icon: 'star', onSelect: rate },
  ];
  return (
    <>
      <Menu
        label={`More for ${film.title}`}
        testId={testId}
        button={<Icon name="more_vert" size={22} />}
        buttonClassName="grid size-11 place-items-center rounded-full text-text-secondary hover:bg-surface-2"
        entries={entries.filter((entry): entry is MenuEntry => entry !== false)}
      />
      {dialogs}
    </>
  );
}

/** Rate from a poster: the stars, starting at my rating; a choice saves at once, Clear takes it back. */
function RateDialog({
  film,
  rating,
  onClose,
  onRated,
}: {
  film: DiaryFilm;
  rating: number | null;
  onClose: () => void;
  onRated: (stars: number | null) => void;
}) {
  const toast = useToast();
  const [value, setValue] = useState<number | null>(rating);
  const [saving, setSaving] = useState(false);

  async function save(stars: number | null) {
    if (saving) return;
    setValue(stars);
    setSaving(true);
    try {
      if (stars === null) await api(`/api/ratings/${film.id}`, { method: 'DELETE' });
      else await api(`/api/ratings/${film.id}`, { method: 'PUT', body: { stars } });
      onRated(stars);
      toast.show({
        message: stars === null ? 'Rating cleared.' : 'Rating saved.',
        tone: 'success',
      });
      onClose();
    } catch (error) {
      setValue(rating);
      toast.show({
        message: failureText(error, "Couldn't save your rating. Try again."),
        tone: 'error',
      });
      setSaving(false);
    }
  }

  return (
    <Dialog
      title={`Rate ${film.title}`}
      onClose={onClose}
      actions={
        <Button variant="ghost" onClick={onClose}>
          Cancel
        </Button>
      }
    >
      <div className="flex justify-center py-2">
        <RatingInput
          value={value}
          onChange={(stars) => void save(stars)}
          size="large"
          label="Your rating"
          disabled={saving}
          clearable={rating !== null}
        />
      </div>
    </Dialog>
  );
}
