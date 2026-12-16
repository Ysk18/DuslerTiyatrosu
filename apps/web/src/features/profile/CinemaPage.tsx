import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useParams, useSearchParams } from 'react-router';
import SafetyMenu from '../identity/SafetyMenu.tsx';
import { blockedToast } from '../identity/safety.ts';
import { AboutDialog } from './AboutDialog.tsx';
import { DiaryTab, ListsTab, ShelvesTab, WatchlistTab } from './CinemaTabs.tsx';
import { paths, useMe, useResource, useToast } from './data.ts';
import { FavoritesDialog } from './ListDialogs.tsx';
import { LogDialog } from './OwnerDialogs.tsx';
import { FilmCaption, FilmLink, LoadState, Poster, Toast, VerifiedTick } from './parts.tsx';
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
 * A cinema (W-PROFILE-01 visited, W-PROFILE-05 own; FR-07.1, FR-07.3, FR-07.6, FR-07.8,
 * FR-07.9): the lobby with the name, @username, bio and the four favorite frames, then the shelves, diary, watchlist, lists and yearly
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
      <>
        <section
          data-testid="W-SYSTEM-01"
          className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center"
        >
          <h1 className="text-3xl font-bold">Cinema not found</h1>
          <p className="text-neutral-400">
            This cinema does not exist, or its owner keeps it private.
          </p>
          <Link
            to="/"
            data-testid="W-SYSTEM-01.back-to-lobby"
            className="underline underline-offset-4 hover:text-neutral-300"
          >
            Back to the lobby
          </Link>
        </section>
        {/* "@name is blocked." outlives the cinema it hid. */}
        <Toast toast={toast} />
      </>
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
  const [editingAbout, setEditingAbout] = useState(false);
  // The display name, or the username when none is set (FR-07.3).
  const name = lobby.display_name ?? lobby.username;
  const id = own ? 'W-PROFILE-05' : 'W-PROFILE-01';
  // Bumped after a change, so the open section is read again.
  const [version, setVersion] = useState(0);

  async function share() {
    try {
      await navigator.clipboard.writeText(
        `${window.location.origin}/u/${encodeURIComponent(lobby.username)}`,
      );
      showToast('Link copied');
    } catch {
      showToast("Couldn't copy the link.");
    }
  }

  function changed(text: string) {
    showToast(text);
    setVersion((n) => n + 1);
  }

  return (
    <article data-testid={id} className="space-y-8 py-8">
      {/* A visited cinema keeps its actions in the top-right slot (frames G1, G2, G4, G5), so the
          ⋯ never wraps to the left edge, where its menu opened off-screen (UI-018). */}
      <header
        data-testid={`${id}.header`}
        className={
          own
            ? 'flex flex-wrap items-end justify-between gap-4'
            : 'grid grid-cols-[minmax(0,1fr)_auto] items-start gap-4 sm:items-center'
        }
      >
        {/* On a phone a visited cinema puts the photo above the name, so a long name and bio
            keep the column beside the ⋯ (frame G5). */}
        <div
          className={`flex min-w-0 gap-4 ${own ? 'items-center' : 'flex-col items-start sm:flex-row sm:items-center'}`}
        >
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
          <div className="min-w-0">
            {own && (
              <p className="font-mono text-xs tracking-widest text-rose-300 uppercase">My cinema</p>
            )}
            <div className="flex flex-wrap items-center gap-x-2">
              <h1
                data-testid={`${id}.name`}
                className="text-3xl font-bold [overflow-wrap:anywhere]"
              >
                {name}
              </h1>
              {own && (
                <button
                  type="button"
                  data-testid={`${id}.edit-about`}
                  onClick={() => setEditingAbout(true)}
                  className={buttonStyles.quiet}
                >
                  Edit name and bio
                </button>
              )}
            </div>
            <p data-testid={`${id}.username`} className="text-sm text-neutral-400">
              @{lobby.username}
              {lobby.verified && <VerifiedTick testId={`${id}.verified`} />}
            </p>
            {(lobby.bio != null || own) && (
              <p
                data-testid={`${id}.bio`}
                className={`mt-2 max-w-2xl text-sm whitespace-pre-line [overflow-wrap:anywhere] ${
                  lobby.bio != null ? 'text-neutral-200' : 'text-neutral-400 italic'
                }`}
              >
                {lobby.bio ?? 'Add a line about your taste'}
              </p>
            )}
          </div>
        </div>
        {/* W-PROFILE-01.profile-menu: a signed-in visitor shares, reports or blocks (FR-02.11). */}
        {me !== null && !own && (
          <div data-testid={`${id}.actions`} className="flex justify-self-end">
            <SafetyMenu
              id={`${id}.more`}
              items={[
                {
                  name: 'share',
                  label: 'Share cinema',
                  icon: 'share',
                  onSelect: () => void share(),
                },
              ]}
              report={{ target: { kind: 'user', id: lobby.id }, username: lobby.username }}
              reportLabel={`Report @${lobby.username}`}
              blockable={{ id: lobby.id, username: lobby.username }}
              onBlocked={(username) => {
                // Blocked users get "not found" both ways: reading the lobby again shows it.
                showToast(blockedToast(username));
                reloadLobby();
              }}
            />
          </div>
        )}
        {own && (
          <button
            type="button"
            data-testid={`${id}.log-film`}
            onClick={() => setLogging(true)}
            className={buttonStyles.primary}
          >
            Log a film
          </button>
        )}
      </header>
      {editingAbout && (
        <AboutDialog
          username={lobby.username}
          name={name}
          bio={lobby.bio ?? ''}
          onClose={() => setEditingAbout(false)}
          onSaved={() => {
            setEditingAbout(false);
            showToast('Name and bio saved');
            reloadLobby();
          }}
        />
      )}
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
              data-testid={`${id}.edit-favorites`}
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
                <FilmLink film={film}>
                  <Poster film={film} className="shadow-lg shadow-rose-950/40" />
                  <FilmCaption film={film} />
                </FilmLink>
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
