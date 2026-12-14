import { Link } from 'react-router';
import { type MyRoom, kindLabel, roomName } from './data.ts';
import { Tick, Unread } from './parts.tsx';
import { buttonStyles } from './styles.ts';

export type Tab = 'rooms' | 'messages';

interface Props {
  rooms: MyRoom[];
  openId: string | undefined;
  tab: Tab;
  onTab: (tab: Tab) => void;
}

/** The left pane of W-CHAT-07: rooms and private conversations in two tabs (FR-11.14, FR-11.16). */
export default function RoomList({ rooms, openId, tab, onTab }: Props) {
  const groups: Record<Tab, MyRoom[]> = {
    rooms: rooms.filter((room) => room.kind !== 'direct'),
    messages: rooms.filter((room) => room.kind === 'direct'),
  };
  const shown = groups[tab];

  return (
    <div className="flex flex-col gap-3 p-3">
      <div className="flex flex-wrap gap-2">
        <Link
          to="/rooms/discover"
          className={buttonStyles.secondary}
          data-testid="W-CHAT-07.discover"
        >
          Discover public rooms
        </Link>
        <Link to="/rooms/join" className={buttonStyles.secondary} data-testid="W-CHAT-07.join-code">
          Join with code
        </Link>
        <Link to="/rooms/new" className={buttonStyles.primary} data-testid="W-CHAT-07.new-room">
          New room
        </Link>
      </div>

      <div role="tablist" aria-label="Rooms or conversations" className="flex gap-1">
        {(['rooms', 'messages'] as const).map((name) => {
          const label = name === 'rooms' ? 'Rooms' : 'Messages';
          const unread = groups[name].reduce((sum, room) => sum + room.unread, 0);
          return (
            <button
              key={name}
              type="button"
              role="tab"
              id={`tab-${name}`}
              data-testid={`W-CHAT-07.tab-${name}`}
              aria-selected={tab === name}
              aria-controls="room-list"
              aria-label={unread > 0 ? `${label}, ${unread} unread` : label}
              onClick={() => onTab(name)}
              className={`flex items-center gap-2 rounded px-3 py-1.5 text-sm ${
                tab === name ? 'bg-neutral-800 font-semibold' : 'text-neutral-400'
              }`}
            >
              {label}
              <Unread count={unread} />
            </button>
          );
        })}
      </div>

      <div id="room-list" role="tabpanel" aria-labelledby={`tab-${tab}`}>
        {shown.length === 0 ? (
          <Empty tab={tab} />
        ) : (
          <ul
            aria-label={tab === 'rooms' ? 'Your rooms' : 'Your conversations'}
            className="flex flex-col"
          >
            {shown.map((room) => (
              <li key={room.id}>
                <Link
                  to={`/rooms/${room.id}`}
                  data-testid={`W-CHAT-07.room-${room.id}`}
                  aria-current={room.id === openId ? 'page' : undefined}
                  className={`flex items-center gap-2 rounded px-2 py-2 hover:bg-neutral-900 ${
                    room.id === openId
                      ? 'bg-neutral-800 shadow-[inset_3px_0_0] shadow-rose-500'
                      : ''
                  }`}
                >
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span
                      className={`flex items-center gap-1 truncate ${room.unread > 0 ? 'font-bold' : 'font-semibold'}`}
                    >
                      {roomName(room)}
                      {room.other?.verified && <Tick />}
                    </span>
                    <span className="text-xs text-neutral-400">{kindLabel(room.kind)}</span>
                  </span>
                  <Unread count={room.unread} testId={`W-CHAT-07.room-${room.id}.unread`} />
                </Link>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

function Empty({ tab }: { tab: Tab }) {
  if (tab === 'messages') {
    return (
      <div className="flex flex-col gap-2 p-2">
        <p className="font-semibold">Nothing here yet</p>
        <p className="text-sm text-neutral-400">
          You can message people once you're matched.{' '}
          <Link to="/twins" className="text-rose-400 underline">
            Find your film twins
          </Link>{' '}
          to start.
        </p>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-2 p-2">
      <p className="font-semibold">You're not in any room yet.</p>
      <p className="text-sm text-neutral-400">
        <Link to="/rooms/discover" className="text-rose-400 underline">
          Discover public rooms
        </Link>{' '}
        or{' '}
        <Link to="/rooms/join" className="text-rose-400 underline">
          Join with code
        </Link>
        .
      </p>
    </div>
  );
}
