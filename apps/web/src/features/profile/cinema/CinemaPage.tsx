import { useState } from 'react';
import { Link, useBlocker, useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { myPhotoChanged } from '../../../app/myPhoto.ts';
import { paths } from '../../../app/paths.ts';
import { useShellOptions } from '../../../app/shellOptions.ts';
import {
  ACCOUNT_TYPE_NAMES,
  BlueTick,
  Button,
  Confirmation,
  ErrorState,
  Icon,
  NotFound,
  Skeleton,
  TextField,
  useToast,
} from '../../../design/index.ts';
import SafetyMenu from '../../../safety/SafetyMenu.tsx';
import { blockedToast } from '../../../safety/safety.ts';
import {
  endpoints,
  failureText,
  type FilmCard,
  type Lobby,
  moved,
  sameUser,
  type ShelfSort,
  shownName,
  useMe,
  useResource,
} from '../data.ts';
import FavoritesPicker from './FavoritesPicker.tsx';
import { Marquee } from './Marquee.tsx';
import { OwnerPhoto, ProfilePhoto } from './ProfilePhoto.tsx';
import { Shelves } from './Shelves.tsx';
import { VisitorActions } from './VisitorActions.tsx';

const SHELL = { bleed: true } as const;
const NAME_LIMIT = 50;
const BIO_LIMIT = 300;

interface Draft {
  name: string;
  bio: string;
  favorites: FilmCard[];
}

const draftOf = (lobby: Lobby): Draft => ({
  // An unset display name stays unset: the username is only the field's placeholder (UI-173).
  name: lobby.display_name ?? '',
  bio: lobby.bio ?? '',
  favorites: lobby.favorites,
});

const sameFilms = (a: FilmCard[], b: FilmCard[]) =>
  a.length === b.length && a.every((film, index) => film.id === b[index].id);

/** "This bio can't be saved yet: {reason}. Your text is still here, so you can edit it." */
function refusalText(field: string, reason: string) {
  const plain = reason.replace(/\.$/, '');
  return `This ${field} can’t be saved yet: ${plain.charAt(0).toLowerCase()}${plain.slice(1)}. Your text is still here, so you can edit it.`;
}

/** "412 films · 38 reviews · 6 lists"; a count the visitor may not see is left out (BG-PROF-01). */
function countsLine(lobby: Lobby): string | null {
  const parts: [number | null | undefined, string][] = [
    [lobby.film_count, 'film'],
    [lobby.review_count, 'review'],
    [lobby.list_count, 'list'],
  ];
  const shown = parts.flatMap(([count, word]) =>
    typeof count === 'number' ? [`${count} ${count === 1 ? word : `${word}s`}`] : [],
  );
  return shown.length > 0 ? shown.join(' · ') : null;
}

async function copyLink(username: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(`${window.location.origin}${paths.cinema(username)}`);
    return true;
  } catch {
    return false;
  }
}

/**
 * A cinema's lobby: my cinema (W-PROFILE-05) with its edit mode, or a visited one
 * (W-PROFILE-01). A cinema the API hides (`404`: unknown, blocked or private) is the not-found
 * page, never a hint that it exists.
 */
export default function CinemaPage({ username }: { username: string }) {
  useShellOptions(SHELL);
  const me = useMe();
  const [loaded, reload] = useResource<Lobby>(endpoints.lobby(username));
  const owner =
    me !== null && loaded.status === 'ready' && sameUser(me.username, loaded.data.username);

  if (loaded.status === 'hidden') return <NotFound />;
  if (loaded.status === 'failed')
    return (
      <div className="px-4 py-10">
        <ErrorState
          variant="page"
          title="Couldn’t load this cinema"
          text="Check your connection and try again."
          onRetry={reload}
        />
      </div>
    );
  if (loaded.status === 'loading')
    return (
      <div aria-busy="true" className="flex flex-col gap-6 px-4 py-10 laptop-compact:px-8">
        <span className="sr-only">Loading the cinema…</span>
        <div className="flex items-center gap-6">
          <span className="size-26 tablet:size-34">
            <Skeleton shape="circle" />
          </span>
          <div className="flex w-80 flex-col gap-3">
            <Skeleton shape="line" />
            <Skeleton shape="line" />
          </div>
        </div>
      </div>
    );
  return (
    <LobbyView key={loaded.data.id} lobby={loaded.data} owner={owner} signedIn={me !== null} />
  );
}

