import { useId, useState } from 'react';
import { Link } from 'react-router';
import Icon from '../../design/Icon.tsx';
import { linkClass } from '../../design/styles.ts';
import { AddToListDialog } from './AddToListDialog.tsx';
import { useMe, useToast } from './data.ts';
import { actionRow, secondaryAction } from './filmActionStyles.ts';
import type { FilmResult } from './FilmSearch.tsx';
import type { FilmState } from './filmState.ts';
import { LogFilmButton } from './LogFilmButton.tsx';
import { Stars, Toast } from './parts.tsx';
import { RatingControl } from './RatingControl.tsx';
import { WatchlistButton } from './WatchlistButton.tsx';

/**
 * The signed-in viewer's actions on the film page (W-FILM-01): log, rate, watchlist and Add to
 * list. Rate opens the stars under the row (C-RATING-INPUT). Guests see none of them. Rating and watchlist wait for the film's `state`. A film that is
 * not released yet cannot be logged or rated: the watchlist is its main action.
 */
export function FilmActions({
  film,
  unreleased = false,
  state,
  onState,
  onLogged,
  onRated,
}: {
  film: FilmResult;
  unreleased?: boolean;
  state: FilmState | null;
  onState: (change: Partial<FilmState>) => void;
  onLogged: () => void;
  onRated: () => void;
}) {
  const me = useMe();
  const [listing, setListing] = useState(false);
  const [rating, setRating] = useState(false);
  const starsId = useId();
  const [toast, showToast] = useToast();

  return (
    <div className={actionRow}>
      {!unreleased && <LogFilmButton film={film} onLogged={onLogged} />}
      {state && (
        <>
          {!unreleased && (
            <button
              type="button"
              data-testid="W-FILM-01.rate"
              aria-label={
                state.rating == null
                  ? undefined
                  : `Rate, now ${state.rating === 1 ? '1 star' : `${state.rating} stars`}`
              }
              aria-expanded={rating}
              aria-controls={rating ? starsId : undefined}
              onClick={() => setRating((open) => !open)}
              className={secondaryAction}
            >
              <Icon
                name={state.rating == null ? 'star' : 'star-fill'}
                className={`size-5 ${state.rating == null ? '' : 'text-accent-text'}`}
              />
              {state.rating == null ? 'Rate' : `Rate · ${state.rating}`}
            </button>
          )}
          <WatchlistButton
            filmId={film.id}
            primary={unreleased}
            onWatchlist={state.on_watchlist}
            onChange={(on_watchlist) => onState({ on_watchlist })}
          />
        </>
      )}
      {me && (
        <button
          type="button"
          data-testid="W-FILM-01.add-to-list"
          onClick={() => setListing(true)}
          className={secondaryAction}
        >
          <Icon name="playlist_add" className="size-5" />
          Add to list
        </button>
      )}
      {state && rating && !unreleased && (
        <div id={starsId} className="col-span-full rounded-ticket bg-surface-1 px-4 py-3">
          <RatingControl
            filmId={film.id}
            rating={state.rating ?? null}
            onSaved={(rating) => {
              onState({ rating });
              onRated();
              showToast(
                rating === null
                  ? 'Rating removed'
                  : `Rated ${rating === 1 ? '1 star' : `${rating} stars`}`,
              );
            }}
          />
        </div>
      )}
      {listing && me && (
        <AddToListDialog
          film={film}
          username={me.username}
          onClose={() => setListing(false)}
          showToast={showToast}
        />
      )}
      <Toast toast={toast} />
    </div>
  );
}

/**
 * The viewer's own card in the side column (W-FILM-01): whether they logged the film and their
 * current rating, with the way to their diary. Nothing before the first log or rating.
 */
export function MyFilmCard({ state }: { state: FilmState | null }) {
  const me = useMe();
  if (!me || !state || (!state.logged && state.rating == null)) return null;
  return (
    <section
      data-testid="W-FILM-01.my-film"
      aria-labelledby="my-film-heading"
      className="flex gap-3 rounded-ticket bg-surface-1 p-4"
    >
      <Icon name="history" className="size-5 text-success-text" />
      <div className="flex flex-col gap-1">
        <h2 id="my-film-heading" className="sr-only">
          Your film
        </h2>
        {state.logged && <p className="text-sm">You logged this film.</p>}
        {state.rating != null && (
          <>
            <p className="text-sm">
              Your current rating: <Stars rating={state.rating} />
            </p>
            <p className="text-xs text-tertiary">
              Each diary entry keeps the rating you gave that time.
            </p>
          </>
        )}
        {state.logged && (
          <Link
            to={`/u/${encodeURIComponent(me.username)}?tab=diary`}
            data-testid="W-FILM-01.my-film.diary"
            className={`${linkClass} self-start text-sm`}
          >
            Open your diary
          </Link>
        )}
      </div>
    </section>
  );
}
