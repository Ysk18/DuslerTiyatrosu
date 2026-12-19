import { useCallback, useEffect, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { useLive } from '../../api/live.ts';
import { useSession } from '../../api/session.ts';
import { blockedToast } from '../identity/safety.ts';
import Toast from '../identity/Toast.tsx';
import RoomList, { type Tab } from './RoomList.tsx';
import RoomPane from './RoomPane.tsx';
import type { Schemas } from '@solaris/api-types';
import { chatFrame, type MyRoom, useApiData, useDebounced } from './data.ts';
import { LoadFailed, Loading } from './parts.tsx';
import { countUnread } from './unreadRooms.ts';

const LIST_RELOAD_MS = 500;

/**
 * W-CHAT-07, the Rooms page: the list of rooms and conversations, the open room's timeline and
 * its info pane. On a phone the list and the room are separate screens.
 */
export default function RoomsPage() {
  const session = useSession();
  if (session.status === 'anonymous') {
    return <p className="p-4">Log in to use rooms.</p>;
  }
  if (session.status !== 'authenticated') return <Loading />;
  return <SignedInRooms />;
}

function SignedInRooms() {
  const { roomId } = useParams();
  const navigate = useNavigate();
  const [rooms, reloadRooms] = useApiData<MyRoom[]>('/api/rooms/mine');
  // Who "You" is in the timeline.
  const [me, reloadMe] = useApiData<Schemas['Me']>('/api/auth/me');
  // A chosen tab holds only for the room it was chosen in: opening another room from a link
  // shows that room's tab again (#106).
  const [chosen, setChosen] = useState<{ room: string | undefined; tab: Tab } | null>(null);
  const meId = me.status === 'ready' ? me.data.id : undefined;
  const [toast, setToast] = useState<string | null>(null);
  const hideToast = useCallback(() => setToast(null), []);

  // The list follows live frames: unread counters, rooms that are gone, member counts. Frames
  // close together reload it once; the open room's own messages are read there (RoomPane).
  const reloadSoon = useDebounced(reloadRooms, LIST_RELOAD_MS);
  useLive({
    frame: (raw) => {
      const frame = chatFrame(raw);
      if (!frame) return;
      if (frame.type === 'chat.message') {
        if (frame.data.room !== roomId && frame.data.author?.id !== meId) reloadSoon();
      } else if (frame.type !== 'chat.message_deleted') {
        reloadSoon();
      }
    },
    resync: reloadSoon,
  });

  useEffect(() => {
    if (rooms.status === 'ready') countUnread(rooms.data);
  }, [rooms]);

  const list = rooms.status === 'ready' ? rooms.data : [];
  const open = list.find((room) => room.id === roomId);
  const tab: Tab =
    chosen && chosen.room === roomId ? chosen.tab : open?.kind === 'direct' ? 'messages' : 'rooms';

  return (
    <div className="grid flex-1 md:grid-cols-[18rem_1fr]" data-testid="W-CHAT-07">
      <section
        aria-label="Rooms and conversations"
        className={`${roomId ? 'hidden md:flex' : 'flex'} flex-col border-neutral-800 md:border-r`}
      >
        {rooms.status === 'loading' && <Loading />}
        {rooms.status === 'failed' && <LoadFailed retry={reloadRooms} />}
        {rooms.status === 'ready' && (
          <RoomList
            rooms={list}
            openId={roomId}
            tab={tab}
            onTab={(next) => setChosen({ room: roomId, tab: next })}
          />
        )}
      </section>
      {roomId ? (
        <div className="flex min-w-0 flex-col">
          <Link to="/rooms" className="p-2 text-sm text-neutral-300 md:hidden">
            ← All rooms
          </Link>
          {me.status === 'ready' && (
            <RoomPane
              key={roomId}
              roomId={roomId}
              row={open}
              meId={me.data.id}
              onRead={reloadRooms}
              onChanged={reloadRooms}
              onLeft={() => {
                reloadRooms();
                navigate('/rooms');
              }}
              onBlocked={(username, direct) => {
                setToast(blockedToast(username));
                reloadRooms();
                // A blocked user's conversation is hidden for both (FR-02.6).
                if (direct) navigate('/rooms');
              }}
            />
          )}
          {me.status === 'loading' && <Loading />}
          {me.status === 'failed' && <LoadFailed retry={reloadMe} />}
        </div>
      ) : (
        <div className="hidden items-center justify-center text-neutral-400 md:flex">
          Pick a room or a conversation.
        </div>
      )}
      {toast && <Toast testId="W-CHAT-07.toast" message={toast} onDone={hideToast} />}
    </div>
  );
}
