import { useState } from 'react';
import Icon from '../../design/Icon.tsx';
import { useSession } from '../../api/session.ts';
import { useToast } from './data.ts';
import { primaryAction } from './filmActionStyles.ts';
import type { FilmResult } from './FilmSearch.tsx';
import { LogDialog } from './OwnerDialogs.tsx';
import { Toast } from './parts.tsx';

/**
 * "Log this film" on the film page (W-FILM-01, FR-08.1): for a signed-in viewer, it opens the
 * diary's Log dialog with the film already chosen. Guests do not see it.
 */
export function LogFilmButton({ film, onLogged }: { film: FilmResult; onLogged?: () => void }) {
  const signedIn = useSession().status === 'authenticated';
  const [logging, setLogging] = useState(false);
  const [toast, showToast] = useToast();

  if (!signedIn) return null;
  return (
    <>
      <button
        type="button"
        data-testid="W-FILM-01.log-film"
        aria-label="Log this film"
        onClick={() => setLogging(true)}
        className={primaryAction}
      >
        <Icon name="add_circle" className="size-5" />
        Log
      </button>
      {logging && (
        <LogDialog
          initialFilm={film}
          onClose={() => setLogging(false)}
          onLogged={() => {
            setLogging(false);
            showToast('Logged.');
            onLogged?.();
          }}
        />
      )}
      <Toast toast={toast} />
    </>
  );
}
