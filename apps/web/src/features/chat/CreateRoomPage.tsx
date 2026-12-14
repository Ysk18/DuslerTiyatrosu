import { type FormEvent, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import {
  ROOM_DESCRIPTION_MAX,
  ROOM_NAME_MAX,
  ROOM_NAME_MIN,
  type RoomDetails,
  errorText,
} from './data.ts';
import { Loading } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

/** W-CHAT-01: a new room (FR-11.1); public rooms need the blue tick (FR-03.6). */
export default function CreateRoomPage() {
  const session = useSession();
  if (session.status === 'anonymous') return <p className="p-4">Log in to use rooms.</p>;
  if (session.status !== 'authenticated') return <Loading />;
  return <CreateRoom />;
}

function CreateRoom() {
  const navigate = useNavigate();
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [kind, setKind] = useState<'private' | 'public'>('private');
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    const length = [...trimmed].length;
    if (length < ROOM_NAME_MIN || length > ROOM_NAME_MAX) {
      setError(`A room name has ${ROOM_NAME_MIN} to ${ROOM_NAME_MAX} characters.`);
      return;
    }
    setSaving(true);
    setError(null);
    try {
      const room = await api<RoomDetails>('/api/rooms', {
        method: 'POST',
        body: { kind, name: trimmed, description: description.trim() || null },
      });
      navigate(`/rooms/${room.id}`);
    } catch (failure) {
      setSaving(false);
      if (failure instanceof ApiError && failure.status === 403) {
        setError('Only verified accounts can create public rooms.');
      } else if (failure instanceof ApiError && failure.status === 422) {
        setError(`This name can't be used: ${failure.message}`);
      } else {
        setError(errorText(failure));
      }
    }
  }

  return (
    <form
      onSubmit={onSubmit}
      className="flex max-w-lg flex-col gap-4 py-4"
      noValidate
      data-testid="W-CHAT-01"
    >
      <div className="flex items-center gap-3">
        <Link to="/rooms" className="text-sm text-neutral-300">
          ← Rooms
        </Link>
        <h1 className="text-2xl font-bold">New room</h1>
      </div>
      <label className="flex flex-col gap-1">
        Name
        <input
          type="text"
          data-testid="W-CHAT-01.name"
          value={name}
          maxLength={ROOM_NAME_MAX}
          onChange={(event) => setName(event.target.value)}
          className={fieldStyle}
        />
      </label>
      <label className="flex flex-col gap-1">
        Description (optional)
        <textarea
          rows={3}
          data-testid="W-CHAT-01.description"
          value={description}
          maxLength={ROOM_DESCRIPTION_MAX}
          onChange={(event) => setDescription(event.target.value)}
          className={fieldStyle}
        />
      </label>
      <fieldset className="flex flex-col gap-2">
        <legend className="mb-1">Who can join</legend>
        <label className="flex items-start gap-2">
          <input
            type="radio"
            name="kind"
            data-testid="W-CHAT-01.private"
            checked={kind === 'private'}
            onChange={() => setKind('private')}
          />
          <span>
            Private · <span className="text-neutral-400">only with an invite code</span>
          </span>
        </label>
        <label className="flex items-start gap-2">
          <input
            type="radio"
            name="kind"
            data-testid="W-CHAT-01.public"
            checked={kind === 'public'}
            onChange={() => setKind('public')}
          />
          <span>
            Public ·{' '}
            <span className="text-neutral-400">
              anyone can find and join it; verified accounts only
            </span>
          </span>
        </label>
      </fieldset>
      {error && (
        <p role="alert" className="text-rose-300" data-testid="W-CHAT-01.error">
          {error}
        </p>
      )}
      <button
        type="submit"
        className={`${buttonStyles.primary} self-start`}
        disabled={saving}
        data-testid="W-CHAT-01.create"
      >
        Create room
      </button>
    </form>
  );
}
