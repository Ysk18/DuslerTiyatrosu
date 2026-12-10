import { useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { useSession } from '../../api/session.ts';
import RoomList, { type Tab } from './RoomList.tsx';
import RoomPane from './RoomPane.tsx';
import type { Schemas } from '@solaris/api-types';
import { type MyRoom, useApiData } from './data.ts';
import { LoadFailed, Loading } from './parts.tsx';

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

  const list = rooms.status === 'ready' ? rooms.data : [];
  const open = list.find((room) => room.id === roomId);
  const tab: Tab =
    chosen && chosen.room === roomId ? chosen.tab : open?.kind === 'direct' ? 'messages' : 'rooms';

  return (
    <div className="grid flex-1 md:grid-cols-[18rem_1fr]">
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
    </div>
  );
}
