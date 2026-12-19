import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Outlet, useLocation, useParams } from 'react-router';
import { useLive } from '../../api/live.ts';
import { useCurrentUser } from '../../api/session.ts';
import { type ShellOptions, useShellOptions } from '../../app/shellOptions.ts';
import { cx, EmptyState, useLayout, useToastLift } from '../../design/index.ts';
import { chatFrame, type Me, type MyRoom, useApiData } from './data.ts';
import { RoomList } from './RoomList.tsx';
import { type RoomsContext, useRoomsContext } from './roomsContext.ts';

// Stable objects (useShellOptions needs them so): the rooms page has no top bar on a laptop
// (the bell and the account sit at the sidebar's foot), the sidebar stays collapsed and the
// panes run to the edges, past 1440 px too (W-CHAT-07.1600-all-three-panes); a room on a phone
// is full screen.
// The panes fill the window under the shell's banners and bars (RR-013, RR-057).
const DESKTOP: ShellOptions = { topBar: false, sidebar: 'collapsed', bleed: 'full', fit: true };
const PHONE_LIST: ShellOptions = { bleed: true };
const FULL_SCREEN: ShellOptions = { bare: true, fit: true };

/**
 * W-CHAT-07 (C-CHAT-LIST + the right pane): the rooms page. From 768 px the list (Rooms /
 * Messages) stays on the left and the pane shows the room, Discover or "Pick a room"; under
 * 768 px the list is the page and a room opens full screen with a way back.
 */
export default function RoomsPage() {
  const me = useCurrentUser() as Me;
  const { roomId } = useParams();
  const { pathname } = useLocation();
  const layout = useLayout();
  const phone = layout === 'phone';
  const discover = pathname === '/rooms/discover';
  const single = phone && (Boolean(roomId) || discover);
  useShellOptions(phone ? (roomId ? FULL_SCREEN : PHONE_LIST) : DESKTOP);
  // Toasts ("You joined the room") sit above the composer, not over it (RR-059).
  useToastLift(Boolean(roomId));

  const [loaded, reload] = useApiData<MyRoom[]>('/api/rooms/mine');
  const [read, setRead] = useState<Set<string>>(() => new Set());
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const rooms = useMemo(() => {
    if (loaded.status !== 'ready') return null;
    return loaded.data.map((room) => (read.has(room.id) ? { ...room, unread: 0 } : room));
  }, [loaded, read]);

  const reloadRooms = useCallback(() => {
    setRead(new Set());
    reload();
  }, [reload]);

  const markListRead = useCallback((id: string) => {
    setRead((current) => (current.has(id) ? current : new Set(current).add(id)));
  }, []);

  // A message in another room (or a room that changed) reloads the list a moment later.
  useLive({
    frame: (raw) => {
      const frame = chatFrame(raw);
      if (!frame) return;
      if (frame.type === 'chat.message' && frame.data.room === roomId) return;
      clearTimeout(timer.current);
      timer.current = setTimeout(() => {
        setRead((current) => {
          const next = new Set(current);
          if (frame.type === 'chat.message') next.delete(frame.data.room);
          return next;
        });
        reload();
      }, 400);
    },
    resync: reload,
  });
  useEffect(() => () => clearTimeout(timer.current), []);

  const context: RoomsContext = { me, rooms, reloadRooms, markListRead, phone };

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
        />
      )}
      {(!phone || single || pathname !== '/rooms') && (
        <section
          aria-label={roomId ? undefined : 'Rooms'}
          className={cx('flex min-w-0 flex-1 flex-col', !phone && 'border-l border-surface-3')}
        >
          <Outlet context={context} />
        </section>
      )}
    </div>
  );
}

/** The pane with no room chosen (W-CHAT-07.pick-a-room). */
export function PickRoom() {
  const { phone } = useRoomsContext();
  if (phone) return null;
  return (
    <div className="flex flex-1 items-center justify-center p-6">
      <EmptyState icon="forum" title="Pick a room" text="Your rooms will appear on the left." />
    </div>
  );
}
