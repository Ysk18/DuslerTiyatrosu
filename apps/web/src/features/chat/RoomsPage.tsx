import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Outlet, useLocation, useParams } from 'react-router';
import { useLive } from '../../api/live.ts';
import { useCurrentUser } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../app/shellOptions.ts';
import { cx, EmptyState, useLayout, useToastLift } from '../../design/index.ts';
import { chatFrame, type Me, type MyRoom, useApiData, useReturnToPage } from './data.ts';
import { RoomList } from './RoomList.tsx';
import { RoomView } from './RoomView.tsx';
import {
  type OverRoom,
  type RoomsContext,
  RoomsProvider,
  type RoomsTab,
  useRoomsContext,
} from './roomsContext.ts';

// Stable objects (useShellOptions needs them so): the rooms page has no top bar on a laptop
// (the bell and the account sit at the sidebar's foot), the sidebar stays collapsed and the
// panes run to the edges, past 1440 px too (W-CHAT-07.1600-all-three-panes); a room on a phone
// is full screen.
// The panes fill the window under the shell's banners and bars (RR-013, RR-057).
const DESKTOP: ShellOptions = { topBar: false, sidebar: 'collapsed', bleed: 'full', fit: true };
// The phone list draws its own bar, "Rooms" and the bell; Discover is a page behind it.
const PHONE_LIST: ShellOptions = { bleed: true, topBar: false };
const PHONE_DISCOVER: ShellOptions = {
  bleed: true,
  appBar: { title: 'Discover', backTo: paths.chat() },
};
const FULL_SCREEN: ShellOptions = { bare: true, fit: true };

/** The list reloads this long after the last frame, but never later than this after the first. */
const RELOAD_AFTER_MS = 400;
const RELOAD_AT_MOST_MS = 2000;

/**
 * W-CHAT-07 (C-CHAT-LIST + the right pane): the rooms page. From 768 px the list (Rooms /
 * Messages) stays on the left and the pane shows the room, Discover or "Pick a room"; under
 * 768 px the list is the page and a room opens full screen with a way back.
 */
