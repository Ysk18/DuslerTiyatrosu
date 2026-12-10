import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import {
  type MyRoom,
  type RoomDetails,
  kindLabel,
  roomName,
  roomPath,
  useApiData,
} from './data.ts';
import { LoadFailed, Loading, NothingHere, Tick } from './parts.tsx';
import Timeline from './Timeline.tsx';
import { buttonStyles } from './styles.ts';

interface Props {
  roomId: string;
  /** The room's row in the list, for the other user of a private conversation. */
  row: MyRoom | undefined;
  meId: string;
  /** Called after the room was marked read, so the list's counters follow. */
  onRead: () => void;
}

/** The open room: its timeline and, beside it, its info pane (W-CHAT-07). */
export default function RoomPane({ roomId, row, meId, onRead }: Props) {
  const [details, reload] = useApiData<RoomDetails>(roomPath(roomId));
  const [infoOpen, setInfoOpen] = useState(false);
  // The room the viewer was removed from while it was open: its plans link goes, as New… does
  // in the app (#209 review). Kept per room, so another room starts with the link.
  const [removedFrom, setRemovedFrom] = useState<string | null>(null);
  const removed = removedFrom === roomId;
  const ready = details.status === 'ready';

  // Opening the room marks it read (FR-11.14).
  useEffect(() => {
    if (!ready) return;
    api(roomPath(roomId, '/read'), { method: 'POST' })
      .then(onRead)
      .catch(() => {});
  }, [ready, roomId, onRead]);

  if (details.status === 'loading') return <Loading />;
  if (details.status === 'failed') {
    return details.error.status === 404 ? <NothingHere /> : <LoadFailed retry={reload} />;
  }
  const room = details.data;
  const name = roomName({ name: room.name, other: row?.other });

  return (
    <div className="relative grid flex-1 xl:grid-cols-[1fr_18rem]">
      <section aria-label={`Timeline of ${name}`} className="flex min-w-0 flex-col">
        <header className="flex items-center gap-2 border-b border-neutral-800 p-3">
          <h1 className="flex flex-1 items-center gap-1 truncate text-lg font-bold">
            {name}
            {row?.other?.verified && <Tick />}
          </h1>
          {/* The room's Movie Nights and Film Events, and New… (W-NIGHT-02). */}
          {!removed && (
            <Link
              to={`/rooms/${encodeURIComponent(roomId)}/plans`}
              data-testid="W-NIGHT-02.open"
              className={buttonStyles.quiet}
            >
              Nights and events
            </Link>
          )}
          <button
            type="button"
            className={`${buttonStyles.quiet} xl:hidden`}
            aria-expanded={infoOpen}
            aria-controls="room-info"
            onClick={() => setInfoOpen((open) => !open)}
          >
            Room info
          </button>
        </header>
        {/* A new room starts a new timeline: no answer of the previous one can land in it. */}
        <Timeline
          key={roomId}
          roomId={roomId}
          role={room.role}
          meId={meId}
          onRemoved={() => setRemovedFrom(roomId)}
        />
      </section>
      <aside
        id="room-info"
        aria-label="Room info"
        className={`${infoOpen ? 'absolute inset-y-0 right-0 w-72' : 'hidden'} flex-col gap-2 border-l border-neutral-800 bg-neutral-950 p-4 xl:static xl:flex xl:w-auto`}
      >
        <h2 className="flex items-center gap-1 text-lg font-bold">
          {name}
          {row?.other?.verified && <Tick />}
        </h2>
        {room.description && <p className="text-sm text-neutral-300">{room.description}</p>}
        <p className="text-sm text-neutral-400">
          {room.kind === 'direct'
            ? kindLabel(room.kind)
            : `${kindLabel(room.kind)} · ${room.members} ${room.members === 1 ? 'member' : 'members'}`}
        </p>
        {room.role === 'owner' && <p className="text-sm">You own this room</p>}
        {room.role === 'moderator' && <p className="text-sm">You're a room moderator</p>}
      </aside>
    </div>
  );
}
