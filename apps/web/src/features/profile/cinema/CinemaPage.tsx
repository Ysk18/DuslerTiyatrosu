import { useRef, useState } from 'react';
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
  cx,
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
  grouped,
  type FilmCard,
  type Lobby,
  moved,
  sameFilms,
  sameUser,
  type ShelfSort,
  shownName,
  useMe,
  useResource,
} from '../data.ts';
import { useFocusAfter } from '../hooks.ts';
import FavoritesPicker from './FavoritesPicker.tsx';
import { Marquee } from './Marquee.tsx';
import { OwnerPhoto, ProfilePhoto } from './ProfilePhoto.tsx';
import { Shelves } from './Shelves.tsx';
import { VisitorActions } from './VisitorActions.tsx';

const SHELL = { bleed: true } as const;
const NAME_LIMIT = 50;
const BIO_LIMIT = 300;

type Field = 'name' | 'bio';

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

/** "This bio can't be saved yet: {reason}. Your text is still here, so you can edit it." */
function refusalText(field: Field, reason: string) {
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
    typeof count === 'number' ? [`${grouped(count)} ${count === 1 ? word : `${word}s`}`] : [],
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
  const [refusal, setRefusal] = useState<{ field: Field; reason: string } | null>(null);
  /** Why the last save failed, or null. */
  const [saveFailed, setSaveFailed] = useState<string | null>(null);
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
  const nameField = useRef<(HTMLInputElement & HTMLTextAreaElement) | null>(null);
  const editButton = useRef<HTMLButtonElement | null>(null);
  const focusAfter = useFocusAfter();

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
    setSaveFailed(null);
    setEditing(true);
    focusAfter(() => nameField.current);
  }

  function stopEditing() {
    setEditing(false);
    focusAfter(() => editButton.current);
    setLeaving(false);
    setRefusal(null);
    setSaveFailed(null);
  }

  /** Saves the name and bio; what is stored shows at once, whatever the favorites do. */
  async function saveAbout(name: string, bio: string) {
    // A blank name removes it: the cinema then shows the username (BG-PROF-06, UI-173).
    const about = { display_name: name.trim() || null, bio: bio.trim() ? bio : null };
    await api(endpoints.about, { method: 'PUT', body: about });
    setShown((now) => ({ ...now, ...about, bio: about.bio?.trim() ?? null }));
  }

  /**
   * The filter reads name and bio as one text and does not say which it refused. When both
   * changed, the name is sent once more with the stored bio: refused again, it is the name.
   */
  async function refusedField(): Promise<Field> {
    if (draft.bio === original.bio) return 'name';
    if (draft.name === original.name) return 'bio';
    try {
      await saveAbout(draft.name, original.bio);
      return 'bio';
    } catch {
      return 'name';
    }
  }

  async function save() {
    setSaving(true);
    setRefusal(null);
    setSaveFailed(null);
    let aboutSaved = false;
    try {
      if (aboutChanged) {
        await saveAbout(draft.name, draft.bio);
        aboutSaved = true;
      }
      if (favoritesChanged) {
        await api(endpoints.favorites, {
          method: 'PUT',
          body: { films: draft.favorites.map((film) => film.id) },
        });
        setShown((now) => ({ ...now, favorites: draft.favorites }));
      }
      stopEditing();
      toast.show({ message: 'Your lobby is saved', tone: 'success' });
    } catch (error) {
      if (!aboutSaved && error instanceof ApiError && error.code === 'validation') {
        setRefusal({ field: await refusedField(), reason: error.message });
      } else {
        setSaveFailed(
          aboutSaved
            ? 'Your name and bio are saved. Couldn’t save your favorites.'
            : 'Couldn’t save. Your changes are still here.',
        );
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
      setShown((now) => ({ ...now, favorites: films }));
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

  return (
    <div data-testid={screen} className="flex flex-col">
      <div
        data-testid={editing ? 'W-PROFILE-05.edit' : undefined}
        className="flex flex-col gap-10 bg-[radial-gradient(ellipse_80%_60%_at_50%_0%,var(--color-accent-container),transparent_75%)] px-4 pt-8 pb-12 laptop-compact:px-8"
      >
        <header
          className={cx(
            'flex flex-col items-center gap-6 text-center tablet:flex-row tablet:text-left',
            !editing && 'tablet:items-start',
          )}
        >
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
              <div
                role={refusal?.field === 'name' ? 'alert' : undefined}
                // Typed as it will hang over the door.
                className="[&_input]:font-display [&_input]:text-[length:var(--text-display-m)] [&_input]:font-extrabold [&_input]:uppercase"
              >
                <TextField
                  label="Display name"
                  value={draft.name}
                  onChange={(value) => {
                    setDraft({ ...draft, name: value });
                    setRefusal(null);
                  }}
                  refusal={
                    refusal?.field === 'name' ? refusalText('name', refusal.reason) : undefined
                  }
                  inputRef={nameField}
                  counterLimit={NAME_LIMIT}
                  alwaysCount
                  placeholder={shown.username}
                  hint={
                    draft.name.trim() ? undefined : 'No name yet: your cinema shows your username.'
                  }
                  testId="W-PROFILE-05.edit.name"
                />
              </div>
              <p className="type-body-m text-text-secondary">
                @{shown.username} ·{' '}
                <Link
                  to={paths.settings('account')}
                  className="-my-2 inline-block py-2 text-accent-text underline"
                >
                  Change username in Account settings
                </Link>
              </p>
              <div role={refusal?.field === 'bio' ? 'alert' : undefined}>
                <TextField
                  label="Bio"
                  multiline
                  rows={3}
                  value={draft.bio}
                  onChange={(value) => {
                    setDraft({ ...draft, bio: value });
                    setRefusal(null);
                  }}
                  refusal={
                    refusal?.field === 'bio' ? refusalText('bio', refusal.reason) : undefined
                  }
                  counterLimit={BIO_LIMIT}
                  alwaysCount
                  testId="W-PROFILE-05.edit.bio"
                />
              </div>
            </div>
          ) : (
            <div className="flex min-w-0 flex-1 flex-col gap-1.5">
              <h1
                data-testid={`${screen}.name`}
                className="flex flex-wrap items-center justify-center gap-3 type-display-xl break-words text-text-primary uppercase [overflow-wrap:anywhere] tablet:justify-start"
              >
                <span className="min-w-0">
                  {name}
                  {shown.verified && (
                    // Joined to the last word of the name, so it never starts a line alone.
                    <span
                      data-testid={`${screen}.verified`}
                      className="ml-3 inline-flex items-center gap-2 align-middle"
                    >
                      <BlueTick accountType={shown.account_type} size={28} />
                      {shown.account_type && (
                        <span
                          data-testid={`${screen}.account-type`}
                          className="type-body-m font-regular whitespace-nowrap text-text-secondary normal-case"
                        >
                          · {ACCOUNT_TYPE_NAMES[shown.account_type]}
                        </span>
                      )}
                    </span>
                  )}
                </span>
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
                    ref={editButton}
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
                <Icon name="error" size={20} className="text-danger-text" /> Fix the {refusal.field}{' '}
                to save
              </>
            ) : saveFailed ? (
              <span className="text-danger-text">{saveFailed}</span>
            ) : dirty ? (
              <>
                <Icon name="edit_note" size={24} className="text-warning-text" /> Unsaved changes
              </>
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
          replacing={picker.replace}
          saving={pickerSaving}
          error={pickerError}
          onClose={() => setPicker(null)}
          onDone={(films) => void saveFavorites(films)}
        />
      )}
    </div>
  );
}
