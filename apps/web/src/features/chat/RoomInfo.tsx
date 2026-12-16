import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import BlockDialog from '../identity/BlockDialog.tsx';
import ReportDialog from '../identity/ReportDialog.tsx';
import Dialog from './Dialog.tsx';
import {
  type ChatUser,
  ROOM_DESCRIPTION_MAX,
  ROOM_NAME_MAX,
  ROOM_NAME_MIN,
  type RoomDetails,
  type RoomRole,
  errorText,
  kindLabel,
  roomPath,
  useApiData,
} from './data.ts';
import { LoadFailed, Loading, Tick, UserName } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

type Member = Schemas['MemberView'];
type Invite = Schemas['Invite'];

/** Removed users come in pages of this size (`REMOVALS_PAGE`). */
const REMOVALS_PAGE = 50;

interface Props {
  room: RoomDetails;
  name: string;
  /** The other user of a private conversation. */
  other: ChatUser | null | undefined;
  meId: string;
  onEdited: (room: RoomDetails) => void;
  onLeft: () => void;
  /** The viewer blocked the other user of a private conversation. */
  onBlocked: (username: string) => void;
}

/** The right pane of W-CHAT-07: the room, its members, removals and invite codes (W-CHAT-04, W-CHAT-05). */
export default function RoomInfo({ room, name, other, meId, onEdited, onLeft, onBlocked }: Props) {
  const direct = room.kind === 'direct';
  const moderates = room.role === 'owner' || room.role === 'moderator';
  const [members, reloadMembers] = useApiData<Member[]>(
    direct ? null : roomPath(room.id, '/members'),
  );
  // The loaded member list is newer than the room's count after a removal or a leave.
  const count = members.status === 'ready' ? members.data.length : room.members;
  const [editing, setEditing] = useState(false);
  // Bumped after a removal or an allow, so the removed users are read again from page 0.
  const [removalsVersion, setRemovalsVersion] = useState(0);

  return (
    <div className="flex flex-col gap-4">
      {editing ? (
        <EditRoom
          room={room}
          onSaved={(saved) => {
            setEditing(false);
            onEdited(saved);
          }}
          onCancel={() => setEditing(false)}
        />
      ) : (
        <div className="flex flex-col gap-2">
          <h2 className="flex items-center gap-1 text-lg font-bold">
            {name}
            {other?.verified && <Tick />}
          </h2>
          {room.description && <p className="text-sm text-neutral-300">{room.description}</p>}
          <p className="text-sm text-neutral-400">
            {direct
              ? kindLabel(room.kind)
              : `${kindLabel(room.kind)} · ${count} ${count === 1 ? 'member' : 'members'}`}
          </p>
          {room.role === 'owner' && !direct && <p className="text-sm">You own this room</p>}
          {room.role === 'moderator' && <p className="text-sm">You're a room moderator</p>}
          {room.role === 'owner' && !direct && (
            <button
              type="button"
              className={`${buttonStyles.secondary} self-start`}
              onClick={() => setEditing(true)}
            >
              Edit room
            </button>
          )}
        </div>
      )}

      {!direct && (
        <section aria-labelledby="members-title" className="flex flex-col gap-2">
          <h3 id="members-title" className="font-semibold">
            Members
          </h3>
          {members.status === 'loading' && <Loading />}
          {members.status === 'failed' && <LoadFailed retry={reloadMembers} />}
          {members.status === 'ready' && (
            <Members
              room={room}
              roomName={name}
              members={members.data}
              meId={meId}
              onChanged={reloadMembers}
              onRemoved={() => {
                reloadMembers();
                setRemovalsVersion((v) => v + 1);
              }}
            />
          )}
        </section>
      )}

      {!direct && moderates && (
        <Removals
          key={removalsVersion}
          roomId={room.id}
          onAllowed={() => setRemovalsVersion((v) => v + 1)}
        />
      )}
      {room.kind === 'private' && moderates && <Invites roomId={room.id} roomName={name} />}

      {!direct && members.status === 'ready' && (
        <Leave room={room} roomName={name} members={members.data} meId={meId} onLeft={onLeft} />
      )}
      <Safety room={room} name={name} other={other} onBlocked={onBlocked} />
    </div>
  );
}

/**
 * Report and Block (FR-02.11, design W-CHAT-07 info links): "Report room" for anyone but its
 * owner; in a private conversation "Report @name" and "Block @name" for the other user. Rooms
 * are reported, never blocked.
 */
function Safety({
  room,
  name,
  other,
  onBlocked,
}: {
  room: RoomDetails;
  name: string;
  other: ChatUser | null | undefined;
  onBlocked: (username: string) => void;
}) {
  const [open, setOpen] = useState<'report' | 'block' | null>(null);
  const close = () => setOpen(null);

  if (room.kind === 'direct') {
    if (!other) return null;
    return (
      <div className="flex flex-col items-start gap-2">
        <button
          type="button"
          className={buttonStyles.quiet}
          onClick={() => setOpen('report')}
          data-testid="W-CHAT-07.report-user"
        >
          Report @{other.username}
        </button>
        <button
          type="button"
          className={buttonStyles.danger}
          onClick={() => setOpen('block')}
          data-testid="W-CHAT-07.block-user"
        >
          Block @{other.username}
        </button>
        {open === 'report' && (
          <ReportDialog
            target={{ kind: 'user', id: other.id }}
            username={other.username}
            blockable={{ id: other.id, username: other.username }}
            onClose={close}
            onBlocked={onBlocked}
          />
        )}
        {open === 'block' && (
          <BlockDialog
            user={{ id: other.id, username: other.username }}
            onClose={close}
            onBlocked={onBlocked}
          />
        )}
      </div>
    );
  }

  if (room.role === 'owner') return null;
  return (
    <div className="flex flex-col items-start gap-2">
      <button
        type="button"
        className={buttonStyles.quiet}
        onClick={() => setOpen('report')}
        data-testid="W-CHAT-07.report-room"
      >
        Report room
      </button>
      {open === 'report' && (
        <ReportDialog target={{ kind: 'room', id: room.id }} context={name} onClose={close} />
      )}
    </div>
  );
}

function roleLabel(role: RoomRole): string | null {
  if (role === 'owner') return 'Owner';
  if (role === 'moderator') return 'Room moderator';
  return null;
}

/** Who may remove whom (FR-11.5): the owner anyone but themselves, a room moderator members. */
function canRemove(viewer: RoomRole, target: RoomRole): boolean {
  if (viewer === 'owner') return target !== 'owner';
  if (viewer === 'moderator') return target === 'member';
  return false;
}

function Members({
  room,
  roomName,
  members,
  meId,
  onChanged,
  onRemoved,
}: {
  room: RoomDetails;
  roomName: string;
  members: Member[];
  meId: string;
  onChanged: () => void;
  onRemoved: () => void;
}) {
  const [removing, setRemoving] = useState<ChatUser | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function setRole(user: ChatUser, role: RoomRole) {
    setError(null);
    try {
      await api(roomPath(room.id, `/members/${encodeURIComponent(user.id)}/role`), {
        method: 'PUT',
        body: { role },
      });
      onChanged();
    } catch (failure) {
      setError(errorText(failure));
    }
  }

  async function remove(user: ChatUser) {
    setRemoving(null);
    setError(null);
    try {
      await api(roomPath(room.id, `/members/${encodeURIComponent(user.id)}`), { method: 'DELETE' });
      onRemoved();
    } catch (failure) {
      setError(errorText(failure));
    }
  }

  return (
    <>
      <ul aria-label="Members" className="flex flex-col gap-1">
        {members.map(({ user, role }) => {
          const self = user.id === meId;
          const label = roleLabel(role);
          return (
            <li key={user.id} className="flex flex-wrap items-center gap-2 text-sm">
              <UserName user={user} />
              {self && <span className="text-neutral-400">(you)</span>}
              {label && <span className="text-xs text-amber-300">{label}</span>}
              {!self && (
                <span className="ml-auto flex gap-1">
                  {room.role === 'owner' && role === 'member' && (
                    <button
                      type="button"
                      className={buttonStyles.quiet}
                      aria-label={`Make ${user.username} a room moderator`}
                      onClick={() => setRole(user, 'moderator')}
                    >
                      Make moderator
                    </button>
                  )}
                  {room.role === 'owner' && role === 'moderator' && (
                    <button
                      type="button"
                      className={buttonStyles.quiet}
                      aria-label={`Take the room moderator role from ${user.username}`}
                      onClick={() => setRole(user, 'member')}
                    >
                      Remove role
                    </button>
                  )}
                  {canRemove(room.role, role) && (
                    <button
                      type="button"
                      className={buttonStyles.quiet}
                      aria-label={`Remove ${user.username}`}
                      onClick={() => setRemoving(user)}
                    >
                      Remove
                    </button>
                  )}
                </span>
              )}
            </li>
          );
        })}
      </ul>
      {error && (
        <p role="alert" className="text-sm text-rose-300">
          {error}
        </p>
      )}
      {removing && (
        <Dialog
          title={`Remove ${removing.username} from ${roomName}?`}
          onClose={() => setRemoving(null)}
        >
          <p>They can't rejoin until a moderator allows it.</p>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              className={buttonStyles.secondary}
              onClick={() => setRemoving(null)}
            >
              Cancel
            </button>
            <button type="button" className={buttonStyles.danger} onClick={() => remove(removing)}>
              Remove
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}

/**
 * Removed users, 50 per page; the owner or a room moderator allows them back (FR-11.5). After an
 * allow the parent remounts this list from page 0: offset pages shift once a user leaves them.
 */
function Removals({ roomId, onAllowed }: { roomId: string; onAllowed: () => void }) {
  const [users, setUsers] = useState<ChatUser[] | null>(null);
  const [page, setPage] = useState(0);
  const [more, setMore] = useState(false);
  const [loadFailed, setLoadFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['RemovalView'][]>(roomPath(roomId, `/removals?page=${page}`), {
      signal: controller.signal,
    })
      .then((removals) => {
        const found = removals.map((removal) => removal.user);
        setLoadFailed(false);
        setUsers((current) => (page === 0 ? found : [...(current ?? []), ...found]));
        setMore(found.length === REMOVALS_PAGE);
      })
      .catch(() => {
        if (!controller.signal.aborted) setLoadFailed(true);
      });
    return () => controller.abort();
  }, [roomId, page, attempt]);

  async function allow(user: ChatUser) {
    setError(null);
    try {
      await api(roomPath(roomId, `/removals/${encodeURIComponent(user.id)}`), {
        method: 'DELETE',
      });
      onAllowed();
    } catch (failure) {
      setError(errorText(failure));
    }
  }

  return (
    <section aria-labelledby="removals-title" className="flex flex-col gap-2">
      <h3 id="removals-title" className="font-semibold">
        Removed users
      </h3>
      {users === null && !loadFailed && <Loading />}
      {loadFailed && <LoadFailed retry={() => setAttempt((n) => n + 1)} />}
      {users?.length === 0 && <p className="text-sm text-neutral-400">Nobody was removed.</p>}
      {users && users.length > 0 && (
        <ul aria-label="Removed users" className="flex flex-col gap-1">
          {users.map((user) => (
            <li key={user.id} className="flex items-center gap-2 text-sm">
              <UserName user={user} />
              <button
                type="button"
                className={`${buttonStyles.quiet} ml-auto`}
                aria-label={`Allow ${user.username} back`}
                onClick={() => allow(user)}
              >
                Allow back
              </button>
            </li>
          ))}
        </ul>
      )}
      {more && (
        <button type="button" className={buttonStyles.quiet} onClick={() => setPage((p) => p + 1)}>
          Load more
        </button>
      )}
      {error && (
        <p role="alert" className="text-sm text-rose-300">
          {error}
        </p>
      )}
    </section>
  );
}

/** W-CHAT-04: the invite codes of a private room (FR-11.3), at most 10 active. */
function Invites({ roomId, roomName }: { roomId: string; roomName: string }) {
  const [invites, reload] = useApiData<Invite[]>(roomPath(roomId, '/invites'));
  const [creating, setCreating] = useState(false);
  const [revoking, setRevoking] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 3000);
    return () => clearTimeout(timer);
  }, [copied]);

  async function create() {
    // One code per click: a double click must not use two of the 10 active codes.
    if (creating) return;
    setCreating(true);
    setError(null);
    try {
      await api(roomPath(roomId, '/invites'), { method: 'POST' });
      reload();
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setCreating(false);
    }
  }

  async function copy(code: string) {
    // Until deep links exist the share text carries the code (#56, question 10).
    const text = `Join "${roomName}" on Solaris: open Rooms, choose Join with code and enter ${code}.`;
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
    } catch {
      setError(`Couldn't copy. The code is ${code}.`);
    }
  }

  async function revoke(code: string) {
    setRevoking(null);
    setError(null);
    try {
      await api(roomPath(roomId, `/invites/${encodeURIComponent(code)}`), { method: 'DELETE' });
      reload();
    } catch (failure) {
      setError(errorText(failure));
    }
  }

  return (
    <section aria-labelledby="invites-title" className="flex flex-col gap-2">
      <div className="flex items-center gap-2">
        <h3 id="invites-title" className="font-semibold">
          Invite codes
        </h3>
        <button
          type="button"
          className={`${buttonStyles.secondary} ml-auto`}
          onClick={create}
          disabled={creating}
        >
          New code
        </button>
      </div>
      {invites.status === 'loading' && <Loading />}
      {invites.status === 'failed' && <LoadFailed retry={reload} />}
      {invites.status === 'ready' && invites.data.length === 0 && (
        <p className="text-sm text-neutral-400">No active codes.</p>
      )}
      {invites.status === 'ready' && invites.data.length > 0 && (
        <ul aria-label="Invite codes" className="flex flex-col gap-1">
          {invites.data.map((invite) => (
            <li key={invite.code} className="flex flex-wrap items-center gap-2 text-sm">
              <code className="font-mono tracking-widest">{invite.code}</code>
              <span className="text-xs text-neutral-400">
                until {new Date(invite.expires_at).toLocaleDateString()}
              </span>
              <span className="ml-auto flex gap-1">
                <button
                  type="button"
                  className={buttonStyles.quiet}
                  aria-label={`Copy ${invite.code}`}
                  onClick={() => copy(invite.code)}
                >
                  Copy
                </button>
                <button
                  type="button"
                  className={buttonStyles.quiet}
                  aria-label={`Revoke ${invite.code}`}
                  onClick={() => setRevoking(invite.code)}
                >
                  Revoke
                </button>
              </span>
            </li>
          ))}
        </ul>
      )}
      {copied && (
        <p role="status" className="text-sm text-emerald-300">
          Code copied
        </p>
      )}
      {error && (
        <p role="alert" className="text-sm text-rose-300">
          {error}
        </p>
      )}
      {revoking && (
        <Dialog title="Revoke this code?" onClose={() => setRevoking(null)}>
          <p>People who haven't joined yet can't use it.</p>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              className={buttonStyles.secondary}
              onClick={() => setRevoking(null)}
            >
              Cancel
            </button>
            <button type="button" className={buttonStyles.danger} onClick={() => revoke(revoking)}>
              Revoke
            </button>
          </div>
        </Dialog>
      )}
    </section>
  );
}

