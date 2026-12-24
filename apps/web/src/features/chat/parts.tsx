import { type ReactNode, useState } from 'react';
import { paths } from '../../app/paths.ts';
import { roomsChanged } from '../../app/roomsUnread.ts';
import {
  Avatar,
  Button,
  ButtonLink,
  cx,
  Icon,
  Skeleton,
  Switch,
  useToast,
} from '../../design/index.ts';
import { avatarColour } from '../../design/labels.ts';
import type { ChatUser, RoomKind, RoomRole } from './data.ts';
import { roleBadge, roomInitials, setRoomMuted } from './data.ts';
import { useProfilePhoto } from '../../api/useProfilePhoto.ts';

/** A chat user's avatar: the photo read with the session (#482, shared per photo), else the initials. */
export function ChatAvatar({
  user,
  name = user?.username ?? ' ',
  size,
}: {
  user: Pick<ChatUser, 'username' | 'photo_version'> | null | undefined;
  name?: string;
  size: 's' | 'm' | 'l';
}) {
  return (
    <Avatar
      name={name}
      src={useProfilePhoto(user?.username ?? '', user?.photo_version)}
      size={size}
    />
  );
}

/** A room's tile: its initials in white on its own colour (WSO-015), square with soft corners. */
export function RoomTile({
  id,
  name,
  size = 'm',
}: {
  id: string;
  name: string;
  size?: 's' | 'm' | 'xl' | 'l';
}) {
  return (
    <span
      aria-hidden="true"
      className={cx(
        'grid shrink-0 place-items-center font-semibold text-accent-on-fill',
        size === 'l'
          ? 'size-18 rounded-l type-display-m'
          : size === 'xl'
            ? 'size-14 rounded-m type-title-m'
            : size === 'm'
              ? 'size-11 rounded-m type-label-l'
              : 'size-10 rounded-m type-label-m',
      )}
      style={{ backgroundColor: avatarColour(id) }}
    >
      {size === 'l' ? null : roomInitials(name)}
    </span>
  );
}

/** The tile of a row: the room's, or the other person's avatar (their photo) in a conversation. */
export function RowTile({
  id,
  kind,
  name,
  photo = null,
}: {
  id: string;
  kind: RoomKind;
  name: string;
  photo?: string | null;
}) {
  return kind === 'direct' ? (
    <Avatar name={name} src={photo} size="m" />
  ) : (
    <RoomTile id={id} name={name} />
  );
}

/** The lock, globe or person before a name (the room's kind). */
export function KindIcon({ kind, className }: { kind: RoomKind; className?: string }) {
  const name = kind === 'public' ? 'public' : kind === 'private' ? 'lock' : 'person';
  const label =
    kind === 'public'
      ? 'Public room'
      : kind === 'private'
        ? 'Private room'
        : 'Private conversation';
  return (
    <>
      <Icon name={name} size={16} className={cx('shrink-0 text-text-tertiary', className)} />
      <span className="sr-only">{label}, </span>
    </>
  );
}

/** An unread counter (a red pill; grey for a muted room, BG-CHAT-12). */
export function Unread({
  count,
  testId,
  muted = false,
}: {
  count: number;
  testId?: string;
  muted?: boolean;
}) {
  if (count <= 0) return null;
  return (
    <span
      data-testid={testId}
      aria-label={`${count} unread${muted ? ', muted' : ''}`}
      className={cx(
        'grid h-5 min-w-5 place-items-center rounded-full px-1.5 type-label-m font-bold',
        muted ? 'bg-surface-3 text-text-secondary' : 'bg-accent-fill text-accent-on-fill',
      )}
    >
      {count > 99 ? '99+' : count}
    </span>
  );
}

/** "OWNER", "ROOM MOD": a member's role in this room. */
export function RoleTag({ role }: { role: RoomRole }) {
  const text = roleBadge(role);
  if (!text) return null;
  return (
    <span
      className={cx(
        'inline-flex h-5 shrink-0 items-center rounded-xs border px-1.5 type-mono-s uppercase',
        role === 'owner'
          ? 'border-warning-text text-warning-text'
          : 'border-outline-strong text-text-secondary',
      )}
    >
      {text}
    </span>
  );
}

/** The header of the right pane: a back arrow (to Room info), the title and ✕. */
export function PaneHeader({
  title,
  onBack,
  onClose,
  closeLabel = 'Close',
}: {
  title: string;
  onBack?: () => void;
  onClose?: () => void;
  closeLabel?: string;
}) {
  return (
    <div className="flex h-16 shrink-0 items-center gap-2 border-b border-surface-3 px-4">
      {onBack && (
        <Button
          variant="ghost"
          size="s"
          icon="arrow_back"
          label="Back"
          testId="W-CHAT-07.pane-back"
          onClick={onBack}
        />
      )}
      <h2 className="min-w-0 flex-1 truncate type-display-s">{title}</h2>
      {onClose && (
        <Button variant="ghost" size="s" icon="close" label={closeLabel} onClick={onClose} />
      )}
    </div>
  );
}

