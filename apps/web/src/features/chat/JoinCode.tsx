import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { Button, Dialog, Icon, useToast } from '../../design/index.ts';
import { cleanCode, INVALID_CODE, INVITE_CODE_LENGTH, joinErrorText } from './data.ts';
import { PickRoom } from './RoomsPage.tsx';
import { useOverRoom, useRoomsContext } from './roomsContext.ts';

/** `/rooms/join`: the rooms page with W-CHAT-03 over it. */
export default function JoinCodeRoute() {
  const over = useOverRoom();
  return (
    <>
      {!over && <PickRoom />}
      <JoinCode />
    </>
  );
}

/**
 * W-CHAT-03: the 8-character code (letters are not case sensitive; spaces and dashes are
 * ignored), Paste from the clipboard, Join. A removed user's code is "Invalid" too (Q29).
 */
function JoinCode() {
  const { reloadRooms } = useRoomsContext();
  const navigate = useNavigate();
  const { show } = useToast();
  const [code, setCode] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const field = useRef<HTMLInputElement>(null);
  const canPaste = typeof navigator !== 'undefined' && Boolean(navigator.clipboard?.readText);

  // Over a room: back to it, with its half-written message.
  const over = useOverRoom();
  const close = () =>
    over ? navigate(paths.room(over), { replace: true }) : navigate(paths.chat());

  async function submit(event?: FormEvent) {
    event?.preventDefault();
    if (busy) return;
    if (code.length !== INVITE_CODE_LENGTH) {
      setError('Enter all 8 characters.');
      field.current?.focus();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const membership = await api<Schemas['Membership']>('/api/invites/join', {
        method: 'POST',
        body: { code } satisfies Schemas['JoinWithCodeRequest'],
      });
      reloadRooms();
      show({ message: 'You joined the room' });
      navigate(paths.room(membership.room));
    } catch (failure) {
      setBusy(false);
      if (failure instanceof ApiError && (failure.status === 422 || failure.status === 404)) {
        setError(INVALID_CODE);
      } else if (failure instanceof ApiError && failure.status === 429) {
        setLimitedUntil(Date.now() + (failure.retryAfterSeconds ?? 60) * 1000);
      } else {
        setError(joinErrorText(failure));
      }
      field.current?.focus();
    }
  }

  async function paste() {
    try {
      const text = await navigator.clipboard.readText();
      setCode(cleanCode(text));
      setError(null);
      field.current?.focus();
    } catch {
      setError("Couldn't read the clipboard. Type the code instead.");
    }
  }

  return (
    <Dialog
      title="Join with a code"
      onClose={close}
      testId="W-CHAT-03"
      initialFocus={field}
      description="Enter the 8-character code you were given."
      actions={
        <>
          <Button variant="secondary" onClick={close}>
            Cancel
          </Button>
          <Button
            variant="primary"
            testId="W-CHAT-03.join"
            loading={busy}
            rateLimitedUntil={limitedUntil}
            onClick={() => void submit()}
          >
            Join
          </Button>
        </>
      }
    >
      <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-3" noValidate>
        <label htmlFor="invite-code" className="type-label-l text-text-secondary">
          Invite code
        </label>
        <div className="flex items-center gap-2">
          <input
            ref={field}
            id="invite-code"
            data-testid="W-CHAT-03.code"
            value={code}
            onChange={(event) => {
              setCode(cleanCode(event.target.value));
              setError(null);
            }}
            autoComplete="off"
            autoCapitalize="characters"
            spellCheck={false}
            inputMode="text"
            placeholder="XXXXXXXX"
            aria-invalid={error ? true : undefined}
            aria-describedby={error ? 'invite-code-error' : undefined}
            className="h-14 min-w-0 flex-1 rounded-m border border-outline-subtle bg-surface-1 px-4 text-center font-mono type-title-l tracking-[0.4em] text-text-primary uppercase placeholder:text-text-tertiary focus:border-accent-text focus:outline-none aria-invalid:border-danger-text"
          />
          {canPaste && (
            <Button variant="ghost" size="s" icon="content_paste" onClick={() => void paste()}>
              Paste
            </Button>
          )}
        </div>
        {error && (
          <p
            id="invite-code-error"
            role="alert"
            data-testid="W-CHAT-03.error"
            className="flex items-start gap-2 type-body-m text-danger-text"
          >
            <Icon name="error" size={18} className="mt-px" />
            {error}
          </p>
        )}
        <button type="submit" hidden aria-hidden="true" tabIndex={-1} />
      </form>
    </Dialog>
  );
}
