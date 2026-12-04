import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useParams, useSearchParams } from 'react-router';
import { DiaryTab, ListsTab, ShelvesTab, WatchlistTab } from './CinemaTabs.tsx';
import { paths, useMe, useResource, useToast } from './data.ts';
import { FavoritesDialog } from './ListDialogs.tsx';
import { LogDialog } from './OwnerDialogs.tsx';
import { FilmCaption, LoadState, Poster, Toast, VerifiedTick } from './parts.tsx';
import { PhotoEditor, ProfilePhoto } from './ProfilePhoto.tsx';
import { StatsTab } from './StatsTab.tsx';
import { buttonStyles } from './styles.ts';

const TABS = [
  { id: 'watched', label: 'Watched', Panel: ShelvesTab },
  { id: 'diary', label: 'Diary', Panel: DiaryTab },
  { id: 'watchlist', label: 'Watchlist', Panel: WatchlistTab },
  { id: 'lists', label: 'Lists', Panel: ListsTab },
  { id: 'stats', label: 'Stats', Panel: StatsTab },
] as const;

const FAVORITE_FRAMES = 4;

/**
 * A cinema (W-PROFILE-01 visited, W-PROFILE-05 own; FR-07.1, FR-07.6, FR-07.8, FR-07.9): the
 * lobby with the four favorite frames, then the shelves, diary, watchlist, lists and yearly
 * statistics (FR-08.8) as tabs.
 * Every section answers `404` when it is private, so each tab says so on its own.
 */
export default function CinemaPage() {
  const { username = '' } = useParams();
  const [lobby, retry] = useResource<Schemas['LobbyDto']>(paths.lobby(username));
  // Kept here, above the reload, so a confirmation outlives the reloaded lobby.
  const [toast, showToast] = useToast();

  if (lobby.status === 'hidden') {
    return (
      <section className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center">
        <h1 className="text-3xl font-bold">Cinema not found</h1>
        <p className="text-neutral-400">
          This cinema does not exist, or its owner keeps it private.
        </p>
        <Link to="/" className="underline underline-offset-4 hover:text-neutral-300">
          Back to the lobby
        </Link>
      </section>
    );
  }

  return (
    <>
      <LoadState loaded={lobby} hiddenText="" retry={retry}>
        {(data) => <Cinema lobby={data} reloadLobby={retry} showToast={showToast} />}
      </LoadState>
      <Toast toast={toast} />
    </>
  );
}

function Cinema({
  lobby,
  reloadLobby,
  showToast,
}: {
  lobby: Schemas['LobbyDto'];
  reloadLobby: () => void;
  showToast: (text: string) => void;
}) {
  const [searchParams, setSearchParams] = useSearchParams();
  const selected = TABS.find((tab) => tab.id === searchParams.get('tab')) ?? TABS[0];
  const frames = Array.from({ length: FAVORITE_FRAMES }, (_, n) => lobby.favorites[n]);
  const me = useMe();
  const own = me !== null && me.username.toLowerCase() === lobby.username.toLowerCase();
  const [logging, setLogging] = useState(false);
  const [editingFavorites, setEditingFavorites] = useState(false);
  // Bumped after a change, so the open section is read again.
  const [version, setVersion] = useState(0);

  function changed(text: string) {
    showToast(text);
    setVersion((n) => n + 1);
  }

  return (
    <article className="space-y-8 py-8">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex items-center gap-4">
          {own ? (
            <PhotoEditor
              username={lobby.username}
              version={lobby.photo_version}
              onChanged={reloadLobby}
              showToast={showToast}
            />
          ) : (
            <ProfilePhoto username={lobby.username} version={lobby.photo_version} />
          )}
          <div>
            {own && (
              <p className="font-mono text-xs tracking-widest text-rose-300 uppercase">My cinema</p>
            )}
            <h1 className="text-3xl font-bold">
              {lobby.username}’s cinema
              {lobby.verified && (
                <VerifiedTick testId={`${own ? 'W-PROFILE-05' : 'W-PROFILE-01'}.verified`} />
              )}
            </h1>
          </div>
        </div>
        {own && (
          <button type="button" onClick={() => setLogging(true)} className={buttonStyles.primary}>
            Log a film
          </button>
        )}
      </header>
      {logging && (
        <LogDialog
          onClose={() => setLogging(false)}
          onLogged={() => {
            setLogging(false);
            changed('Logged.');
          }}
        />
      )}
      {editingFavorites && (
        <FavoritesDialog
          initial={lobby.favorites}
          onClose={() => setEditingFavorites(false)}
          onSaved={() => {
            setEditingFavorites(false);
            showToast('Your lobby is saved');
            reloadLobby();
          }}
        />
      )}

      <section aria-labelledby="favorites-heading">
        <div className="mb-3 flex items-center gap-3">
          <h2
            id="favorites-heading"
            className="font-mono text-xs tracking-widest text-neutral-400 uppercase"
          >
            Now showing · Favorites
          </h2>
          {own && (
            <button
              type="button"
              onClick={() => setEditingFavorites(true)}
              className={buttonStyles.quiet}
            >
              Edit favorites
            </button>
          )}
        </div>
        <ol className="grid grid-cols-4 gap-3 sm:max-w-2xl">
          {frames.map((film, n) =>
            film ? (
              <li key={film.id}>
                <Poster film={film} className="shadow-lg shadow-rose-950/40" />
                <FilmCaption film={film} />
              </li>
            ) : (
              <li
                key={`empty-${n}`}
                className="flex aspect-[2/3] items-center justify-center rounded-md border border-dashed border-neutral-700 text-center text-xs text-neutral-500"
              >
                Empty frame
              </li>
            ),
          )}
        </ol>
      </section>

      <section>
        <div
          role="tablist"
          aria-label="Cinema sections"
          className="flex gap-1 overflow-x-auto border-b border-neutral-800"
        >
          {TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              id={`tab-${tab.id}`}
              aria-selected={tab.id === selected.id}
              aria-controls={`panel-${tab.id}`}
              onClick={() => setSearchParams(tab.id === 'watched' ? {} : { tab: tab.id })}
              className={`-mb-px shrink-0 border-b-2 px-3 py-2 text-sm ${
                tab.id === selected.id
                  ? 'border-rose-500 font-semibold text-neutral-50'
                  : 'border-transparent text-neutral-400 hover:text-neutral-200'
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <div
          role="tabpanel"
          id={`panel-${selected.id}`}
          aria-labelledby={`tab-${selected.id}`}
          className="pt-4"
        >
          <selected.Panel
            key={`${lobby.username}-${selected.id}-${version}`}
            username={lobby.username}
            own={own}
            changed={changed}
          />
        </div>
      </section>
    </article>
  );
}