export default function RoomsPage() {
  const me = useCurrentUser() as Me;
  const params = useParams();
  const { pathname, state } = useLocation();
  // Create and Join code open over the room they were opened from, which stays as it is.
  const roomId = params.roomId ?? (state as OverRoom | null)?.over;
  const layout = useLayout();
  const phone = layout === 'phone';
  const discover = pathname === '/rooms/discover';
  // On a phone Create a room is a page of its own (W-CHAT-01.phone-web).
  const creating = phone && !roomId && pathname === paths.newRoom();
  const single = phone && (Boolean(roomId) || discover || creating);
  useShellOptions(
    !phone ? DESKTOP : roomId || creating ? FULL_SCREEN : discover ? PHONE_DISCOVER : PHONE_LIST,
  );
  // Toasts ("You joined the room") sit above the composer, not over it (RR-059).
  useToastLift(Boolean(roomId));

  const [loaded, reload] = useApiData<MyRoom[]>('/api/rooms/mine');
  const [read, setRead] = useState<Set<string>>(() => new Set());
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  /** When the first frame since the last reload came; `null` when none waits. */
  const waiting = useRef<number | null>(null);
  /** Other rooms with a message since the last reload: their unread counts show again. */
  const arrived = useRef(new Set<string>());

  // A group room I was removed from stays in the list while its page is open
  // (W-CHAT-07.removed-while-inside). A conversation that is gone does not: it may be a block.
  const [open, setOpen] = useState<{ room: MyRoom; place: number } | null>(null);
  const answered = loaded.status === 'ready' ? loaded.data : null;
  const place = answered?.findIndex((room) => room.id === roomId) ?? -1;
  if (answered && place >= 0 && (open?.room !== answered[place] || open.place !== place))
    setOpen({ room: answered[place], place });

  const rooms = useMemo(() => {
    if (!answered) return null;
    const list = [...answered];
    if (open && open.room.id === roomId && open.room.kind !== 'direct' && place < 0)
      list.splice(open.place, 0, open.room);
    return list.map((room) => (read.has(room.id) ? { ...room, unread: 0 } : room));
  }, [answered, open, place, roomId, read]);

  const reloadRooms = useCallback(() => {
    // The open room stays read.
    setRead((current) => new Set(roomId && current.has(roomId) ? [roomId] : []));
    reload();
  }, [reload, roomId]);

  const markListRead = useCallback((id: string) => {
    arrived.current.delete(id);
    setRead((current) => (current.has(id) ? current : new Set(current).add(id)));
  }, []);

  // A message (or a room that changed) reloads the list a moment later. The open room gets its
  // new last message and place too, but no unread count (#404).
  useLive({
    frame: (raw) => {
      const frame = chatFrame(raw);
      if (!frame) return;
      if (frame.type === 'chat.message' && frame.data.room !== roomId)
        arrived.current.add(frame.data.room);
      clearTimeout(timer.current);
      const now = Date.now();
      waiting.current ??= now;
      const left = Math.max(0, waiting.current + RELOAD_AT_MOST_MS - now);
      timer.current = setTimeout(
        () => {
          waiting.current = null;
          const unread = arrived.current;
          arrived.current = new Set();
          setRead((current) => new Set([...current].filter((id) => !unread.has(id))));
          reload();
        },
        Math.min(RELOAD_AFTER_MS, left),
      );
    },
    resync: reload,
  });
  useEffect(() => () => clearTimeout(timer.current), []);
  useReturnToPage(reload);

  // The tab of the open room; else Rooms, unless I only have conversations (UI-148).
  const [chosen, setChosen] = useState<RoomsTab | null>(null);
  const shown = rooms?.find((room) => room.id === roomId) ?? null;
  const onlyConversations = rooms?.length ? rooms.every((room) => room.kind === 'direct') : false;
  const tab: RoomsTab =
    chosen ?? ((shown ? shown.kind === 'direct' : onlyConversations) ? 'messages' : 'rooms');

  const context: RoomsContext = { me, rooms, reloadRooms, markListRead, phone, tab };

  return (
    <div
      data-testid="W-CHAT-07"
      className={cx('flex min-h-0 w-full flex-1', phone && !roomId && 'flex-col')}
    >
      {!single && (
        <RoomList
          me={me.id}
          loaded={loaded}
          rooms={rooms}
          onRetry={reload}
          current={roomId ?? null}
          phone={phone}
          tab={tab}
          onTab={setChosen}
        />
      )}
      {(!phone || single || pathname !== '/rooms') && (
        <section
          aria-label={roomId ? undefined : 'Rooms'}
          className={cx('flex min-w-0 flex-1 flex-col', !phone && 'border-l border-surface-3')}
        >
          <RoomsProvider value={context}>
            {roomId && <RoomView key={roomId} roomId={roomId} />}
            <Outlet />
          </RoomsProvider>
        </section>
      )}
    </div>
  );
}

/**
 * The pane with no room chosen (W-CHAT-07.pick-a-room); in the Messages tab without any
 * conversation it speaks of those (W-CHAT-07.no-conversations, WSO-024).
 */
export function PickRoom() {
  const { phone, tab, rooms } = useRoomsContext();
  if (phone) return null;
  if (tab === 'messages' && rooms && !rooms.some((room) => room.kind === 'direct')) {
    return (
      <div className="flex flex-1 items-center justify-center p-6">
        <EmptyState
          icon="chat"
          title="Nothing here yet"
          text="Conversations with your matches show up here."
        />
      </div>
    );
  }
  return (
    <div className="flex flex-1 items-center justify-center p-6">
      <EmptyState icon="forum" title="Pick a room" text="Your rooms will appear on the left." />
    </div>
  );
}
