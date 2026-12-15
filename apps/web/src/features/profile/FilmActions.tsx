import { useState } from 'react';
import { Link } from 'react-router';
import { AddToListDialog } from './AddToListDialog.tsx';
import { useMe, useToast } from './data.ts';
import type { FilmResult } from './FilmSearch.tsx';
import type { FilmState } from './filmState.ts';
import { LogFilmButton } from './LogFilmButton.tsx';
import { Stars, Toast } from './parts.tsx';
import { RatingControl } from './RatingControl.tsx';
import { buttonStyles } from './styles.ts';
import { WatchlistButton } from './WatchlistButton.tsx';

/**
 * The signed-in viewer's actions on the film page (W-FILM-01): log, rate, watchlist and Add to
 * list. Guests see none of them. Rating and watchlist wait for the film's `state`. A film that is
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
  const [toast, showToast] = useToast();

  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
      {!unreleased && <LogFilmButton film={film} onLogged={onLogged} />}
      {state && (
        <>
          {!unreleased && (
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
          className={buttonStyles.secondary}
        >
          Add to list
        </button>
      )}
      {listing && me && (
        <AddToListDialog
          filmId={film.id}
          username={me.username}
          onClose={() => setListing(false)}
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
      className="space-y-2 rounded-lg border border-neutral-800 bg-neutral-900 p-4"
    >
      <h2 id="my-film-heading" className="text-xl font-black uppercase">
        Your film
      </h2>
      {state.logged && <p className="font-semibold">You logged this film.</p>}
      {state.rating != null && (
        <>
          <p>
            Your current rating: <Stars rating={state.rating} />
          </p>
          <p className="text-sm text-neutral-400">
            Each diary entry keeps the rating you gave that time.
          </p>
        </>
      )}
      {state.logged && (
        <Link
          to={`/u/${encodeURIComponent(me.username)}?tab=diary`}
          data-testid="W-FILM-01.my-film.diary"
          className="inline-block text-sm underline underline-offset-4 hover:text-white"
        >
          Open your diary
        </Link>
      )}
    </section>
  );
}
