import { type KeyboardEvent, type ReactNode, useState } from 'react';
import { Link, useLocation } from 'react-router';
import { useProfilePhoto } from '../../api/useProfilePhoto.ts';
import { paths } from '../../app/paths.ts';
import ShellBell from '../../app/ShellBell.tsx';
import {
  BlueTick,
  ButtonLink,
  cx,
  EmptyState,
  ErrorState,
  Icon,
  TextField,
} from '../../design/index.ts';
import { countedUnread, listTime, type Loaded, type MyRoom, roomMeta, roomName } from './data.ts';
import { useFilmTitle } from './films.ts';
import type { OverRoom, RoomsTab } from './roomsContext.ts';
import { KindIcon, RowsLoading, RowTile, Unread } from './parts.tsx';

/**
 * C-CHAT-LIST: my rooms and my private conversations in two tabs with their unread counters,
 * a search over the names, and Create / Join code / Discover. The open room is marked.
 */
export function RoomList({
  me,
  loaded,
  rooms,
  onRetry,
  current,
  phone,
  tab,
  onTab,
}: {
  /** The signed-in user's id: their own last message reads "You:". */
  me: string;
  loaded: Loaded<MyRoom[]>;
  rooms: MyRoom[] | null;
  onRetry: () => void;
  current: string | null;
  phone: boolean;
  tab: RoomsTab;
  onTab: (tab: RoomsTab) => void;
}) {
  const { pathname } = useLocation();
  const over: OverRoom | undefined = current ? { over: current } : undefined;
  const [query, setQuery] = useState('');
  const groups = rooms ?? [];
  const roomRows = groups.filter((room) => room.kind !== 'direct');
  const conversationRows = groups.filter((room) => room.kind === 'direct');
  const unreadOf = countedUnread;
  const shown = (tab === 'rooms' ? roomRows : conversationRows).filter((room) =>
    roomName(room).toLocaleLowerCase('tr').includes(query.trim().toLocaleLowerCase('tr')),
  );

  function onTabKey(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    const next: RoomsTab = tab === 'rooms' ? 'messages' : 'rooms';
    onTab(next);
    setQuery('');
    event.currentTarget.querySelector<HTMLElement>(`[data-tab="${next}"]`)?.focus();
  }

  return (
    <aside
      aria-label="Your rooms"
      className={cx(
        'flex min-h-0 shrink-0 flex-col bg-surface-0',
        // The list pane is 320 px from 768 px (W-CHAT-07.tablet-list-and-room).
        phone ? 'w-full flex-1' : 'w-80',
      )}
    >
      {phone && (
        // The phone list's one bar: its name and the bell (W-CHAT-07.phone-list, WSO-028).
        <div className="flex h-14 shrink-0 items-center justify-between border-b border-surface-3 pr-1 pl-4">
          <h1 className="type-display-s">Rooms</h1>
          <ShellBell asLink />
        </div>
      )}
      <div className="flex flex-col gap-3 px-4 pt-4 pb-3">
        {!phone && (
          // No top bar here: the bell and the account sit at the sidebar's foot (the shell).
          <h1 className="sr-only">Rooms</h1>
        )}
        <div
          role="tablist"
          aria-label="Rooms and messages"
          onKeyDown={onTabKey}
          className="flex rounded-m border border-outline-subtle bg-surface-1 p-1"
        >
          {(
            [
              ['rooms', 'Rooms', unreadOf(roomRows)],
              ['messages', 'Messages', unreadOf(conversationRows)],
            ] as const
          ).map(([value, label, count]) => (
            <button
              key={value}
              type="button"
              role="tab"
              data-tab={value}
              data-testid={`W-CHAT-07.tab-${value}`}
              aria-selected={tab === value}
              tabIndex={tab === value ? 0 : -1}
              onClick={() => {
                onTab(value);
                setQuery('');
              }}
              className={cx(
                'flex h-10 min-w-0 flex-1 items-center justify-center gap-2 rounded-s type-label-l transition-colors duration-fast',
                tab === value
                  ? 'bg-surface-3 text-text-primary shadow-1'
                  : 'text-text-secondary hover:text-text-primary',
              )}
            >
              {label}
              {count > 0 && <Unread count={count} />}
            </button>
          ))}
        </div>
        <TextField
          label={tab === 'rooms' ? 'Search your rooms' : 'Search conversations'}
          hideLabel
          icon="search"
          placeholder={tab === 'rooms' ? 'Search your rooms' : 'Search conversations'}
          value={query}
          onChange={setQuery}
        />
        {tab === 'rooms' && (
          <div className="grid grid-cols-3 gap-1.5">
            <ButtonLink
              to={paths.newRoom()}
              state={over}
              size="s"
              glyphSize={16}
              icon="add"
              testId="W-CHAT-07.new-room"
              aria-current={pathname === paths.newRoom() ? 'page' : undefined}
              className={ACTION}
            >
              Create
            </ButtonLink>
            <ButtonLink
              to={paths.joinRoom()}
              state={over}
              size="s"
              glyphSize={16}
              icon="key"
              testId="W-CHAT-07.join-code"
              aria-current={pathname === paths.joinRoom() ? 'page' : undefined}
              className={ACTION}
            >
              Join code
            </ButtonLink>
            <ButtonLink
              to={paths.discoverRooms()}
              size="s"
              glyphSize={16}
              icon="travel_explore"
              testId="W-CHAT-07.discover"
              aria-current={pathname === paths.discoverRooms() ? 'page' : undefined}
              className={ACTION}
            >
              Discover
            </ButtonLink>
          </div>
        )}
      </div>
      <div
        role="tabpanel"
        aria-label={tab === 'rooms' ? 'Rooms' : 'Messages'}
        className="min-h-0 flex-1 overflow-y-auto pb-4"
      >
        {loaded.status === 'loading' && !rooms ? (
          <RowsLoading />
        ) : loaded.status === 'failed' && !rooms ? (
          <div className="px-4">
            <ErrorState title="Couldn't load your rooms." onRetry={onRetry} />
          </div>
        ) : shown.length > 0 ? (
          <ul className="flex flex-col">
            {shown.map((room) => (
              <RoomRow key={room.id} room={room} me={me} current={room.id === current} />
            ))}
          </ul>
        ) : query.trim() ? (
          <p className="px-4 py-6 text-center type-body-m text-text-secondary">
            No {tab === 'rooms' ? 'rooms' : 'conversations'} match “{query.trim()}”.
          </p>
        ) : tab === 'rooms' ? (
          <EmptyState
            icon="forum"
            title="No rooms yet"
            text="Create a private room for your friends, join one with a code, or discover public rooms."
            action={
              <ButtonLink to={paths.discoverRooms()} variant="primary" size="s">
                Discover rooms
              </ButtonLink>
            }
          />
        ) : (
          <EmptyState
            icon="join_inner"
            title="No conversations yet"
            text="You can message people once you’re matched. Find your film twins to start."
            action={
              <ButtonLink to={paths.twins()} variant="primary" size="s">
                Find film twins
              </ButtonLink>
            }
          />
        )}
      </div>
    </aside>
  );
}