function LobbyView({
  lobby,
  owner,
  signedIn,
}: {
  lobby: Lobby;
  owner: boolean;
  signedIn: boolean;
}) {
  const screen = owner ? 'W-PROFILE-05' : 'W-PROFILE-01';
  const navigate = useNavigate();
  const toast = useToast();
  const [shown, setShown] = useState(lobby);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState<Draft>(() => draftOf(lobby));
  const [saving, setSaving] = useState(false);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [saveFailed, setSaveFailed] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const [picker, setPicker] = useState<{ replace: number | null; standalone: boolean } | null>(
    null,
  );
  const [pickerSaving, setPickerSaving] = useState(false);
  const [pickerError, setPickerError] = useState<string | null>(null);
  const [blocked, setBlocked] = useState<string | null>(null);
  const [watchedSort, setWatchedSort] = useState<ShelfSort>('watched');
  const [watchedYear, setWatchedYear] = useState('');

  const original = draftOf(shown);
  const aboutChanged = draft.name !== original.name || draft.bio !== original.bio;
  const favoritesChanged = !sameFilms(draft.favorites, original.favorites);
  const dirty = editing && (aboutChanged || favoritesChanged);
  const blocker = useBlocker(dirty && !saving);
  const name = shownName(shown);
  const counts = countsLine(shown);

  async function share() {
    const copied = await copyLink(shown.username);
    toast.show(
      copied
        ? { message: 'Link copied', tone: 'success' }
        : { message: 'Couldn’t copy the link.', tone: 'error' },
    );
  }

  function startEditing() {
    setDraft(draftOf(shown));
    setRefusal(null);
    setSaveFailed(false);
    setEditing(true);
  }

  function stopEditing() {
    setEditing(false);
    setLeaving(false);
    setRefusal(null);
    setSaveFailed(false);
  }

  async function save() {
    setSaving(true);
    setRefusal(null);
    setSaveFailed(false);
    try {
      if (aboutChanged) {
        await api(endpoints.about, {
          method: 'PUT',
          // A blank name removes it: the cinema then shows the username (BG-PROF-06, UI-173).
          body: {
            display_name: draft.name.trim() || null,
            bio: draft.bio.trim() ? draft.bio : null,
          },
        });
      }
      if (favoritesChanged) {
        await api(endpoints.favorites, {
          method: 'PUT',
          body: { films: draft.favorites.map((film) => film.id) },
        });
      }
      setShown({
        ...shown,
        ...(aboutChanged
          ? { display_name: draft.name.trim() || null, bio: draft.bio.trim() || null }
          : {}),
        favorites: draft.favorites,
      });
      setEditing(false);
      toast.show({ message: 'Your lobby is saved', tone: 'success' });
    } catch (error) {
      if (error instanceof ApiError && error.code === 'validation') {
        setRefusal(error.message);
      } else {
        setSaveFailed(true);
      }
    } finally {
      setSaving(false);
    }
  }

  async function saveFavorites(films: FilmCard[]) {
    if (picker && !picker.standalone) {
      setDraft({ ...draft, favorites: films });
      setPicker(null);
      return;
    }
    setPickerSaving(true);
    setPickerError(null);
    try {
      await api(endpoints.favorites, { method: 'PUT', body: { films: films.map((f) => f.id) } });
      setShown({ ...shown, favorites: films });
      setPicker(null);
      toast.show({ message: 'Your lobby is saved', tone: 'success' });
    } catch (error) {
      setPickerError(failureText(error, 'Couldn’t save. Your changes are still here.'));
    } finally {
      setPickerSaving(false);
    }
  }

  if (blocked) {
    return (
      <div
        className="flex flex-col items-center gap-3 px-4 py-20 text-center"
        data-testid="W-PROFILE-01.blocked"
      >
        <Icon name="block" size={40} className="text-text-secondary" />
        <h1 className="type-display-s">You blocked @{blocked}</h1>
        <p className="max-w-md type-body-l text-text-secondary">
          You won’t see each other’s cinemas, reviews or messages. You can undo this in{' '}
          <Link to={paths.settings('blocked')} className="text-accent-text underline">
            Blocked users
          </Link>
          .
        </p>
      </div>
    );
  }

  const favorites = editing ? draft.favorites : shown.favorites;
  const emptyLobby = owner && !editing && shown.favorites.length === 0;
  const bioRefused = refusal !== null && draft.bio.trim() !== '' && draft.bio !== original.bio;

  return (
    <div data-testid={screen} className="flex flex-col">
      <div
        data-testid={editing ? 'W-PROFILE-05.edit' : undefined}
        className="flex flex-col gap-10 bg-[radial-gradient(ellipse_80%_60%_at_50%_0%,var(--color-accent-container),transparent_75%)] px-4 pt-8 pb-12 laptop-compact:px-8"
      >
        <header className="flex flex-col items-center gap-6 text-center tablet:flex-row tablet:items-start tablet:text-left">
          {owner ? (
            <OwnerPhoto
              username={shown.username}
              version={shown.photo_version}
              editing={editing}
              onChanged={(version) => {
                setShown({ ...shown, photo_version: version });
                myPhotoChanged(version);
              }}
            />
          ) : (
            <ProfilePhoto username={shown.username} version={shown.photo_version} />
          )}
          {editing ? (
            <div className="flex w-full min-w-0 flex-1 flex-col gap-3 text-left laptop:max-w-xl">
              <TextField
                label="Display name"
                value={draft.name}
                onChange={(value) => setDraft({ ...draft, name: value })}
                counterLimit={NAME_LIMIT}
                alwaysCount
                placeholder={shown.username}
                hint={
                  shown.display_name ? undefined : 'No name yet: your cinema shows your username.'
                }
                testId="W-PROFILE-05.edit.name"
              />
              <p className="type-body-m text-text-secondary">
                @{shown.username} ·{' '}
                <Link
                  to={paths.settings('account')}
                  className="-my-2 inline-block py-2 text-accent-text underline"
                >
                  Change username in Account settings
                </Link>
              </p>
              <TextField
                label="Bio"
                multiline
                rows={3}
                value={draft.bio}
                onChange={(value) => {
                  setDraft({ ...draft, bio: value });
                  setRefusal(null);
                }}
                counterLimit={BIO_LIMIT}
                alwaysCount
                testId="W-PROFILE-05.edit.bio"
              />
              {refusal && (
                <p role="alert" className="flex items-start gap-2 type-body-m text-danger-text">
                  <Icon name="error" size={18} className="mt-0.5 shrink-0" />
                  {refusalText(bioRefused ? 'bio' : 'name', refusal)}
                </p>
              )}
            </div>
          ) : (
            <div className="flex min-w-0 flex-1 flex-col gap-1.5">
              <h1
                data-testid={`${screen}.name`}
                className="flex flex-wrap items-center justify-center gap-3 type-display-xl break-words text-text-primary uppercase [overflow-wrap:anywhere] tablet:justify-start"
              >
                <span className="min-w-0">{name}</span>
                {shown.verified && (
                  <span data-testid={`${screen}.verified`}>
                    <BlueTick accountType={shown.account_type} />
                  </span>
                )}
                {shown.verified && shown.account_type && (
                  <span
                    data-testid={`${screen}.account-type`}
                    className="type-body-m font-regular text-text-secondary normal-case"
                  >
                    · {ACCOUNT_TYPE_NAMES[shown.account_type]}
                  </span>
                )}
              </h1>
              <p
                data-testid={`${screen}.username`}
                className="type-body-m text-text-secondary [overflow-wrap:anywhere]"
              >
                @{shown.username}
              </p>
              {shown.bio ? (
                <p
                  data-testid={`${screen}.bio`}
                  className="max-w-2xl type-body-l whitespace-pre-line text-text-primary [overflow-wrap:anywhere]"
                >
                  {shown.bio}
                </p>
              ) : (
                // The owner sees where the bio goes (FR-07.1); a visitor sees no empty line.
                owner && (
                  <p data-testid={`${screen}.bio`} className="type-body-l text-text-tertiary">
                    Add a line about your taste
                  </p>
                )
              )}
              {counts && (
                <p
                  data-testid={`${screen}.counts`}
                  className="type-mono-s text-text-secondary uppercase"
                >
                  {counts}
                </p>
              )}
            </div>
          )}
          {!editing && (
            <div className="flex flex-wrap items-center justify-center gap-3 tablet:justify-end">
              {owner ? (
                <>
                  <Button
                    variant="secondary"
                    icon="edit"
                    testId="W-PROFILE-05.edit-cinema"
                    onClick={startEditing}
                  >
                    Edit cinema
                  </Button>
                  <Button
                    variant="secondary"
                    icon="ios_share"
                    testId="W-PROFILE-05.share"
                    onClick={() => void share()}
                  >
                    Share
                  </Button>
                </>
              ) : signedIn ? (
                <>
                  <VisitorActions
                    user={{ id: shown.id, username: shown.username }}
                    more={
                      <SafetyMenu
                        id="W-PROFILE-01.more"
                        report={{
                          target: { kind: 'user', id: shown.id },
                          username: shown.username,
                        }}
                        reportLabel={`Report @${shown.username}`}
                        blockable={{ id: shown.id, username: shown.username }}
                        items={[
                          {
                            name: 'share',
                            label: 'Share cinema',
                            icon: 'ios_share',
                            onSelect: () => void share(),
                          },
                        ]}
                        onBlocked={(username) => {
                          toast.show({ message: blockedToast(username), tone: 'success' });
                          setBlocked(username);
                        }}
                      />
                    }
                  />
                </>
              ) : (
                <Button
                  variant="secondary"
                  icon="ios_share"
                  testId="W-PROFILE-01.share"
                  onClick={() => void share()}
                >
                  Share
                </Button>
              )}
            </div>
          )}
        </header>

        {emptyLobby && (
          <div className="flex flex-col items-center gap-4 text-center">
            <p className="max-w-3xl type-display-l text-text-primary uppercase">
              Your lobby is empty. Pick the four films that define you.
            </p>
            <Button
              variant="primary"
              icon="auto_awesome"
              testId="W-PROFILE-05.set-up"
              onClick={startEditing}
            >
              Set up your cinema
            </Button>
          </div>
        )}

        {(owner || favorites.length > 0) && (
          <Marquee
            films={favorites}
            screen={screen}
            owner={owner}
            editing={editing}
            headerAction={
              owner ? (
                <Button
                  size="s"
                  variant="ghost"
                  icon="edit"
                  testId="W-PROFILE-05.edit-favorites"
                  onClick={() => {
                    setPickerError(null);
                    setPicker({ replace: null, standalone: true });
                  }}
                >
                  Edit favorites
                </Button>
              ) : undefined
            }
            controls={{
              onAdd: () => {
                setPickerError(null);
                setPicker({ replace: null, standalone: !editing });
              },
              onMove: (index, step) =>
                setDraft({ ...draft, favorites: moved(draft.favorites, index, step) }),
              onRemove: (index) =>
                setDraft({ ...draft, favorites: draft.favorites.filter((_, i) => i !== index) }),
              onReplace: (index) => setPicker({ replace: index, standalone: false }),
            }}
          />
        )}
      </div>

      {!editing && (
        <div className="px-4 pb-12 laptop-compact:px-8">
          <Shelves
            username={shown.username}
            screen={screen}
            owner={owner}
            sections={shown.sections}
            watchedSort={watchedSort}
            watchedYear={watchedYear}
            onWatchedSort={setWatchedSort}
            onWatchedYear={setWatchedYear}
            onLog={() => navigate(`${paths.cinema(shown.username, 'diary')}&log=1`)}
          />
        </div>
      )}

      {editing && (
        <div className="sticky bottom-(--spacing-bottom-nav) z-10 flex flex-wrap items-center gap-3 border-t border-outline-subtle bg-surface-2 px-4 py-3 laptop-compact:bottom-0 laptop-compact:px-8">
          <p
            className="flex flex-1 items-center gap-2 type-body-m text-text-secondary"
            aria-live="polite"
          >
            {saving ? (
              <>
                <Icon name="cloud_upload" size={20} /> Saving your lobby…
              </>
            ) : refusal ? (
              <>
                <Icon name="error" size={20} className="text-danger-text" /> Fix the{' '}
                {bioRefused ? 'bio' : 'name'} to save
              </>
            ) : saveFailed ? (
              <span className="text-danger-text">Couldn’t save. Your changes are still here.</span>
            ) : dirty ? (
              'Unsaved changes'
            ) : (
              'No changes yet'
            )}
          </p>
          <Button
            variant="secondary"
            testId="W-PROFILE-05.edit.cancel"
            onClick={() => (dirty ? setLeaving(true) : stopEditing())}
          >
            Cancel
          </Button>
          <Button
            variant="primary"
            testId="W-PROFILE-05.edit.save"
            loading={saving}
            loadingLabel="Saving"
            onClick={() => void save()}
          >
            {saveFailed ? 'Try again' : 'Save'}
          </Button>
        </div>
      )}

      {(leaving || blocker.state === 'blocked') && (
        <Confirmation
          title="Leave without saving?"
          text="Your changes to the lobby will be lost."
          cancelLabel="Keep editing"
          confirmLabel="Leave"
          destructive
          testId="W-PROFILE-05.leave-dialog"
          cancelTestId="W-PROFILE-05.leave-dialog.cancel"
          confirm={{ testId: 'W-PROFILE-05.leave-dialog.confirm' }}
          onCancel={() => {
            setLeaving(false);
            if (blocker.state === 'blocked') blocker.reset();
          }}
          onConfirm={() => {
            if (blocker.state === 'blocked') blocker.proceed();
            stopEditing();
          }}
        />
      )}

      {picker && (
        <FavoritesPicker
          initial={editing ? draft.favorites : shown.favorites}
          saving={pickerSaving}
          error={pickerError}
          onClose={() => setPicker(null)}
          onDone={(films) => void saveFavorites(films)}
        />
      )}
    </div>
  );
}
