import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { failureText, paths, useToast } from './data.ts';
import { Toast } from './parts.tsx';
import { buttonStyles } from './styles.ts';

/**
 * "Add to watchlist" on the film page (W-FILM-01, FR-08.6): a toggle that shows whether the film
 * is on the signed-in viewer's watchlist and adds or removes it. Guests do not see it; while the
 * state is unknown (loading or failed) it is not shown either, so it never claims a wrong state.
 */
export function WatchlistButton({ filmId }: { filmId: number }) {
  const signedIn = useSession().status === 'authenticated';
  const [onWatchlist, setOnWatchlist] = useState<boolean | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [toast, showToast] = useToast();

  useEffect(() => {
    if (!signedIn) return;
    const controller = new AbortController();
    api<Schemas['FilmStateDto']>(paths.filmState(filmId), { signal: controller.signal })
      .then((state) => setOnWatchlist(state.on_watchlist))
      .catch(() => {
        // The rest of the film page works without it.
      });
    return () => controller.abort();
  }, [signedIn, filmId]);

  if (!signedIn || onWatchlist === null) return null;

  async function toggle() {
    const adding = !onWatchlist;
    setBusy(true);
    setError(null);
    try {
      await api(paths.watchlistFilm(filmId), { method: adding ? 'PUT' : 'DELETE' });
      setOnWatchlist(adding);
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
        className={onWatchlist ? buttonStyles.primary : buttonStyles.secondary}
      >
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
