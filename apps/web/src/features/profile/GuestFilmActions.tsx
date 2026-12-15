import { useState } from 'react';
import { Link } from 'react-router';
import { loginPath } from '../identity/next.ts';
import Dialog from '../identity/Dialog.tsx';
import { buttonStyles } from './styles.ts';

/** The film page's actions and what the prompt says each one needs a login for. */
const ACTIONS = [
  { id: 'log-film', label: 'Log this film', need: 'log' },
  { id: 'rate', label: 'Rate', need: 'rate' },
  { id: 'watchlist', label: 'Add to watchlist', need: 'save films' },
  { id: 'add-to-list', label: 'Add to list', need: 'save films' },
];

/**
 * What a guest sees in place of `FilmActions` (W-FILM-01): the same actions, each opening the
 * prompt to log in or create an account. Logging in comes back to the film.
 */
export function GuestFilmActions({ filmId }: { filmId: number }) {
  const [need, setNeed] = useState<string | null>(null);
  return (
    <div className="flex flex-wrap gap-2">
      {ACTIONS.map((action, index) => (
        <button
          key={action.id}
          type="button"
          aria-haspopup="dialog"
          data-testid={`W-FILM-01.${action.id}`}
          onClick={() => setNeed(action.need)}
          className={index === 0 ? buttonStyles.primary : buttonStyles.secondary}
        >
          {action.label}
        </button>
      ))}
      {need && (
        <Dialog
          title={`Log in to ${need}`}
          testId="W-FILM-01.login-prompt"
          onClose={() => setNeed(null)}
        >
          <div className="space-y-4">
            <p className="text-neutral-300">
              Create a free account to log films, rate them and keep a watchlist.
            </p>
            <div className="flex flex-wrap justify-end gap-2">
              <Link
                to="/register"
                data-testid="W-FILM-01.login-prompt.register"
                className={buttonStyles.secondary}
              >
                Create account
              </Link>
              <Link
                to={loginPath(`/film/${filmId}`)}
                data-testid="W-FILM-01.login-prompt.login"
                className={buttonStyles.primary}
              >
                Log in
              </Link>
            </div>
          </div>
        </Dialog>
      )}
    </div>
  );
}
