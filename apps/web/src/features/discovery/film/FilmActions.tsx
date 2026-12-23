import { useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { paths } from '../../../app/paths.ts';
import { useGuestPrompt } from '../../../auth/useGuestPrompt.tsx';
import { Button, Icon, RatingInput, useToast } from '../../../design/index.ts';
import { failureText, type FilmState, formatStars } from '../data.ts';
import { type DiaryFilm, diaryDialogs } from './diaryPort.tsx';

/**
 * The film page's action row (W-FILM-01.desktop): Log is the one filled button; Rate opens the
 * stars in place; Watchlist toggles with `aria-pressed`; Add to list. A guest's press opens the
 * log-in prompt ("Log in to rate"). Rating and the watchlist call the API here; Log and Add to
 * list are the profile area's dialogs (`diaryPort.tsx`). A film that is not out yet can only be
 * saved (W-SEARCH-02.from-coming-soon): Watchlist is then the filled button.
 */
export function FilmActions({
  film,
  member,
  state,
  unreleased = false,
  onState,
  onRated,
  onSaved,
}: {
  film: DiaryFilm;
  member: string | null;
  state: FilmState | null;
  /** Not out in any country: no Log and no Rate, which the server refuses. */
  unreleased?: boolean;
  onState: (state: FilmState) => void;
  /** My rating was saved or cleared: the film's average has changed. */
  onRated: () => void;
  onSaved: () => void;
}) {
  const navigate = useNavigate();
  const toast = useToast();
  const [prompt, askToLogIn] = useGuestPrompt();
  const [rating, setRating] = useState(false);
  const [busy, setBusy] = useState<'watchlist' | 'rating' | null>(null);
  const [dialog, setDialog] = useState<'log' | 'addToList' | null>(null);

  const onWatchlist = state?.on_watchlist ?? false;
  const myRating = state?.rating ?? null;

  function open(kind: 'log' | 'addToList') {
    if (!member) {
      askToLogIn(
        kind === 'log' ? 'log films' : 'save films',
        kind === 'log' ? 'add_circle' : 'list',
      );
      return;
    }
    if (diaryDialogs[kind]) setDialog(kind);
    else navigate(paths.diary(member));
  }

  async function toggleWatchlist() {
    if (!member) {
      askToLogIn('save films', 'bookmark');
      return;
    }
    if (!state || busy) return;
    const adding = !onWatchlist;
    setBusy('watchlist');
    try {
      await api(`/api/watchlist/${film.id}`, { method: adding ? 'PUT' : 'DELETE' });
      onState({ ...state, on_watchlist: adding });
      toast.show({
        message: adding ? 'Added to your watchlist.' : 'Removed from your watchlist.',
        tone: 'success',
      });
    } catch (error) {
      toast.show({
        message: failureText(error, "Couldn't change your watchlist. Try again."),
        tone: 'error',
      });
    } finally {
      setBusy(null);
    }
  }

  async function rate(stars: number | null) {
    if (!state || busy) return;
    setBusy('rating');
    const before = state;
    onState({ ...state, rating: stars });
    try {
      if (stars === null) await api(`/api/ratings/${film.id}`, { method: 'DELETE' });
      else await api(`/api/ratings/${film.id}`, { method: 'PUT', body: { stars } });
      onRated();
    } catch (error) {
      onState(before);
      toast.show({
        message: failureText(error, "Couldn't save your rating. Try again."),
        tone: 'error',
      });
    } finally {
      setBusy(null);
    }
  }

  const Dialog = dialog ? diaryDialogs[dialog] : null;
  return (
    <div className="flex flex-col gap-3">
      <div className="grid grid-cols-2 gap-2 laptop-compact:flex laptop-compact:flex-wrap laptop-compact:[&>button]:flex-auto">
        {!unreleased && (
          <>
            <Button
              variant="primary"
              icon="add_circle"
              testId="W-FILM-01.log-film"
              onClick={() => open('log')}
            >
              Log
            </Button>
            <Button
              variant="secondary"
              icon="star"
              testId="W-FILM-01.rate"
              aria-expanded={member ? rating : undefined}
              onClick={() => (member ? setRating((now) => !now) : askToLogIn('rate', 'star'))}
            >
              {myRating ? `Rated ${formatStars(myRating)}` : 'Rate'}
            </Button>
          </>
        )}
        <Button
          variant={unreleased ? 'primary' : 'secondary'}
          testId="W-FILM-01.watchlist"
          aria-pressed={member ? onWatchlist : undefined}
          loading={busy === 'watchlist'}
          onClick={toggleWatchlist}
        >
          <Icon name="bookmark" filled={onWatchlist} size={22} />
          {onWatchlist ? 'On watchlist' : 'Watchlist'}
        </Button>
        <Button
          variant="secondary"
          icon="playlist_add"
          testId="W-FILM-01.add-to-list"
          onClick={() => open('addToList')}
        >
          Add to list
        </Button>
      </div>
      {member && rating && !unreleased && (
        <div
          data-testid="W-FILM-01.rating"
          className="flex flex-wrap items-center gap-4 rounded-m border border-outline-subtle bg-surface-1 px-4 py-3"
        >
          <span className="type-label-l text-text-secondary">Your rating</span>
          <RatingInput
            value={myRating}
            onChange={(stars) => void rate(stars)}
            label="Your rating"
            disabled={!state}
            clearable
            testId="W-FILM-01.rating.stars"
          />
        </div>
      )}
      {prompt}
      {Dialog && (
        <Dialog
          film={film}
          onClose={() => setDialog(null)}
          onSaved={() => {
            setDialog(null);
            onSaved();
          }}
        />
      )}
    </div>
  );
}
