import type { Schemas } from '@solaris/api-types';
import { type Dispatch, type SetStateAction, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import {
  Avatar,
  BlueTick,
  Button,
  Confirmation,
  ErrorState,
  Icon,
  Menu,
  type MenuEntry,
  TextField,
  UserLink,
  useToast,
} from '../../design/index.ts';
import ReportDialog from '../../safety/ReportDialog.tsx';
import {
  canModerate,
  type ChatUser,
  conversationErrorText,
  errorText,
  type Invite,
  longDate,
  type Me,
  type Member,
  openConversation,
  photoOf,
  focusSoon,
  refusedRoomText,
  ROOM_DESCRIPTION_MAX,
  ROOM_LIMIT,
  ROOM_NAME_MAX,
  ROOM_NAME_MIN,
  type RoomDetails,
  roomMeta,
  roomPath,
  type RoomRole,
  shortDate,
  useApiData,
  validFor,
} from './data.ts';
import { InfoRow, MuteRow, PaneHeader, RoleTag, RoomTile, RowsLoading } from './parts.tsx';
import type { RoomEnd } from './useRoom.ts';

export type InfoView = 'info' | 'members' | 'invites' | 'removed';

interface PaneProps {
  view: InfoView;
  onView: (view: InfoView | null) => void;
  room: RoomDetails;
  me: Me;
  members: Member[] | null;
  setMembers: Dispatch<SetStateAction<Member[] | null>>;
  /** Reads the room and its members again: joins, roles and names come without a frame. */
  refresh: () => void;
  onRoomChange: (room: RoomDetails) => void;
  onEnded: (why: RoomEnd) => void;
}

/** W-CHAT-07's Room info pane and its pages: W-CHAT-05 members and removed users, W-CHAT-04 codes. */
export function InfoPane(props: PaneProps) {
  const { view, refresh } = props;
  useEffect(() => {
    refresh();
  }, [view, refresh]);
  // The control that changed the page is gone with it: the focus goes to Back, and after Back to
  // the row that page belongs to (WSO-033).
  const before = useRef(view);
  useEffect(() => {
    const from = before.current;
    before.current = view;
    if (from === view) return;
    focusSoon(() =>
      view === 'info'
        ? document.querySelector<HTMLElement>(`[data-testid="W-CHAT-07.info-${from}"]`)
        : paneBack(),
    );
  }, [view]);
  if (view === 'members') return <Members {...props} />;
  if (view === 'invites') return <InviteCodes {...props} />;
  if (view === 'removed') return <Removed {...props} />;
  return <RoomInfo {...props} />;
}

const paneBack = () => document.querySelector<HTMLElement>('[data-testid="W-CHAT-07.pane-back"]');

type EarlierInvite = Schemas['EarlierInvite'];

/**
 * "Removed 12 Nov by deniz" / "by you" / "by mert (deleted)" (BG-CHAT-07); only the date while
 * the remover is not known.
 */
function removedText(removal: Schemas['RemovalView'], me: string): string {
  const when = `Removed ${shortDate(removal.removed_at)}`;
  if (removal.removed_by) {
    return `${when} by ${removal.removed_by.id === me ? 'you' : removal.removed_by.username}`;
  }
  if (removal.removed_by_name) return `${when} by ${removal.removed_by_name} (deleted)`;
  return when;
}

const roleName = (role: RoomRole) =>
  role === 'owner' ? 'Owner' : role === 'moderator' ? 'Room moderator' : 'Member';

function RoomInfo({ room, me, members, onView, onRoomChange, onEnded }: PaneProps) {
  const navigate = useNavigate();
  const moderator = canModerate(room.role);
  const owner = room.role === 'owner';
  const [editing, setEditing] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const [reporting, setReporting] = useState(false);
  const [busy, setBusy] = useState(false);
  const { show } = useToast();
  const base = roomPath(room.id);
  const [invites] = useApiData<Invite[]>(moderator ? `${base}/invites` : null);
  const [removals] = useApiData<Schemas['RemovalView'][]>(moderator ? `${base}/removals` : null);
  const name = room.name ?? '';

  // Who takes over when the owner leaves: the server says (`successor`, BG-CHAT-05), its role
  // comes from the member list; without it, the page reads the list the way the server does
  // (the longest-standing room moderator, else the longest-standing member). For a public room the
  // server takes only a verified member (design D18), which the list cannot tell.
  const others = (members ?? []).filter((member) => member.user.id !== me.id);
  const named = room.successor
    ? {
        user: room.successor,
        role: others.find((member) => member.user.id === room.successor?.id)?.role ?? 'member',
      }
    : null;
  const successor =
    named ?? others.find((member) => member.role === 'moderator') ?? others[0] ?? null;
  const leaveText =
    others.length === 0 && members !== null && !named
      ? 'The room will be closed.'
      : owner && successor
        ? successor.role === 'moderator'
          ? `${successor.user.username} will become the owner, as the longest-standing room moderator.`
          : `${successor.user.username} becomes the owner.`
        : undefined;

  async function leave() {
    setBusy(true);
    try {
      await api(`${base}/leave`, { method: 'POST' });
      onEnded('left');
      navigate(paths.chat());
    } catch (error) {
      setBusy(false);
      if (error instanceof ApiError && error.status === 404) {
        onEnded('left');
        navigate(paths.chat());
      } else show({ message: errorText(error), tone: 'error' });
    }
  }

  if (editing) {
    return (
      <EditRoom
        room={room}
        onCancel={() => setEditing(false)}
        onSaved={(next) => {
          onRoomChange(next);
          setEditing(false);
        }}
      />
    );
  }

  return (
    <div data-testid="W-CHAT-07.room-info" className="flex flex-col">
      <PaneHeader title="Room info" onClose={() => onView(null)} />
      <div className="flex flex-col items-center gap-2 px-5 pt-6 pb-5 text-center">
        <RoomTile id={room.id} name={name} size="l" />
        <h3 className="mt-2 max-w-full truncate type-display-s">{name}</h3>
        <p className="flex items-center gap-1 type-body-m text-text-secondary">
          <Icon name={room.kind === 'public' ? 'public' : 'lock'} size={16} />
          {roomMeta(room)} members
        </p>
        {room.description && (
          <p className="type-body-m text-text-secondary [overflow-wrap:anywhere]">
            {room.description}
          </p>
        )}
        {owner && (
          <Button
            variant="secondary"
            size="s"
            icon="edit"
            onClick={() => setEditing(true)}
            className="mt-2"
          >
            Edit room
          </Button>
        )}
      </div>
      <div className="mx-4 mb-4 shrink-0 overflow-hidden rounded-l bg-surface-0">
        <InfoRow
          icon="group"
          label="Members"
          meta={`${room.members} / ${ROOM_LIMIT}`}
          onClick={() => onView('members')}
          testId="W-CHAT-07.info-members"
        />
        {moderator && (
          <InfoRow
            icon="key"
            label="Invite codes"
            meta={invites.status === 'ready' ? `${invites.data.length} active` : undefined}
            onClick={() => onView('invites')}
            testId="W-CHAT-07.info-invites"
          />
        )}
        {moderator && (
          <InfoRow
            icon="person_off"
            label="Removed users"
            meta={removals.status === 'ready' ? String(removals.data.length) : undefined}
            onClick={() => onView('removed')}
            testId="W-CHAT-07.info-removed"
          />
        )}
        <MuteRow
          roomId={room.id}
          muted={room.muted}
          onChanged={(muted) => onRoomChange({ ...room, muted })}
          testId="W-CHAT-07.mute"
        />
        <InfoRow
          icon="event"
          label="Nights and events"
          onClick={() => navigate(paths.roomPlans(room.id))}
        />
        <InfoRow icon="logout" label="Leave room" danger onClick={() => setLeaving(true)} />
        <InfoRow icon="flag" label="Report room" opens={false} onClick={() => setReporting(true)} />
      </div>
      {leaving && (
        <Confirmation
          title={`Leave ${name}?`}
          text={leaveText}
          confirmLabel="Leave"
          destructive
          busy={busy}
          onCancel={() => setLeaving(false)}
          onConfirm={() => void leave()}
        />
      )}
      {reporting && (
        <ReportDialog
          target={{ kind: 'room', id: room.id }}
          context={name}
          onClose={() => setReporting(false)}
        />
      )}
    </div>
  );
}

function EditRoom({
  room,
  onCancel,
  onSaved,
}: {
  room: RoomDetails;
  onCancel: () => void;
  onSaved: (room: RoomDetails) => void;
}) {
  const [name, setName] = useState(room.name ?? '');
  const [description, setDescription] = useState(room.description ?? '');
  const [error, setError] = useState<{
    field: 'name' | 'description' | null;
    text: string;
  } | null>(null);
  const [busy, setBusy] = useState(false);

  async function save() {
    const trimmed = name.trim();
    if (trimmed.length < ROOM_NAME_MIN || trimmed.length > ROOM_NAME_MAX) {
      setError({ field: 'name', text: 'Names are 3 to 50 characters.' });
      return;
    }
    setBusy(true);
    try {
      const next = await api<RoomDetails>(roomPath(room.id), {
        method: 'PATCH',
        body: { name: trimmed, description: description.trim() || null },
      });
      onSaved(next);
    } catch (failure) {
      setBusy(false);
      setError(
        failure instanceof ApiError && failure.status === 422
          ? refusedRoomText(failure.message, trimmed, description)
          : { field: null, text: errorText(failure) },
      );
    }
  }

  return (
    <div data-testid="W-CHAT-07.room-info" className="flex flex-col">
      <PaneHeader title="Edit room" onBack={onCancel} />
      <form
        className="flex flex-col gap-4 p-5"
        onSubmit={(event) => {
          event.preventDefault();
          void save();
        }}
      >
        <TextField
          label="Name"
          value={name}
          onChange={(value) => {
            setName(value);
            setError(null);
          }}
          counterLimit={ROOM_NAME_MAX}
          alwaysCount
          error={error?.field === 'name' ? error.text : null}
          testId="W-CHAT-07.edit-name"
        />
        <TextField
          label="Description · optional"
          value={description}
          onChange={(value) => {
            setDescription(value);
            setError(null);
          }}
          error={error?.field === 'description' ? error.text : null}
          counterLimit={ROOM_DESCRIPTION_MAX}
          alwaysCount
          multiline
          rows={4}
        />
        {error && error.field === null && (
          <p role="alert" className="type-body-m text-danger-text">
            {error.text}
          </p>
        )}
        <div className="flex justify-end gap-2">
          <Button variant="secondary" onClick={onCancel}>
            Cancel
          </Button>
          <Button type="submit" variant="primary" loading={busy}>
            Save
          </Button>
        </div>
      </form>
    </div>
  );
}

function Members({ room, me, members, setMembers, onView }: PaneProps) {
  const navigate = useNavigate();
  const { show } = useToast();
  const [removing, setRemoving] = useState<ChatUser | null>(null);
  const [busy, setBusy] = useState(false);
  const [matches] = useApiData<Schemas['MatchList']>('/api/matches');
  const matched = new Set(
    matches.status === 'ready' ? matches.data.matches.map((match) => match.user.id) : [],
  );
  const base = roomPath(room.id);
  const owner = room.role === 'owner';
  const name = room.name ?? '';

  async function setRole(user: ChatUser, role: RoomRole) {
    try {
      await api(`${base}/members/${encodeURIComponent(user.id)}/role`, {
        method: 'PUT',
        body: { role },
      });
      setMembers(
        (current) =>
          current?.map((member) => (member.user.id === user.id ? { ...member, role } : member)) ??
          null,
      );
      show({
        message:
          role === 'moderator'
            ? `${user.username} is now a room moderator`
            : `${user.username} is no longer a room moderator`,
      });
    } catch (error) {
      show({ message: errorText(error), tone: 'error' });
    }
  }

  async function remove(user: ChatUser) {
    setBusy(true);
    try {
      await api(`${base}/members/${encodeURIComponent(user.id)}`, { method: 'DELETE' });
      setMembers((current) => current?.filter((member) => member.user.id !== user.id) ?? null);
      setRemoving(null);
      focusSoon(paneBack);
    } catch (error) {
      show({ message: errorText(error), tone: 'error' });
    } finally {
      setBusy(false);
    }
  }

  async function message(user: ChatUser) {
    try {
      navigate(await openConversation(user.id));
    } catch (error) {
      show({ message: conversationErrorText(error), tone: 'error' });
    }
  }

  function entriesFor(member: Member): MenuEntry[] {
    const entries: MenuEntry[] = [
      {
        kind: 'link',
        to: paths.cinema(member.user.username),
        label: 'View cinema',
        icon: 'theaters',
      },
    ];
    if (matched.has(member.user.id)) {
      entries.push({
        kind: 'button',
        label: 'Message',
        icon: 'chat_bubble',
        onSelect: () => void message(member.user),
      });
    }
    if (owner && member.role !== 'owner') {
      entries.push(
        member.role === 'moderator'
          ? {
              kind: 'button',
              label: 'Dismiss as room moderator',
              icon: 'remove_moderator',
              onSelect: () => void setRole(member.user, 'member'),
            }
          : {
              kind: 'button',
              label: 'Appoint as room moderator',
              icon: 'add_moderator',
              onSelect: () => void setRole(member.user, 'moderator'),
            },
      );
    }
    const removable =
      member.role !== 'owner' && (owner || (room.role === 'moderator' && member.role === 'member'));
    if (removable) {
      entries.push({ kind: 'separator', key: 'remove' });
      entries.push({
        kind: 'button',
        label: 'Remove from room',
        icon: 'person_remove',
        danger: true,
        onSelect: () => setRemoving(member.user),
      });
    }
    return entries;
  }

  const sections: [string, Member[]][] = [
    ['Owner', (members ?? []).filter((member) => member.role === 'owner')],
    ['Room moderators', (members ?? []).filter((member) => member.role === 'moderator')],
    ['Members', (members ?? []).filter((member) => member.role === 'member')],
  ];

  return (
    <div data-testid="W-CHAT-05" className="flex flex-col">
      <PaneHeader title="Members" onBack={() => onView('info')} onClose={() => onView(null)} />
      <p className="px-5 pt-4 pb-2 type-mono-s text-text-tertiary uppercase">
        {room.members} / {ROOM_LIMIT} members · You: {roleName(room.role)}
      </p>
      {members === null ? (
        <RowsLoading rows={3} />
      ) : (
        sections.map(
          ([title, list]) =>
            list.length > 0 && (
              <section key={title} aria-label={title}>
                <ul>
                  {list.map((member) => {
                    const self = member.user.id === me.id;
                    return (
                      <li
                        key={member.user.id}
                        data-testid={`W-CHAT-05.member-${member.user.id}`}
                        className="flex min-h-15 items-center gap-3 px-5 py-2"
                      >
                        <Avatar name={member.user.username} src={photoOf(member.user)} size="s" />
                        <span className="flex min-w-0 flex-1 flex-col">
                          <span className="flex min-w-0 items-center gap-1.5">
                            <UserLink
                              username={member.user.username}
                              className="min-w-0 truncate type-label-l hover:underline"
                            >
                              {member.user.username}
                            </UserLink>
                            {member.user.verified && <BlueTick size={14} />}
                            {self && (
                              <span className="shrink-0 type-body-m text-text-tertiary">(you)</span>
                            )}
                          </span>
                          {member.joined_at && (
                            <span className="type-body-m text-text-tertiary">
                              Since {shortDate(member.joined_at)}
                            </span>
                          )}
                        </span>
                        <RoleTag role={member.role} />
                        {!self && (
                          <Menu
                            label={`Actions for ${member.user.username}`}
                            button={<Icon name="more_horiz" size={20} />}
                            buttonClassName="grid size-10 place-items-center rounded-full text-text-secondary hover:bg-surface-2"
                            entries={entriesFor(member)}
                          />
                        )}
                      </li>
                    );
                  })}
                </ul>
              </section>
            ),
        )
      )}
      {removing && (
        <Confirmation
          title={`Remove ${removing.username} from ${name}?`}
          text="They can't rejoin until a moderator allows it."
          confirmLabel="Remove"
          destructive
          busy={busy}
          onCancel={() => setRemoving(null)}
          onConfirm={() => void remove(removing)}
        />
      )}
    </div>
  );
}

/** A code in eight boxes, as people read it out; one word for a screen reader (WSO-023). */
function CodeBoxes({ code }: { code: string }) {
  return (
    <span className="flex gap-1">
      <span className="sr-only">{code}</span>
      {[...code].map((letter, index) => (
        <span
          key={index}
          aria-hidden="true"
          className="grid h-10 w-7 place-items-center rounded-s bg-surface-2 font-mono type-title-l font-semibold"
        >
          {letter}
        </span>
      ))}
    </span>
  );
}

function InviteCodes({ room, onView }: PaneProps) {
  const base = roomPath(room.id);
  const [loaded, reload] = useApiData<Invite[]>(`${base}/invites`);
  const [codes, setCodes] = useState<Invite[] | null>(null);
  const [revoking, setRevoking] = useState<Invite | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const { show } = useToast();
  const list = codes ?? (loaded.status === 'ready' ? loaded.data : null);
  // Codes that no longer work (BG-CHAT-08); no answer or none: no section.
  const [earlier, reloadEarlier] = useApiData<EarlierInvite[]>(`${base}/earlier-invites`);
  const ended = earlier.status === 'ready' ? earlier.data : [];

  async function create() {
    setBusy(true);
    setError(null);
    try {
      const invite = await api<Invite>(`${base}/invites`, { method: 'POST' });
      setCodes([...(list ?? []), invite]);
    } catch (failure) {
      setError(
        failure instanceof ApiError && failure.status === 409
          ? failure.message
          : errorText(failure),
      );
    } finally {
      setBusy(false);
    }
  }

  async function revoke(invite: Invite) {
    const revoked = () => {
      setCodes((list ?? []).filter((item) => item.code !== invite.code));
      setRevoking(null);
      // It moves to Earlier codes, and its Revoke button is gone.
      reloadEarlier();
      focusSoon(paneBack);
    };
    setBusy(true);
    try {
      await api(`${base}/invites/${encodeURIComponent(invite.code)}`, { method: 'DELETE' });
      revoked();
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 404) revoked();
      else show({ message: errorText(failure), tone: 'error' });
    } finally {
      setBusy(false);
    }
  }

  function copy(code: string) {
    navigator.clipboard
      ?.writeText(code)
      .then(() => show({ message: 'Code copied' }))
      .catch(() => show({ message: "Couldn't copy the code.", tone: 'error' }));
  }

  return (
    <div data-testid="W-CHAT-04" className="flex flex-col">
      <PaneHeader title="Invite codes" onBack={() => onView('info')} onClose={() => onView(null)} />
      <p className="px-5 pt-4 type-body-m text-text-secondary">
        Share a code with people you want in the room. Codes work for 7 days. Owner and room
        moderators can make and revoke them.
      </p>
      <div className="flex flex-col gap-3 p-5">
        {loaded.status === 'failed' && !list ? (
          <ErrorState title="Couldn't load the codes." onRetry={reload} />
        ) : !list ? (
          <RowsLoading rows={1} />
        ) : (
          list.map((invite, index) => (
            <div
              key={invite.code}
              data-testid={`W-CHAT-04.code-${invite.code}`}
              className="flex flex-col items-center gap-3 rounded-l bg-surface-0 p-4 text-center"
            >
              <span className="type-mono-s text-success-text uppercase">Active code</span>
              <CodeBoxes code={invite.code} />
              <span className="type-body-m text-text-secondary">
                {validFor(invite.expires_at)} · until {longDate(invite.expires_at)}
              </span>
              <Button
                // One red button on the pane: the first code's.
                variant={index === 0 ? 'primary' : 'secondary'}
                size="s"
                icon="content_copy"
                fullWidth
                onClick={() => copy(invite.code)}
              >
                Copy
              </Button>
              <Button
                variant="ghost"
                size="s"
                icon="link_off"
                className="text-text-secondary"
                onClick={() => setRevoking(invite)}
              >
                Revoke
              </Button>
            </div>
          ))
        )}
        {error && (
          <p role="alert" className="type-body-m text-danger-text">
            {error}
          </p>
        )}
        <Button
          variant="outline"
          icon="add"
          loading={busy && !revoking}
          onClick={() => void create()}
        >
          Create new code
        </Button>
        {ended.length > 0 && (
          <section data-testid="W-CHAT-04.earlier" aria-label="Earlier codes" className="pt-2">
            <h3 className="pb-1 type-mono-s text-text-tertiary uppercase">Earlier codes</h3>
            <ul>
              {ended.map((invite) => (
                <li
                  key={invite.code}
                  data-testid={`W-CHAT-04.earlier-${invite.code}`}
                  className="flex min-h-14 items-center justify-between gap-3 border-b border-surface-3"
                >
                  <del className="font-mono type-label-l tracking-[0.1em] text-text-tertiary">
                    {invite.code}
                  </del>
                  <span className="type-body-m text-text-tertiary">
                    {invite.ended === 'revoked' ? 'Revoked' : 'Expired'}{' '}
                    {shortDate(invite.ended_at)}
                  </span>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>
      {revoking && (
        <Confirmation
          title="Revoke this code?"
          text="People who haven't joined yet can't use it."
          confirmLabel="Revoke"
          destructive
          busy={busy}
          onCancel={() => setRevoking(null)}
          onConfirm={() => void revoke(revoking)}
        />
      )}
    </div>
  );
}

function Removed({ room, me, onView }: PaneProps) {
  const base = roomPath(room.id);
  const [loaded, reload] = useApiData<Schemas['RemovalView'][]>(`${base}/removals`);
  const [allowed, setAllowed] = useState<Set<string>>(() => new Set());
  const { show } = useToast();

  /** Their row is gone, and the button with it. */
  const taken = (id: string) => {
    setAllowed((current) => new Set(current).add(id));
    focusSoon(paneBack);
  };

  async function allow(user: ChatUser) {
    try {
      await api(`${base}/removals/${encodeURIComponent(user.id)}`, { method: 'DELETE' });
      taken(user.id);
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) {
        taken(user.id);
      } else show({ message: errorText(error), tone: 'error' });
    }
  }

  const people =
    loaded.status === 'ready'
      ? loaded.data.filter((removal) => !allowed.has(removal.user.id))
      : null;

  return (
    <div data-testid="W-CHAT-05.removed" className="flex flex-col">
      <PaneHeader
        title="Removed users"
        onBack={() => onView('info')}
        onClose={() => onView(null)}
      />
      <p className="px-5 pt-4 pb-2 type-body-m text-text-secondary">
        Removed people can't rejoin, even with a code, until you allow it.
      </p>
      {loaded.status === 'failed' ? (
        <div className="p-5">
          <ErrorState title="Couldn't load removed users." onRetry={reload} />
        </div>
      ) : !people ? (
        <RowsLoading rows={2} />
      ) : people.length === 0 ? (
        <p className="px-5 py-6 text-center type-body-m text-text-tertiary">Nobody is removed.</p>
      ) : (
        <ul>
          {people.map((removal) => {
            const user = removal.user;
            return (
              <li
                key={user.id}
                data-testid={`W-CHAT-05.removed-${user.id}`}
                className="flex min-h-15 items-center gap-3 px-5 py-2"
              >
                <Avatar name={user.username} src={photoOf(user)} size="s" />
                <span className="flex min-w-0 flex-1 flex-col">
                  <UserLink
                    username={user.username}
                    className="min-w-0 truncate type-label-l hover:underline"
                  >
                    {user.username}
                  </UserLink>
                  <span className="type-body-m text-text-tertiary">
                    {removedText(removal, me.id)}
                  </span>
                </span>
                <Button
                  variant="secondary"
                  size="s"
                  aria-label={`Allow ${user.username} to rejoin`}
                  onClick={() => void allow(user)}
                >
                  Allow to rejoin
                </Button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
