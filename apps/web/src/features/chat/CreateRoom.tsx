import type { Schemas } from '@solaris/api-types';
import { type FormEvent, type ReactNode, useId, useRef, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { Button, cx, Dialog, Icon, TextField } from '../../design/index.ts';
import {
  errorText,
  refusedRoomText,
  ROOM_DESCRIPTION_MAX,
  ROOM_NAME_MAX,
  ROOM_NAME_MIN,
  type RoomDetails,
  type RoomKind,
  useApiData,
} from './data.ts';
import { PickRoom } from './RoomsPage.tsx';
import { useOverRoom, useRoomsContext } from './roomsContext.ts';

const PUBLIC_NEEDS_TICK = 'Only verified accounts can create public rooms.';

/** `/rooms/new`: the rooms page with W-CHAT-01 over it. */
export default function CreateRoomRoute() {
  const over = useOverRoom();
  return (
    <>
      {!over && <PickRoom />}
      <CreateRoom />
    </>
  );
}

/**
 * W-CHAT-01: a name (3–50), an optional description (300) and who can join. Public rooms
 * need a verified account (FR-03.6): the choice says so and links to Get verified; the server
 * checks it again (403).
 */
function CreateRoom() {
  const { reloadRooms } = useRoomsContext();
  const navigate = useNavigate();
  const [verification] = useApiData<Schemas['MyVerification']>('/api/verification/me');
  const verified =
    verification.status === 'ready' && verification.data.application?.status === 'approved';
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [kind, setKind] = useState<Exclude<RoomKind, 'direct'>>('private');
  const [nameError, setNameError] = useState<string | null>(null);
  const [descriptionError, setDescriptionError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const nameRef = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const descriptionRef = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const groupId = useId();

  // Over a room: back to it, with its half-written message.
  const over = useOverRoom();
  const close = () =>
    over ? navigate(paths.room(over), { replace: true }) : navigate(paths.chat());

  async function submit(event?: FormEvent) {
    event?.preventDefault();
    if (busy) return;
    const trimmed = name.trim();
    if (trimmed.length < ROOM_NAME_MIN || trimmed.length > ROOM_NAME_MAX) {
      setNameError('Names are 3 to 50 characters.');
      nameRef.current?.focus();
      return;
    }
    if (kind === 'public' && !verified) {
      setError(PUBLIC_NEEDS_TICK);
      return;
    }
    setBusy(true);
    setError(null);
    setNameError(null);
    setDescriptionError(null);
    try {
      const room = await api<RoomDetails>('/api/rooms', {
        method: 'POST',
        body: {
          kind,
          name: trimmed,
          description: description.trim() || null,
        } satisfies Schemas['NewRoom'],
      });
      reloadRooms();
      navigate(paths.room(room.id));
    } catch (failure) {
      setBusy(false);
      if (failure instanceof ApiError && failure.status === 422) {
        const refused = refusedRoomText(failure.message, trimmed, description);
        if (refused.field === 'name') {
          setNameError(refused.text);
          nameRef.current?.focus();
        } else if (refused.field === 'description') {
          setDescriptionError(refused.text);
          descriptionRef.current?.focus();
        } else setError(refused.text);
      } else if (failure instanceof ApiError && failure.status === 403) {
        setError(PUBLIC_NEEDS_TICK);
      } else if (failure instanceof ApiError && failure.status === 429) {
        setLimitedUntil(Date.now() + (failure.retryAfterSeconds ?? 60) * 1000);
      } else {
        setError(errorText(failure));
      }
    }
  }

  return (
    <Dialog
      title="Create a room"
      onClose={close}
      testId="W-CHAT-01"
      initialFocus={nameRef}
      actions={
        <>
          <Button variant="secondary" onClick={close}>
            Cancel
          </Button>
          <Button
            variant="primary"
            testId="W-CHAT-01.create"
            loading={busy}
            rateLimitedUntil={limitedUntil}
            onClick={() => void submit()}
          >
            Create room
          </Button>
        </>
      }
    >
      <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-5" noValidate>
        <TextField
          label="Name"
          value={name}
          onChange={(value) => {
            setName(value);
            setNameError(null);
            if (kind === 'private') setError(null);
          }}
          counterLimit={ROOM_NAME_MAX}
          alwaysCount
          error={nameError}
          placeholder="Slow Cinema Club"
          testId="W-CHAT-01.name"
          inputRef={nameRef}
          required
        />
        <TextField
          label="Description · optional"
          value={description}
          onChange={(value) => {
            setDescription(value);
            setDescriptionError(null);
            if (kind === 'private') setError(null);
          }}
          error={descriptionError}
          inputRef={descriptionRef}
          counterLimit={ROOM_DESCRIPTION_MAX}
          alwaysCount
          multiline
          rows={3}
          placeholder="What the room is about"
          testId="W-CHAT-01.description"
        />
        <fieldset className="flex flex-col gap-2" aria-describedby={error ? groupId : undefined}>
          <legend className="mb-2 type-mono-s text-text-tertiary uppercase">Who can join</legend>
          <KindChoice
            value="private"
            chosen={kind === 'private'}
            onChoose={() => {
              setKind('private');
              setError(null);
            }}
            icon="lock"
            title="Private"
            text="People join with an invite code."
          />
          <KindChoice
            value="public"
            chosen={kind === 'public'}
            disabled={!verified}
            onChoose={() => {
              setKind('public');
              setError(null);
            }}
            icon="public"
            title="Public"
            text={
              verified ? (
                'Listed in Discover; anyone can join, up to 100 members.'
              ) : (
                <>
                  {PUBLIC_NEEDS_TICK}{' '}
                  <Link
                    to={paths.settings('verified')}
                    className="font-semibold text-accent-text underline"
                  >
                    Get verified →
                  </Link>
                </>
              )
            }
          />
        </fieldset>
        {error && (
          <p
            id={groupId}
            role="alert"
            data-testid="W-CHAT-01.error"
            className="flex items-start gap-2 rounded-m bg-danger-container px-3 py-2 type-body-m text-text-primary"
          >
            <Icon name="error" size={18} className="mt-px text-danger-text" />
            {error}
          </p>
        )}
        <button type="submit" hidden aria-hidden="true" tabIndex={-1} />
      </form>
    </Dialog>
  );
}

/**
 * One "Who can join" choice. `disabled`: shown but not choosable (aria-disabled, so it keeps
 * the focus and its reason is read with it), as W-CHAT-01.not-verified draws Public.
 */
function KindChoice({
  value,
  chosen,
  disabled = false,
  onChoose,
  icon,
  title,
  text,
}: {
  value: string;
  chosen: boolean;
  disabled?: boolean;
  onChoose: () => void;
  icon: string;
  title: string;
  text: ReactNode;
}) {
  const textId = useId();
  return (
    <label
      className={cx(
        'flex items-start gap-3 rounded-l border p-4 transition-colors duration-fast',
        disabled
          ? 'cursor-not-allowed border-dashed border-outline-subtle'
          : chosen
            ? 'cursor-pointer border-accent-text bg-accent-container'
            : 'cursor-pointer border-surface-3 hover:bg-surface-2',
      )}
    >
      <input
        type="radio"
        name="room-kind"
        value={value}
        checked={chosen && !disabled}
        aria-disabled={disabled || undefined}
        aria-describedby={textId}
        onChange={() => {
          if (!disabled) onChoose();
        }}
        onClick={(event) => {
          if (disabled) event.preventDefault();
        }}
        data-testid={`W-CHAT-01.${value}`}
        className={cx('mt-1 size-5 accent-accent-fill', disabled && 'opacity-40')}
      />
      <span className="flex min-w-0 flex-col gap-1">
        <span
          className={cx(
            'flex items-center gap-1.5 type-label-l',
            disabled && 'text-text-secondary',
          )}
        >
          <Icon name={icon} size={18} />
          {title}
          {disabled && <Icon name="lock" size={16} className="text-text-tertiary" />}
        </span>
        <span id={textId} className="type-body-m text-text-secondary">
          {text}
        </span>
      </span>
    </label>
  );
}
