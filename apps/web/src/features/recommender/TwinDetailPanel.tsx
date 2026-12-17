import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { Avatar, MatchBadge, Poster, UserName, VisitCinema } from './parts.tsx';

type Detail = Schemas['TwinDetail'];
type State =
  | { status: 'loading' }
  | { status: 'ready'; detail: Detail }
  | { status: 'missing' }
  | { status: 'failed' };

function FilmRow({ title, films }: { title: string; films: Schemas['FilmCard'][] }) {
  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-sm font-semibold tracking-wide text-neutral-300 uppercase">{title}</h3>
      {films.length === 0 ? (
        <p className="text-sm text-neutral-400">None yet.</p>
      ) : (
        <ul aria-label={title} className="flex flex-wrap gap-2">
          {films.map((film) => (
            <li key={film.id}>
              <Poster film={film} width="w-20" />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/**
 * The selected twin (W-TWINS-02 side panel, M-TWINS-01): match %, shared favorites and the
 * films they loved that the viewer has not watched (FR-09.3). `action` is the relation button.
 */
export default function TwinDetailPanel({
  userId,
  action,
  inSheet = false,
}: {
  userId: string;
  action?: (detail: Detail) => ReactNode;
  /** Shown inside the sheet below 1280 px (UI-034): no panel box of its own. */
  inSheet?: boolean;
}) {
  const [state, setState] = useState<State>({ status: 'loading' });

  useEffect(() => {
    // The parent keys this panel by `userId`, so a new user starts from `loading`.
    const controller = new AbortController();
    api<Detail>(`/api/matches/twins/${encodeURIComponent(userId)}`, { signal: controller.signal })
      .then((detail) => setState({ status: 'ready', detail }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        setState({
          status: error instanceof ApiError && error.code === 'not_found' ? 'missing' : 'failed',
        });
      });
    return () => controller.abort();
  }, [userId]);

  const Box = inSheet ? 'div' : 'aside';
  return (
    <Box
      aria-label={inSheet ? undefined : 'Twin detail'}
      data-testid="W-TWINS-01"
      // `self-start`: a stretched grid item has no room to stick in (UI-034).
      className={
        inSheet
          ? 'flex flex-col gap-5'
          : 'flex flex-col gap-5 self-start rounded-lg bg-neutral-900 p-5 xl:sticky xl:top-4'
      }
    >
      {state.status === 'loading' && <p className="text-neutral-400">Loading…</p>}
      {state.status === 'missing' && (
        <p>
          This person isn't on your film twin list any more.{' '}
          <Link to="/twins" className="underline">
            Back to your twins
          </Link>
        </p>
      )}
      {state.status === 'failed' && (
        <p role="alert">Something went wrong. Please try again in a moment.</p>
      )}
      {state.status === 'ready' && (
        <>
          <div className="flex flex-col items-center gap-2 text-center">
            <Avatar user={state.detail.user} size="lg" />
            <h2 className="text-xl">
              <UserName user={state.detail.user} />
            </h2>
            <MatchBadge percent={state.detail.match_percent} />
          </div>
          {action?.(state.detail)}
          <VisitCinema user={state.detail.user} />
          {state.detail.films_hidden ? (
            <p className="text-sm text-neutral-400">
              {state.detail.user.username} keeps their diary private, so their films aren't shown.
            </p>
          ) : (
            <>
              <FilmRow title="Shared favorites" films={state.detail.shared_favorites} />
              <FilmRow title="They loved, you haven't seen" films={state.detail.loved_unseen} />
            </>
          )}
        </>
      )}
    </Box>
  );
}
