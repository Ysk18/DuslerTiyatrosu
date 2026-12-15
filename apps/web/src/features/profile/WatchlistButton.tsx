import { useState } from 'react';
import { api } from '../../api/client.ts';
import { failureText, paths, useToast } from './data.ts';
import { Toast } from './parts.tsx';
import { buttonStyles } from './styles.ts';

/**
 * "Add to watchlist" on the film page (W-FILM-01, FR-08.6): a toggle that shows whether the film
 * is on the signed-in viewer's watchlist and adds or removes it. `FilmActions` shows it once the
 * state is known, so it never claims a wrong one. Outlined with a bookmark that fills, so Log stays
 * the page's one filled button.
 */
export function WatchlistButton({
  filmId,
  onWatchlist,
  primary = false,
  onChange,
}: {
  filmId: number;
  onWatchlist: boolean;
  /** The page's main action, for a film that is not out: filled until it is on the watchlist. */
  primary?: boolean;
  onChange: (onWatchlist: boolean) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [toast, showToast] = useToast();

  async function toggle() {
    const adding = !onWatchlist;
    setBusy(true);
    setError(null);
    try {
      await api(paths.watchlistFilm(filmId), { method: adding ? 'PUT' : 'DELETE' });
      onChange(adding);
      showToast(adding ? 'Added to your watchlist' : 'Removed from your watchlist');
    } catch (failure) {
      setError(failureText(failure, "Couldn't change your watchlist. Try again."));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <button
        type="button"
        data-testid="W-FILM-01.watchlist"
        aria-pressed={onWatchlist}
        disabled={busy}
        onClick={() => void toggle()}
        className={`inline-flex items-center gap-2 ${
          primary && !onWatchlist ? buttonStyles.primary : buttonStyles.secondary
        }`}
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 24 24"
          className="size-4"
          fill={onWatchlist ? 'currentColor' : 'none'}
          stroke="currentColor"
          strokeWidth="2"
          strokeLinejoin="round"
        >
          <path d="M6 3h12v18l-6-4-6 4z" />
        </svg>
        {onWatchlist ? 'On your watchlist' : 'Add to watchlist'}
      </button>
      {error && (
        <p role="alert" className="basis-full text-sm text-red-400">
          {error}
        </p>
      )}
      <Toast toast={toast} />
    </>
  );
}
