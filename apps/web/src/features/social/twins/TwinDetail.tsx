import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { paths } from '../../../app/paths.ts';
import {
  BlueTick,
  Button,
  ButtonLink,
  cx,
  EmptyState,
  ErrorState,
  Icon,
  MatchBadge,
  PosterCard,
  type Relation,
  RelationButton,
  Skeleton,
} from '../../../design/index.ts';
import {
  endpoints,
  type FilmCard,
  sharedFavorites,
  toRelation,
  type TwinDetail as Detail,
} from '../data.ts';
import type { useRelations } from './useRelations.ts';

type Loaded =
  | { status: 'loading' }
  | { status: 'ready'; twin: Detail }
  | { status: 'hidden' }
  | { status: 'failed' };

/**
 * W-TWINS-01 · a twin's detail (FR-09.3): the match ring, the relation button and Visit cinema,
 * the shared favorites, and the films the twin loved that the viewer has not seen, each with a
 * watchlist toggle. Not one of the viewer's twins, or hidden from them: "Nothing here".
 * `sheet`: on a phone the name sits beside the ring instead of under it.
 */
export function TwinDetail({
  userId,
  relations,
  messageTo,
  sheet = false,
  onClose,
}: {
  userId: string;
  relations: ReturnType<typeof useRelations>;
  messageTo: (userId: string) => string;
  sheet?: boolean;
  onClose?: () => void;
}) {
  const [loaded, setLoaded] = useState<Loaded>({ status: 'loading' });
  const [version, setVersion] = useState(0);

  useEffect(() => {
    const controller = new AbortController();
    api<Detail>(endpoints.twin(userId), { signal: controller.signal })
      .then((twin) => setLoaded({ status: 'ready', twin }))
      .catch((error) => {
        if (controller.signal.aborted) return;
        setLoaded(
          error instanceof ApiError && error.status === 404
            ? { status: 'hidden' }
            : { status: 'failed' },
        );
      });
    return () => controller.abort();
  }, [userId, version]);

  return (
    <section
      data-testid="W-TWINS-01"
      aria-busy={loaded.status === 'loading' || undefined}
      className="relative flex flex-col gap-6"
    >
      {onClose && !sheet && (
        <Button
          variant="ghost"
          size="s"
          icon="close"
          label="Close"
          testId="W-TWINS-01.close"
          onClick={onClose}
          className="absolute -top-2 right-0"
        />
      )}
      {loaded.status === 'loading' && (
        <div className="flex flex-col items-center gap-4 pt-4">
          <Skeleton shape="circle" className="size-20" />
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-4 w-56" />
        </div>
      )}
      {loaded.status === 'failed' && (
        <ErrorState
          onRetry={() => {
            setLoaded({ status: 'loading' });
            setVersion((v) => v + 1);
          }}
        />
      )}
      {loaded.status === 'hidden' && (
        <EmptyState
          icon="person_off"
          title="Nothing here"
          text="This page doesn't exist, or it's no longer available."
        />
      )}
      {loaded.status === 'ready' && (
        <Twin twin={loaded.twin} relations={relations} messageTo={messageTo} sheet={sheet} />
      )}
    </section>
  );
}

