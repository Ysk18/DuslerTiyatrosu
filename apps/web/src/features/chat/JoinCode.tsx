import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { paths } from '../../app/paths.ts';
import { Button, cx, Dialog, Icon, useToast } from '../../design/index.ts';
import { cleanCode, INVALID_CODE, INVITE_CODE, INVITE_CODE_LENGTH, joinErrorText } from './data.ts';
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
  const { reloadRooms, phone } = useRoomsContext();
  const navigate = useNavigate();
  const { show } = useToast();
  const [code, setCode] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const field = useRef<HTMLInputElement>(null);
  const canPaste = typeof navigator !== 'undefined' && Boolean(navigator.clipboard?.readText);
  const offered = useClipboardCode(canPaste);
  const complete = code.length === INVITE_CODE_LENGTH;

  // Over a room: back to it, with its half-written message.
  const over = useOverRoom();
  const close = () =>
    over ? navigate(paths.room(over), { replace: true }) : navigate(paths.chat());

  async function submit(event?: FormEvent) {
    event?.preventDefault();
    if (busy) return;
    if (!complete) {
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
      title="Join with code"
      onClose={close}
      testId="W-CHAT-03"
      initialFocus={field}
      description="Enter the 8-character code you were given."
      actions={
        <>
          {/* On a phone the sheet has only Join; ✕ closes it (W-CHAT-03.phone). */}
          {!phone && (
            <Button variant="secondary" onClick={close}>
              Cancel
            </Button>
          )}
          <Button
            // Off until all eight are in; pressed before that, it says so.
            variant={complete ? 'primary' : 'secondary'}
            aria-disabled={!complete || undefined}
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
        {/* One field drawn as eight boxes: typing, pasting and reading aloud work as in any
            other, and only its own letters are hidden. */}
        <div className="group relative">
          <span aria-hidden="true" className="grid grid-cols-8 gap-1.5">
            {Array.from({ length: INVITE_CODE_LENGTH }, (_, index) => (
              <span
                key={index}
                className={cx(
                  'grid h-13 min-w-0 place-items-center rounded-m border bg-surface-1 font-mono type-title-l font-semibold',
                  error
                    ? 'border-danger-text'
                    : index === Math.min(code.length, INVITE_CODE_LENGTH - 1)
                      ? 'border-outline-strong group-focus-within:border-accent-text group-focus-within:ring-1 group-focus-within:ring-accent-text'
                      : 'border-outline-strong',
                )}
              >
                {code[index]}
              </span>
            ))}
          </span>
          <input
            ref={field}
            data-testid="W-CHAT-03.code"
            aria-label="Invite code"
            value={code}
            onChange={(event) => {
              setCode(cleanCode(event.target.value));
              setError(null);
            }}
            autoComplete="off"
            autoCapitalize="characters"
            spellCheck={false}
            inputMode="text"
            aria-invalid={error ? true : undefined}
            aria-describedby={error ? 'invite-code-error' : undefined}
            className="absolute inset-0 size-full bg-transparent text-transparent caret-transparent outline-none selection:bg-transparent"
          />
        </div>
        {canPaste && !phone && !complete && (
          <div className="flex min-h-14 items-center gap-3 rounded-m bg-surface-1 py-2 pr-3 pl-3.5 type-body-m">
            <Icon name="content_paste" size={22} className="text-text-secondary" />
            <span className="min-w-0 flex-1">
              Paste{' '}
              {offered && <b className="font-mono font-semibold text-text-primary">{offered}</b>}{' '}
              from your clipboard?
            </span>
            <Button variant="secondary" size="s" onClick={() => void paste()}>
              Paste
            </Button>
          </div>
        )}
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

/**
 * The code in the clipboard, when there is one and the browser already lets the page look: it is
 * never asked for permission only to draw this line. Text that cannot be a code is never shown.
 */
function useClipboardCode(readable: boolean): string | null {
  const [code, setCode] = useState<string | null>(null);
  useEffect(() => {
    if (!readable) return;
    let live = true;
    async function look() {
      const allowed = await navigator.permissions?.query({
        name: 'clipboard-read' as PermissionName,
      });
      if (allowed?.state !== 'granted') return;
      const text = (await navigator.clipboard.readText()).trim();
      if (live && INVITE_CODE.test(text)) setCode(text.toUpperCase());
    }
    // A browser that does not know this permission throws: then the line names no code.
    look().catch(() => {});
    return () => {
      live = false;
    };
  }, [readable]);
  return code;
}