/**
 * What leaving means for the room (FR-11.7, `domain::next_owner`): the longest-standing room
 * moderator becomes the owner, else the longest-standing member; the last member closes it.
 */
function leaveText(room: RoomDetails, members: Member[], meId: string): string {
  const others = members.filter((member) => member.user.id !== meId);
  if (others.length === 0) return 'The room will be closed.';
  if (room.role !== 'owner') return "You'll stop getting its messages.";
  const moderator = others.find((member) => member.role === 'moderator');
  if (moderator) {
    return `${moderator.user.username} will become the owner, as the longest-standing room moderator.`;
  }
  return `${others[0].user.username} will become the owner, as the longest-standing member.`;
}

function Leave({
  room,
  roomName,
  members,
  meId,
  onLeft,
}: {
  room: RoomDetails;
  roomName: string;
  members: Member[];
  meId: string;
  onLeft: () => void;
}) {
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function leave() {
    setAsking(false);
    setError(null);
    try {
      await api(roomPath(room.id, '/leave'), { method: 'POST' });
      onLeft();
    } catch (failure) {
      setError(errorText(failure));
    }
  }

  return (
    <div className="flex flex-col gap-2">
      <button
        type="button"
        className={`${buttonStyles.secondary} self-start`}
        onClick={() => setAsking(true)}
      >
        Leave room
      </button>
      {error && (
        <p role="alert" className="text-sm text-rose-300">
          {error}
        </p>
      )}
      {asking && (
        <Dialog title={`Leave ${roomName}?`} onClose={() => setAsking(false)}>
          <p>{leaveText(room, members, meId)}</p>
          <div className="flex justify-end gap-2">
            <button
              type="button"
              className={buttonStyles.secondary}
              onClick={() => setAsking(false)}
            >
              Cancel
            </button>
            <button type="button" className={buttonStyles.danger} onClick={leave}>
              Leave
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}

/** The owner changes the name and description (FR-11.6). */
function EditRoom({
  room,
  onSaved,
  onCancel,
}: {
  room: RoomDetails;
  onSaved: (room: RoomDetails) => void;
  onCancel: () => void;
}) {
  const [name, setName] = useState(room.name ?? '');
  const [description, setDescription] = useState(room.description ?? '');
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    const length = [...trimmed].length;
    if (length < ROOM_NAME_MIN || length > ROOM_NAME_MAX) {
      setError(`A room name has ${ROOM_NAME_MIN} to ${ROOM_NAME_MAX} characters.`);
      return;
    }
    setSaving(true);
    setError(null);
    try {
      const saved = await api<RoomDetails>(roomPath(room.id), {
        method: 'PATCH',
        body: { name: trimmed, description: description.trim() || null },
      });
      onSaved(saved);
    } catch (failure) {
      setSaving(false);
      setError(
        failure instanceof ApiError && failure.status === 422
          ? `This name can't be used: ${failure.message}`
          : errorText(failure),
      );
    }
  }

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-2" noValidate>
      <label className="flex flex-col gap-1 text-sm">
        Name
        <input
          type="text"
          value={name}
          maxLength={ROOM_NAME_MAX}
          onChange={(event) => setName(event.target.value)}
          className={fieldStyle}
        />
      </label>
      <label className="flex flex-col gap-1 text-sm">
        Description
        <textarea
          rows={3}
          value={description}
          maxLength={ROOM_DESCRIPTION_MAX}
          onChange={(event) => setDescription(event.target.value)}
          className={fieldStyle}
        />
      </label>
      {error && (
        <p role="alert" className="text-sm text-rose-300">
          {error}
        </p>
      )}
      <div className="flex gap-2">
        <button type="submit" className={buttonStyles.primary} disabled={saving}>
          Save
        </button>
        <button type="button" className={buttonStyles.secondary} onClick={onCancel}>
          Cancel
        </button>
      </div>
    </form>
  );
}