function Twin({
  twin,
  relations,
  messageTo,
  sheet,
}: {
  twin: Detail;
  relations: ReturnType<typeof useRelations>;
  messageTo: (userId: string) => string;
  sheet: boolean;
}) {
  const user = twin.user;
  const relation: Relation = relations.relationOf(user, toRelation(twin.relation));
  return (
    <>
      <header
        className={cx(
          'flex gap-4',
          sheet ? 'items-center' : 'flex-col items-center pt-2 text-center',
        )}
      >
        <MatchBadge percent={twin.match_percent} variant="ring" />
        <div className={cx('flex min-w-0 flex-col gap-1', !sheet && 'items-center')}>
          <h2
            className={cx(
              'flex max-w-full items-center gap-2 text-text-primary uppercase',
              sheet ? 'pr-10 type-display-m' : 'type-display-l',
            )}
          >
            <span className="min-w-0 [overflow-wrap:anywhere]">
              {user.display_name || user.username}
            </span>
            {user.verified && <BlueTick size={sheet ? 20 : 24} accountType={user.account_type} />}
          </h2>
          <p className="type-body-m [overflow-wrap:anywhere] text-text-tertiary">
            @{user.username}
          </p>
          <p className="type-body-l text-text-secondary">
            {bothRated(twin) ??
              (twin.films_hidden
                ? `${twin.match_percent}% of your taste in common.`
                : `${sharedFavorites(twin.shared_favorites.length)}.`)}
          </p>
        </div>
      </header>
      {/* Two equal halves, as the frame's panel draws them (RR-052). */}
      <div data-testid="W-TWINS-01.actions" className="grid grid-cols-2 items-start gap-3">
        <RelationButton
          relation={relation}
          username={user.username}
          size="l"
          look="outline"
          stretch
          busy={relations.busy === user.id}
          error={relations.errorOf(user)}
          rateLimitedUntil={relation === 'none' ? relations.limited : null}
          messageTo={messageTo(user.id)}
          onSend={() => relations.send(user, twin.match_percent)}
          onWithdraw={() => relations.ask({ kind: 'withdraw', user })}
          onAccept={() => relations.accept(user, twin.match_percent)}
          onDecline={() => relations.ask({ kind: 'decline', user })}
        />
        <ButtonLink
          to={paths.cinema(user.username)}
          variant="secondary"
          icon="theaters"
          testId="W-TWINS-01.visit"
          className="w-full"
        >
          Visit cinema
        </ButtonLink>
      </div>
      {twin.films_hidden ? (
        <p className="rounded-m bg-surface-2 px-4 py-3 type-body-m text-text-secondary">
          {user.username} keeps their films private.
        </p>
      ) : (
        <>
          <Films
            title="Shared favorites"
            meta={`${twin.shared_favorites.length} ${twin.shared_favorites.length === 1 ? 'film' : 'films'}`}
            films={twin.shared_favorites}
            empty="No shared favorites yet."
            testId="W-TWINS-01.shared"
          />
          <Films
            title="Loved by them, not seen by you"
            meta="Rated ★★★★ or more"
            films={twin.loved_unseen}
            empty={`You've seen everything ${user.username} loved.`}
            testId="W-TWINS-01.loved-unseen"
            watchlist
          />
        </>
      )}
    </>
  );
}

/**
 * "You both rated 23 films; you agree on most of them." (BG-SOC-03, W-TWINS-02.detail-phone-web):
 * the second half only when more than half of those films are rated within a star. `null`
 * without the counts (a hidden diary, or a server that does not send them yet).
 */
function bothRated(twin: Detail): string | null {
  const both = twin.both_rated;
  if (both == null || both === 0) return null;
  const most = twin.agreed != null && twin.agreed * 2 > both;
  return `You both rated ${both} ${both === 1 ? 'film' : 'films'}${most ? '; you agree on most of them' : ''}.`;
}

function Films({
  title,
  meta,
  films,
  empty,
  testId,
  watchlist = false,
}: {
  title: string;
  meta: string;
  films: FilmCard[];
  empty: string;
  testId: string;
  watchlist?: boolean;
}) {
  return (
    <section data-testid={testId} className="flex flex-col gap-3">
      <header className="flex items-baseline justify-between gap-3">
        <h3 className="type-display-s text-text-primary uppercase">{title}</h3>
        <span className="shrink-0 type-mono-s text-text-tertiary uppercase">{meta}</span>
      </header>
      {films.length === 0 ? (
        <p className="type-body-m text-text-tertiary">{empty}</p>
      ) : (
        <ul className="-mx-1 flex gap-3 overflow-x-auto px-1 pb-2">
          {films.map((film) => (
            <li key={film.id} className="relative">
              <PosterCard
                film={{
                  id: film.id,
                  title: film.title,
                  year: film.release_year,
                  poster_path: film.poster_path,
                }}
                size="s"
                showTitle
              />
              {watchlist && <WatchlistToggle film={film} />}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** The bookmark on a poster: on or off the viewer's watchlist (FR-08.6). */
function WatchlistToggle({ film }: { film: FilmCard }) {
  const [saved, setSaved] = useState<boolean | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['FilmStateDto']>(endpoints.filmState(film.id), { signal: controller.signal })
      .then((state) => setSaved(state.on_watchlist))
      .catch(() => {
        if (!controller.signal.aborted) setSaved(false);
      });
    return () => controller.abort();
  }, [film.id]);

  async function toggle() {
    if (saved === null || busy) return;
    setBusy(true);
    try {
      await api(endpoints.watchlist(film.id), { method: saved ? 'DELETE' : 'PUT' });
      setSaved(!saved);
    } catch {
      // Unchanged: the bookmark keeps what is saved.
    } finally {
      setBusy(false);
    }
  }

  if (saved === null) return null;
  return (
    <button
      type="button"
      aria-pressed={saved}
      aria-label={
        saved ? `Remove ${film.title} from your watchlist` : `Add ${film.title} to your watchlist`
      }
      onClick={() => void toggle()}
      className={cx(
        'absolute top-1.5 right-1.5 grid size-11 place-items-center rounded-full shadow-1 transition-colors duration-fast',
        saved
          ? 'bg-accent-fill text-accent-on-fill'
          : 'bg-surface-0/80 text-text-primary hover:bg-surface-2',
      )}
    >
      <Icon name="bookmark" filled={saved} size={20} />
    </button>
  );
}
