import { type FormEvent, useEffect, useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import {
  Avatar,
  BlueTick,
  Button,
  ButtonLink,
  cx,
  Dialog,
  EmptyState,
  ErrorState,
  Icon,
  Skeleton,
  TextField,
  UserLink,
  useToast,
} from '../../design/index.ts';
import {
  joinErrorText,
  PUBLIC_ROOMS_PAGE,
  type PublicRoom,
  ROOM_FULL,
  ROOM_LIMIT,
  roomPath,
  SEARCH_MAX,
} from './data.ts';
import { RoomTile } from './parts.tsx';
import { useRoomsContext } from './roomsContext.ts';

function publicPath(search: string, page: number) {
  const params = new URLSearchParams();
  if (search) params.set('search', search);
  if (page > 1) params.set('page', String(page));
  const query = params.toString();
  return `/api/rooms/public${query ? `?${query}` : ''}`;
}

/**
 * W-CHAT-02: the public rooms, sorted by members (the server's order), searched by name.
 * A room I am in opens directly; any other opens its preview (W-CHAT-08).
 */
export default function Discover() {
  const { rooms, phone } = useRoomsContext();
  const [params, setParams] = useSearchParams();
  const search = params.get('search')?.trim() ?? '';
  const [query, setQuery] = useState(search);
  const [pages, setPages] = useState<{ key: string; rooms: PublicRoom[]; more: boolean } | null>(
    null,
  );
  const [failed, setFailed] = useState(false);
  const [page, setPage] = useState(1);
  const [attempt, setAttempt] = useState(0);
  const [preview, setPreview] = useState<PublicRoom | null>(null);

  useEffect(() => {
    let live = true;
    api<PublicRoom[]>(publicPath(search, page))
      .then((found) => {
        if (!live) return;
        setFailed(false);
        setPages((current) => ({
          key: search,
          rooms: page > 1 && current?.key === search ? [...current.rooms, ...found] : found,
          more: found.length >= PUBLIC_ROOMS_PAGE,
        }));
      })
      .catch(() => live && setFailed(true));
    return () => {
      live = false;
    };
  }, [search, page, attempt]);

  function submit(event: FormEvent) {
    event.preventDefault();
    const words = query.trim();
    setPage(1);
    setParams(words ? { search: words } : {}, { replace: true });
  }

  const mine = new Set((rooms ?? []).map((room) => room.id));
  const shown = pages?.key === search ? pages.rooms : null;

  return (
    <div data-testid="W-CHAT-02" className="flex min-h-0 flex-1 flex-col overflow-y-auto">
      <div className="@container mx-auto flex w-full max-w-240 flex-col gap-5 px-4 py-6 tablet:px-8">
        <div className="flex items-center gap-2">
          {phone && (
            <ButtonLink
              to={paths.chat()}
              variant="ghost"
              size="s"
              icon="arrow_back"
              aria-label="All rooms"
              className="w-11 px-0"
            >
              {null}
            </ButtonLink>
          )}
          <h2 className="type-display-l max-tablet:type-display-m">Discover public rooms</h2>
        </div>
        <form role="search" onSubmit={submit} className="flex items-end gap-2">
          <div className="min-w-0 flex-1">
            <TextField
              label="Search public rooms"
              hideLabel
              icon="search"
              placeholder="Search public rooms"
              value={query}
              onChange={(value) => setQuery(value.slice(0, SEARCH_MAX))}
              testId="W-CHAT-02.search"
            />
          </div>
          <Button type="submit" variant="secondary" testId="W-CHAT-02.search-submit">
            Search
          </Button>
        </form>
        <p className="type-mono-s text-text-tertiary uppercase">Sorted by members</p>
        {failed && !shown ? (
          <ErrorState
            title="Couldn't load public rooms."
            onRetry={() => setAttempt((n) => n + 1)}
          />
        ) : !shown ? (
          <ul aria-busy="true" className="grid gap-3 @xl:grid-cols-2 @4xl:grid-cols-3">
            {[0, 1, 2].map((index) => (
              <li key={index}>
                <Skeleton shape="row" className="h-36" />
              </li>
            ))}
          </ul>
        ) : shown.length === 0 ? (
          <EmptyState
            icon="travel_explore"
            title={search ? `No public rooms for “${search}”` : 'No public rooms yet'}
            text="Try another name, or start a private room and invite people."
            action={
              <ButtonLink to={paths.newRoom()} variant="primary" size="s" icon="add">
                Create room
              </ButtonLink>
            }
          />
        ) : (
          <>
            {/* Columns follow the pane, not the window (RR-057). */}
            <ul className="grid gap-3 @xl:grid-cols-2 @4xl:grid-cols-3">
              {shown.map((room) => (
                <li key={room.id} className="min-w-0">
                  <RoomCard
                    room={room}
                    member={mine.has(room.id)}
                    onOpen={() => setPreview(room)}
                  />
                </li>
              ))}
            </ul>
            {pages?.more && (
              <Button
                variant="secondary"
                onClick={() => setPage((n) => n + 1)}
                className="self-center"
              >
                Show more
              </Button>
            )}
          </>
        )}
      </div>
      {preview && <RoomPreview room={preview} onClose={() => setPreview(null)} />}
    </div>
  );
}

function RoomCard({
  room,
  member,
  onOpen,
}: {
  room: PublicRoom;
  member: boolean;
  onOpen: () => void;
}) {
  const full = room.members >= ROOM_LIMIT;
  const body = (
    <>
      <span className="flex items-start gap-3">
        <RoomTile id={room.id} name={room.name} size="s" />
        <span className="line-clamp-3 min-w-0 flex-1 pt-1 type-title-m [overflow-wrap:anywhere]">
          {room.name}
        </span>
        <span
          className={cx(
            'shrink-0 rounded-full border px-2 py-0.5 type-mono-s normal-case',
            full
              ? 'border-warning-text text-warning-text'
              : 'border-outline-subtle text-text-secondary',
          )}
        >
          {room.members} / {ROOM_LIMIT}
        </span>
      </span>
      {room.description && (
        <span className="line-clamp-2 type-body-m text-text-secondary [overflow-wrap:anywhere]">
          {room.description}
        </span>
      )}
      {room.owner && (
        <span className="mt-auto flex items-center gap-1 type-label-m text-text-tertiary">
          <Avatar name={room.owner.username} size="xs" />
          <span className="truncate">{room.owner.username}</span>
          {room.owner.verified && <BlueTick size={14} />}
        </span>
      )}
    </>
  );
  const look =
    'flex h-full min-h-36 w-full flex-col gap-3 rounded-l border border-surface-3 bg-surface-1 p-4 text-left transition-colors duration-fast hover:border-outline-strong hover:bg-surface-2';
  return member ? (
    <Link to={paths.room(room.id)} data-testid={`W-CHAT-02.view-${room.id}`} className={look}>
      {body}
    </Link>
  ) : (
    <button
      type="button"
      data-testid={`W-CHAT-02.view-${room.id}`}
      aria-haspopup="dialog"
      onClick={onOpen}
      className={look}
    >
      {body}
    </button>
  );
}

/**
 * W-CHAT-08: a public room's preview; only members read its messages. Opened from Discover or
 * from the room's link (BG-CHAT-09); `onJoined` opens the room once joined.
 */
export function RoomPreview({
  room,
  onClose,
  onJoined,
}: {
  room: PublicRoom;
  onClose: () => void;
  onJoined?: () => void;
}) {
  const { reloadRooms } = useRoomsContext();
  const navigate = useNavigate();
  const { show } = useToast();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(room.members >= ROOM_LIMIT ? ROOM_FULL : null);
  const full = room.members >= ROOM_LIMIT || error === ROOM_FULL;

  async function join() {
    if (busy || full) return;
    setBusy(true);
    setError(null);
    try {
      await api(`${roomPath(room.id)}/join`, { method: 'POST' });
      reloadRooms();
      show({ message: 'You joined the room' });
      navigate(paths.room(room.id));
      onJoined?.();
    } catch (failure) {
      setError(joinErrorText(failure));
      setBusy(false);
    }
  }

  return (
    <Dialog
      title={room.name}
      onClose={onClose}
      testId="W-CHAT-08"
      actions={
        <>
          <Button variant="secondary" testId="W-CHAT-08.cancel" onClick={onClose}>
            {full ? 'Close' : 'Cancel'}
          </Button>
          <Button
            variant="primary"
            testId="W-CHAT-08.join"
            loading={busy}
            aria-disabled={full || undefined}
            onClick={() => void join()}
          >
            Join room
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-3">
        <p className="flex flex-wrap items-center gap-x-2 gap-y-1 type-body-m text-text-secondary">
          <Icon name="public" size={16} />
          <span>
            Public room · {room.members} / {ROOM_LIMIT} members
          </span>
          {room.owner && (
            <span className="flex items-center gap-1">
              · by
              <UserLink
                username={room.owner.username}
                className="text-text-primary hover:underline"
              >
                {room.owner.username}
              </UserLink>
              {room.owner.verified && <BlueTick size={14} />}
            </span>
          )}
        </p>
        <p className="type-body-l [overflow-wrap:anywhere]">
          {room.description ? `${room.description} ` : ''}Join to read and send messages.
        </p>
        {error && (
          <p
            role="alert"
            data-testid="W-CHAT-08.error"
            className="flex items-center gap-2 rounded-m bg-warning-container px-3 py-2 type-body-m text-warning-text"
          >
            <Icon name="group_off" size={18} />
            {error}
          </p>
        )}
      </div>
    </Dialog>
  );
}