/**
 * Create, Join code and Discover: three compact buttons that fit the 320 px list (RR-057). The
 * `!` beats the button's own gap-2 and px-4, which come later in the CSS.
 */
const ACTION =
  'gap-1! px-1! type-label-m aria-[current=page]:border-accent-text aria-[current=page]:text-accent-text';

function RoomRow({ room, me, current }: { room: MyRoom; me: string; current: boolean }) {
  const name = roomName(room);
  const testId = `W-CHAT-07.room-${room.id}`;
  const last = room.last_message ?? null;
  const photo = useProfilePhoto(room.other?.username ?? '', room.other?.photo_version);
  return (
    <li>
      <Link
        to={paths.room(room.id)}
        data-testid={testId}
        aria-current={current ? 'page' : undefined}
        className={cx(
          'mx-2 flex min-h-18 items-center gap-3 rounded-m border-l-3 px-3 py-2.5 transition-colors duration-fast hover:bg-surface-1',
          current ? 'border-accent-fill bg-surface-2' : 'border-transparent',
        )}
      >
        <RowTile id={room.id} kind={room.kind} name={name} photo={photo} />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="flex min-w-0 items-center gap-1.5">
            <KindIcon kind={room.kind} />
            <span
              className={cx(
                'min-w-0 truncate type-label-l text-text-primary',
                room.unread > 0 && !room.muted ? 'font-bold' : 'font-semibold',
              )}
            >
              {name}
            </span>
            {room.kind === 'direct' && room.other?.verified && <BlueTick size={14} />}
            {room.muted && (
              <>
                <Icon name="notifications_off" size={14} className="shrink-0 text-text-tertiary" />
                <span className="sr-only">, muted</span>
              </>
            )}
          </span>
          {last ? (
            <LastLine room={room} last={last} me={me} />
          ) : (
            <span className="truncate type-body-m text-text-tertiary">
              {room.kind === 'direct' ? 'Private conversation' : roomMeta(room)}
            </span>
          )}
        </span>
        {last ? (
          <span className="flex shrink-0 flex-col items-end gap-1 self-start pt-0.5">
            <time
              dateTime={last.created_at}
              className={cx(
                'type-label-m font-regular',
                room.unread > 0 && !room.muted ? 'text-accent-text' : 'text-text-tertiary',
              )}
            >
              {listTime(last.created_at)}
            </time>
            <Unread count={room.unread} muted={room.muted} testId={`${testId}.unread`} />
          </span>
        ) : room.unread > 0 ? (
          <Unread count={room.unread} muted={room.muted} testId={`${testId}.unread`} />
        ) : (
          current && <Icon name="chevron_right" size={20} className="text-text-tertiary" />
        )}
      </Link>
    </li>
  );
}

/**
 * The last message of a row (BG-CHAT-10, UI-036): "{author | You}: {preview}", "Spoiler · {film}",
 * "Message deleted" or the card's kind. In a conversation the other person's lines carry no name.
 */
function LastLine({
  room,
  last,
  me,
}: {
  room: MyRoom;
  last: NonNullable<MyRoom['last_message']>;
  me: string;
}) {
  const film = useFilmTitle(last.spoiler?.film ?? null);
  const mine = last.author?.id === me;
  const who = mine
    ? 'You: '
    : room.kind !== 'direct' && last.author
      ? `${last.author.username}: `
      : '';
  let body: ReactNode;
  if (last.kind === 'deleted') body = <span className="italic">Message deleted</span>;
  else if (last.kind === 'card')
    body = last.card?.type === 'film_event' ? 'Film Event' : 'Movie Night';
  else if (last.spoiler)
    body = (
      <>
        <span className="text-spoiler-text">Spoiler</span>
        {film ? ` · ${film}` : ''}
      </>
    );
  else body = last.preview ?? '';
  return (
    <span
      className={cx(
        'truncate type-body-m',
        room.unread > 0 && !room.muted ? 'text-text-primary' : 'text-text-tertiary',
      )}
    >
      {who}
      {body}
    </span>
  );
}
