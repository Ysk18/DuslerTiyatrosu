import { useCallback, useEffect, useState } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import RoomInfo from './RoomInfo.tsx';
import {
  type MyRoom,
  type RoomDetails,
  roomName,
  roomPath,
  useApiData,
  useDebounced,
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
  /** Called after the viewer left the room. */
  onLeft: () => void;
  /** Called after the room's name or description changed, so the list shows them. */
  onChanged: () => void;
  /** Called after the viewer blocked someone here; `direct` when it closes the conversation. */
  onBlocked: (username: string, direct: boolean) => void;
}

/** Messages arriving close together mark the room read once. */
const READ_AFTER_MS = 500;

/** The open room: its timeline and, beside it, its info pane (W-CHAT-07). */
export default function RoomPane({
  roomId,
  row,
  meId,
  onRead,
  onLeft,
  onChanged,
  onBlocked,
}: Props) {
  const [details, reload] = useApiData<RoomDetails>(roomPath(roomId));
  const [infoOpen, setInfoOpen] = useState(false);
  // The owner's edit answers the changed room; it replaces the loaded one.
  const [edited, setEdited] = useState<RoomDetails | null>(null);
  // The room that ended for the viewer while it was open (removed, left on another device or
  // closed): its plans link goes, as New… does in the app (#209 review). Kept per room, so
  // another room starts with the link.
  const [endedIn, setEndedIn] = useState<string | null>(null);
  const ended = endedIn === roomId;
  const ready = details.status === 'ready';

  const markRead = useCallback(() => {
    api(roomPath(roomId, '/read'), { method: 'POST' })
      .then(onRead)
      .catch(() => {});
  }, [roomId, onRead]);
  // Opening the room marks it read (FR-11.14), and so does a message arriving while it is open.
  useEffect(() => {
    if (ready) markRead();
  }, [ready, markRead]);
  const markReadSoon = useDebounced(markRead, READ_AFTER_MS);

  if (details.status === 'loading') return <Loading />;
  if (details.status === 'failed') {
    return details.error.status === 404 ? <NothingHere /> : <LoadFailed retry={reload} />;
  }
  const room = edited ?? details.data;
  const name = roomName({ name: room.name, other: row?.other });
  const direct = room.kind === 'direct';
  const blocked = (username: string) => onBlocked(username, direct);

  return (
    <div className="relative grid flex-1 xl:grid-cols-[1fr_18rem]">
      <section aria-label={`Timeline of ${name}`} className="flex min-w-0 flex-col">
        <header className="flex items-center gap-2 border-b border-neutral-800 p-3">
          <h1
            className="flex flex-1 items-center gap-1 truncate font-sans text-base font-bold"
            data-testid="W-CHAT-07.room-name"
          >
            {name}
            {row?.other?.verified && <Tick />}
          </h1>
          {/* The room's Movie Nights and Film Events, and New… (W-NIGHT-02). */}
          {!ended && (
            <Link
              to={`/rooms/${encodeURIComponent(roomId)}/plans`}
              data-testid="W-CHAT-07.plans"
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
          reportContext={direct ? undefined : `In ${name}`}
          onIncoming={markReadSoon}
          onBlocked={blocked}
          onEnded={() => setEndedIn(roomId)}
        />
      </section>
      <aside
        id="room-info"
        aria-label="Room info"
        data-testid="W-CHAT-07.info"
        className={`${infoOpen ? 'absolute inset-y-0 right-0 w-72 overflow-y-auto' : 'hidden'} flex-col gap-2 border-l border-neutral-800 bg-neutral-950 p-4 xl:static xl:flex xl:w-auto`}
      >
        <RoomInfo
          room={room}
          name={name}
          other={row?.other}
          meId={meId}
          onEdited={(saved) => {
            setEdited(saved);
            onChanged();
          }}
          onLeft={onLeft}
          onBlocked={blocked}
        />
      </aside>
    </div>
  );
}
