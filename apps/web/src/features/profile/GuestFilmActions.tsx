import { useState } from 'react';
import { Link } from 'react-router';
import Icon from '../../design/Icon.tsx';
import type { IconName } from '../../design/iconPaths.ts';
import PosterArt from '../../design/PosterArt.tsx';
import { tmdbImage } from '../catalog/data.ts';
import { loginPath } from '../identity/next.ts';
import Dialog from '../identity/Dialog.tsx';
import { actionRow, primaryAction, secondaryAction } from './filmActionStyles.ts';
import type { FilmResult } from './FilmSearch.tsx';

/**
 * The film page's actions and what the prompt says each one needs a login for; `seen` ones only
 * for a film that is out.
 */
const ACTIONS: {
  id: string;
  label: string;
  /** The name of the control where the label is short. */
  name?: string;
  icon: IconName;
  need: string;
  seen?: boolean;
}[] = [
  {
    id: 'log-film',
    label: 'Log',
    name: 'Log this film',
    icon: 'add_circle',
    need: 'log',
    seen: true,
  },
  { id: 'rate', label: 'Rate', icon: 'star', need: 'rate', seen: true },
  {
    id: 'watchlist',
    label: 'Watchlist',
    name: 'Add to watchlist',
    icon: 'bookmark',
    need: 'save films',
  },
  { id: 'add-to-list', label: 'Add to list', icon: 'playlist_add', need: 'save films' },
];

/**
 * What a guest sees in place of `FilmActions` (W-FILM-01): the same actions, each opening the
 * prompt to log in or create an account. Logging in comes back to the film. A film that is not
 * released yet cannot be logged or rated.
 */
export function GuestFilmActions({
  film,
  unreleased = false,
}: {
  film: FilmResult;
  unreleased?: boolean;
}) {
  const [need, setNeed] = useState<string | null>(null);
  return (
    <div className={actionRow}>
      {ACTIONS.filter((action) => !(unreleased && action.seen)).map((action, index) => (
        <button
          key={action.id}
          type="button"
          aria-label={action.name}
          aria-haspopup="dialog"
          data-testid={`W-FILM-01.${action.id}`}
          onClick={() => setNeed(action.need)}
          className={index === 0 ? primaryAction : secondaryAction}
        >
          <Icon name={action.icon} className="size-5" />
          {action.label}
        </button>
      ))}
      {need && (
        <Dialog
          title={`Log in to ${need}`}
          testId="W-FILM-01.login-prompt"
          onClose={() => setNeed(null)}
          closable
          eyebrow={
            <p className="flex items-center gap-3 font-mono text-mono-s text-accent-text uppercase">
              <PosterArt
                src={tmdbImage(film.poster_path, 'w185')}
                title={film.title}
                compact
                className="w-10 rounded-[3px]"
              />
              {film.release_year == null ? film.title : `${film.title} · ${film.release_year}`}
            </p>
          }
        >
          <div className="flex flex-col gap-3.5">
            <p className="text-[15px] leading-[22px] text-secondary">
              Create a free account to log films, rate them and keep a watchlist.
            </p>
            <div className="flex gap-2.5 max-sm:flex-col-reverse">
              <Link
                to={loginPath(`/film/${film.id}`)}
                data-testid="W-FILM-01.login-prompt.login"
                className={`${secondaryAction} sm:flex-1`}
              >
                Log in
              </Link>
              <Link
                to="/register"
                data-testid="W-FILM-01.login-prompt.register"
                className={`${primaryAction} sm:flex-1`}
              >
                Create account
              </Link>
            </div>
          </div>
        </Dialog>
      )}
    </div>
  );
}