/** A row of the Room info list: icon, label, a count on the right and a chevron. */
export function InfoRow({
  icon,
  label,
  meta,
  onClick,
  danger = false,
  opens = !danger,
  on,
  testId,
}: {
  icon: string;
  label: string;
  meta?: ReactNode;
  onClick: () => void;
  danger?: boolean;
  /** Opens another page of the pane or of the app: a chevron. */
  opens?: boolean;
  /** The row is a switch ("Mute counters"): its state, with `meta` as its word. */
  on?: boolean;
  testId?: string;
}) {
  return (
    <button
      type="button"
      role={on === undefined ? undefined : 'switch'}
      aria-checked={on}
      aria-label={on === undefined ? undefined : label}
      data-testid={testId}
      onClick={onClick}
      className={cx(
        'flex min-h-13 w-full items-center gap-3 border-b border-surface-1 px-4 text-left type-label-l last:border-b-0 hover:bg-surface-2',
        danger ? 'text-danger-text' : 'text-text-primary',
      )}
    >
      <Icon name={icon} size={20} />
      <span className="min-w-0 flex-1 truncate">{label}</span>
      {meta !== undefined && <span className="type-mono-s text-text-tertiary">{meta}</span>}
      {opens && <Icon name="chevron_right" size={20} className="text-text-tertiary" />}
    </button>
  );
}

/** Skeleton rows while a list loads. */
export function RowsLoading({ rows = 4 }: { rows?: number }) {
  return (
    <div aria-busy="true" aria-label="Loading" className="flex flex-col gap-3 px-3 py-2">
      {Array.from({ length: rows }, (_, index) => (
        <div key={index} className="flex items-center gap-3">
          <Skeleton shape="row" className="size-11" />
          <div className="flex flex-1 flex-col gap-2">
            <Skeleton shape="line" className="h-4 w-2/3" />
            <Skeleton shape="line" className="h-3 w-1/2" />
          </div>
        </div>
      ))}
    </div>
  );
}

/** The in-page Not found (W-SYSTEM-01.room-disappeared): never says why. */
export function RoomGone() {
  return (
    <div
      data-testid="W-SYSTEM-01"
      className="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-12 text-center"
    >
      <span
        aria-hidden="true"
        className="type-display-xl text-[length:calc(var(--text-display-xl)*2)] leading-none text-outline-subtle"
      >
        404
      </span>
      <h2 className="type-display-m">Nothing here</h2>
      <p className="max-w-80 type-body-m text-text-secondary">
        This page doesn't exist, or it's no longer available.
      </p>
      <ButtonLink to={paths.chat()} variant="outline" size="s" className="mt-1">
        Back to Rooms
      </ButtonLink>
    </div>
  );
}

/** A quiet text action in the danger colour (Revoke, Block): the ghost Button keeps its own text colour. */
export function DangerButton({
  icon,
  children,
  onClick,
  className,
}: {
  icon?: string;
  children: ReactNode;
  onClick: () => void;
  className?: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cx(
        'inline-flex h-10 items-center gap-2 rounded-m px-3 type-label-l text-danger-text hover:bg-danger-container',
        className,
      )}
    >
      {icon && <Icon name={icon} size={20} />}
      {children}
    </button>
  );
}

/**
 * "Mute counters" (BG-CHAT-12, frame M-CHAT-07.owner): the room's unread count stays out of
 * every total (the Rooms badge, the tabs); live messages still arrive.
 */
function useMute(roomId: string, onChanged: (muted: boolean) => void) {
  const [busy, setBusy] = useState(false);
  const { show } = useToast();
  return async function change(next: boolean) {
    if (busy) return;
    setBusy(true);
    try {
      await setRoomMuted(roomId, next);
      onChanged(next);
      roomsChanged();
    } catch {
      show({ message: "Couldn't change that. Try again.", tone: 'error' });
    } finally {
      setBusy(false);
    }
  };
}

interface MuteProps {
  roomId: string;
  muted: boolean;
  onChanged: (muted: boolean) => void;
  testId: string;
}

/** Mute counters as a switch (the cinema pane of a conversation). */
export function MuteSwitch({ roomId, muted, onChanged, testId }: MuteProps) {
  const change = useMute(roomId, onChanged);
  return (
    <Switch
      label="Mute counters"
      description="Unread messages here stay out of your totals."
      checked={muted}
      onChange={(next) => void change(next)}
      testId={testId}
    />
  );
}

/** Mute counters as a row of the Room info list, "OFF" or "ON" at its end (W-CHAT-07). */
export function MuteRow({ roomId, muted, onChanged, testId }: MuteProps) {
  const change = useMute(roomId, onChanged);
  return (
    <InfoRow
      icon="notifications_off"
      label="Mute counters"
      meta={muted ? 'On' : 'Off'}
      on={muted}
      opens={false}
      onClick={() => void change(!muted)}
      testId={testId}
    />
  );
}
