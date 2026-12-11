import { type FormEvent, useEffect, useRef, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import Dialog from './Dialog.tsx';
import {
  PUBLIC_ROOMS_PAGE,
  type PublicRoom,
  SEARCH_MAX,
  errorText,
  joinErrorText,
  roomPath,
} from './data.ts';
import { LoadFailed, Loading, UserName } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

/** The member limit of a room (FR-11.1), shown in the preview. */
const ROOM_MEMBER_LIMIT = 100;

/** W-CHAT-02: public rooms, most members first, with a search (FR-11.2). */
export default function DiscoverPage() {
  const session = useSession();
  if (session.status === 'anonymous') return <p className="p-4">Log in to use rooms.</p>;
  if (session.status !== 'authenticated') return <Loading />;
  return <Discover />;
}

type State =
  | { status: 'loading' }
  | { status: 'failed' }
  | { status: 'ready'; rooms: PublicRoom[]; more: boolean; page: number };

function pageUrl(search: string, page: number) {
  const params = new URLSearchParams();
  if (search) params.set('search', search);
  params.set('page', String(page));
  return `/api/rooms/public?${params}`;
}

function Discover() {
  const [draft, setDraft] = useState('');
  const [search, setSearch] = useState('');
  const [state, setState] = useState<State>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  const [preview, setPreview] = useState<PublicRoom | null>(null);
  const [moreFailed, setMoreFailed] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  // Counts the searches: a page that comes back after a new search is ignored (#106).
  const searches = useRef(0);

  useEffect(() => {
    const controller = new AbortController();
    api<PublicRoom[]>(pageUrl(search, 0), { signal: controller.signal })
      .then((rooms) =>
        setState({ status: 'ready', rooms, more: rooms.length === PUBLIC_ROOMS_PAGE, page: 0 }),
      )
      .catch(() => {
        if (!controller.signal.aborted) setState({ status: 'failed' });
      });
    return () => controller.abort();
  }, [search, version]);

  function onSearch(event: FormEvent) {
    event.preventDefault();
    setState({ status: 'loading' });
    setLoadingMore(false);
    searches.current += 1;
    setSearch(draft.trim());
    // The same text again still reloads the first page.
    setVersion((v) => v + 1);
  }

  async function loadMore() {
    if (state.status !== 'ready' || loadingMore) return;
    const page = state.page + 1;
    const asked = searches.current;
    setLoadingMore(true);
    setMoreFailed(false);
    try {
      const rooms = await api<PublicRoom[]>(pageUrl(search, page));
      if (asked !== searches.current) return;
      setState((now) =>
        now.status === 'ready' && now.page === page - 1
          ? {
              status: 'ready',
              rooms: [...now.rooms, ...rooms],
              more: rooms.length === PUBLIC_ROOMS_PAGE,
              page,
            }
          : now,
      );
    } catch {
      if (asked === searches.current) setMoreFailed(true);
    } finally {
      if (asked === searches.current) setLoadingMore(false);
    }
  }

  return (
    <div className="flex flex-col gap-4 py-4" data-testid="W-CHAT-02">
      <div className="flex items-center gap-3">
        <Link to="/rooms" className="text-sm text-neutral-300">
          ← Rooms
        </Link>
        <h1 className="text-2xl font-bold">Discover public rooms</h1>
      </div>
      <form role="search" onSubmit={onSearch} className="flex max-w-xl gap-2">
        <input
          type="search"
          data-testid="W-CHAT-02.search"
          aria-label="Search public rooms"
          placeholder="Search by name"
          value={draft}
          maxLength={SEARCH_MAX}
          onChange={(event) => setDraft(event.target.value)}
          className={fieldStyle}
        />
        <button
          type="submit"
          className={buttonStyles.secondary}
          data-testid="W-CHAT-02.search-submit"
        >
          Search
        </button>
      </form>

      {state.status === 'loading' && <Loading />}
      {state.status === 'failed' && <LoadFailed retry={() => setVersion((v) => v + 1)} />}
      {state.status === 'ready' && state.rooms.length === 0 && (
        <p className="text-neutral-400">
          {search ? `No public rooms match "${search}".` : 'No public rooms yet.'}
        </p>
      )}
      {state.status === 'ready' && state.rooms.length > 0 && (
        <>
          <ul aria-label="Public rooms" className="grid gap-2 md:grid-cols-2">
            {state.rooms.map((room) => (
              <li
                key={room.id}
                data-testid={`W-CHAT-02.room-${room.id}`}
                className="flex flex-col gap-1 rounded-lg border border-neutral-800 p-3"
              >
                <span className="font-semibold">{room.name}</span>
                {room.description && (
                  <span className="text-sm text-neutral-300">{room.description}</span>
                )}
                <span className="flex flex-wrap items-center gap-2 text-sm text-neutral-400">
                  {room.members} {room.members === 1 ? 'member' : 'members'}
                  {room.owner && (
                    <>
                      <span aria-hidden="true">·</span>
                      <span>
                        by <UserName user={room.owner} />
                      </span>
                    </>
                  )}
                </span>
                <button
                  type="button"
                  aria-label={`View ${room.name}`}
                  data-testid={`W-CHAT-02.view-${room.id}`}
                  className={`${buttonStyles.secondary} self-start`}
                  onClick={() => setPreview(room)}
                >
                  View
                </button>
              </li>
            ))}
          </ul>
          {moreFailed && <p role="alert">Couldn't load more rooms. Try again.</p>}
          {state.more && (
            <button
              type="button"
              className={`${buttonStyles.secondary} self-center`}
              onClick={loadMore}
              disabled={loadingMore}
            >
              {loadingMore ? 'Loading…' : 'Load more'}
            </button>
          )}
        </>
      )}
      {preview && <Preview room={preview} onClose={() => setPreview(null)} />}
    </div>
  );
}

/** W-CHAT-08: a public room before joining it (FR-11.4). */
function Preview({ room, onClose }: { room: PublicRoom; onClose: () => void }) {
  const navigate = useNavigate();
  const [joining, setJoining] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function join() {
    setJoining(true);
    setError(null);
    try {
      await api(roomPath(room.id, '/join'), { method: 'POST' });
      navigate(`/rooms/${encodeURIComponent(room.id)}`);
    } catch (failure) {
      setJoining(false);
      setError(failure instanceof ApiError ? joinErrorText(failure) : errorText(failure));
    }
  }

  return (
    <Dialog title={room.name} onClose={onClose} testId="W-CHAT-08">
      {room.description && <p className="text-neutral-300">{room.description}</p>}
      <p className="text-sm text-neutral-400">
        {room.members} / {ROOM_MEMBER_LIMIT} members
      </p>
      {room.owner && (
        <p className="text-sm">
          Owner: <UserName user={room.owner} />
        </p>
      )}
      {error && (
        <p role="alert" className="text-rose-300" data-testid="W-CHAT-08.error">
          {error}
        </p>
      )}
      <div className="flex justify-end gap-2">
        <button
          type="button"
          className={buttonStyles.secondary}
          onClick={onClose}
          data-testid="W-CHAT-08.cancel"
        >
          Cancel
        </button>
        <button
          type="button"
          className={buttonStyles.primary}
          onClick={join}
          disabled={joining}
          data-testid="W-CHAT-08.join"
        >
          Join
        </button>
      </div>
    </Dialog>
  );
}
