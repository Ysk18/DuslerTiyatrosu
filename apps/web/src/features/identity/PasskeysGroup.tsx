import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { ApiError } from '../../api/errors.ts';
import { setUser, useCurrentUser } from '../../api/session.ts';
import { Group, Row } from './AccountRows.tsx';
import { callWithFreshToken } from './bearer.ts';
import Dialog from './Dialog.tsx';
import { Field } from './parts.tsx';
import { copy, sentence } from './rules.ts';
import { buttonStyles } from './styles.ts';
import {
  credentialToJson,
  passkeysSupported,
  suggestedPasskeyName,
  toCreationOptions,
  wasCancelled,
} from './webauthn.ts';

type Passkey = Schemas['PasskeyInfo'];
type Open =
  | { kind: 'adding' }
  | { kind: 'naming'; passkey: Passkey; returnFocusTo: HTMLElement | null }
  | { kind: 'removing'; passkey: Passkey }
  | null;

/** The server's limit (spec §31). */
const MAX_PASSKEYS = 10;

const dateFormat = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
});

/** "Created 2 Nov 2026 · last used today" (W-ACCOUNT-01's PASSKEYS rows). */
function passkeyDates(passkey: Passkey, now = new Date()): string {
  const created = `Created ${dateFormat.format(new Date(passkey.created_at))}`;
  if (!passkey.last_used_at) return `${created} · not used yet`;
  const used = new Date(passkey.last_used_at);
  const day = (date: Date) => new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const days = Math.round((day(now).getTime() - day(used).getTime()) / 86_400_000);
  const when =
    days <= 0
      ? 'today'
      : days === 1
        ? 'yesterday'
        : days <= 30
          ? `${days} days ago`
          : `on ${dateFormat.format(used)}`;
  return `${created} · last used ${when}`;
}

/**
 * W-ACCOUNT-01's PASSKEYS group with the W-ACCOUNT-03 dialogs: the user's passkeys, "Add a
 * passkey" (the browser asks, then the new passkey is named) and Remove (asks first). Nothing
 * shows without WebAuthn in the browser or when the server has passkeys off (`404`).
 */
export default function PasskeysGroup({ onToast }: { onToast: (message: string) => void }) {
  const me = useCurrentUser();
  const [supported] = useState(passkeysSupported);
  const [passkeys, setPasskeys] = useState<Passkey[] | null>(null);
  const [off, setOff] = useState(false);
  const [loadFailed, setLoadFailed] = useState(false);
  const [open, setOpen] = useState<Open>(null);
  const adding = useRef<AbortController | null>(null);
  const addButton = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!supported) return;
    const controller = new AbortController();
    callWithFreshToken<Passkey[]>('/api/auth/passkeys', { signal: controller.signal })
      .then(setPasskeys)
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        if (error instanceof ApiError && error.status === 404) setOff(true);
        else setLoadFailed(true);
      });
    return () => controller.abort();
  }, [supported]);

  useEffect(() => () => adding.current?.abort(), []);

  // The session's `passkey_count` follows the list.
  useEffect(() => {
    if (passkeys !== null && me && me.passkey_count !== passkeys.length) {
      setUser({ ...me, passkey_count: passkeys.length });
    }
  }, [passkeys, me]);

  if (!supported || off) return null;

  function change(update: (list: Passkey[]) => Passkey[]) {
    setPasskeys((list) => update(list ?? []));
  }

  async function add() {
    if (adding.current) return;
    const request = new AbortController();
    adding.current = request;
    setOpen({ kind: 'adding' });
    let step: 'start' | 'finish' = 'start';
    try {
      const start = await callWithFreshToken<Schemas['PasskeyChallenge']>(
        '/api/auth/passkeys/register/start',
        { method: 'POST' },
      );
      if (request.signal.aborted) return;
      const credential = await navigator.credentials.create({
        ...toCreationOptions(start.options),
        signal: request.signal,
      });
      if (!credential) throw new DOMException('no passkey', 'NotAllowedError');
      step = 'finish';
      const added = await callWithFreshToken<Passkey>(
        '/api/auth/passkeys/register/finish',
        {
          method: 'POST',
          body: {
            challenge_id: start.challenge_id,
            credential: credentialToJson(credential as PublicKeyCredential),
            name: suggestedPasskeyName(navigator.userAgent),
          },
        },
        // The challenge is used up by the first try: a second one could only fail.
        { retry: false },
      );
      change((list) => [added, ...list]);
      // The add button gets the focus back: the dialog that opened this one is gone.
      setOpen({ kind: 'naming', passkey: added, returnFocusTo: addButton.current });
    } catch (error) {
      setOpen(null);
      if (wasCancelled(error)) return; // closed the browser's dialog, or Cancel: nothing to say
      onToast(addFailure(error, step, passkeys?.length ?? 0));
    } finally {
      adding.current = null;
    }
  }

  function cancelAdding() {
    adding.current?.abort();
    setOpen(null);
  }

  return (
    <Group testId="W-ACCOUNT-01.passkeys" title="PASSKEYS">
      {passkeys === null && !loadFailed && (
        <li role="status" className="px-4 py-3 text-sm text-neutral-400">
          Loading…
        </li>
      )}
      {loadFailed && (
        <li role="alert" className="px-4 py-3 text-sm text-neutral-400">
          Couldn't load your passkeys. Check your connection and try again.
        </li>
      )}
      {passkeys?.map((passkey) => (
        <Row
          key={passkey.id}
          testId="W-ACCOUNT-01.passkey"
          label={passkey.name}
          value={
            <span className="flex flex-col">
              {passkey.provider && <span>{passkey.provider}</span>}
              <span>{passkeyDates(passkey)}</span>
            </span>
          }
          action={
            <button
              type="button"
              data-testid="W-ACCOUNT-01.remove-passkey"
              aria-label={`Remove ${passkey.name}`}
              onClick={() => setOpen({ kind: 'removing', passkey })}
              className={buttonStyles.small}
            >
              Remove
            </button>
          }
        />
      ))}
      {passkeys !== null && (
        <li className="flex flex-wrap items-center gap-3 px-4 py-3">
          {passkeys.length === 0 && (
            <p className="min-w-0 flex-1 text-sm text-neutral-400">
              Passkeys let you log in with your fingerprint, face or screen lock instead of a
              password.
            </p>
          )}
          <button
            ref={addButton}
            type="button"
            data-testid="W-ACCOUNT-01.add-passkey"
            onClick={() => void add()}
            className={`${buttonStyles.small} ${passkeys.length === 0 ? '' : 'ml-auto'}`}
          >
            Add a passkey
          </button>
        </li>
      )}

      {open?.kind === 'adding' && (
        <Dialog
          testId="W-ACCOUNT-03.add-a-passkey-browser"
          title="Add a passkey"
          onClose={cancelAdding}
        >
          <p className="text-neutral-300">
            Your browser will ask you to confirm with your fingerprint, face or screen lock.
          </p>
          <div className="flex justify-end">
            <button
              type="button"
              data-testid="W-ACCOUNT-03.cancel"
              onClick={cancelAdding}
              className={buttonStyles.small}
            >
              Cancel
            </button>
          </div>
        </Dialog>
      )}
      {open?.kind === 'naming' && (
        <NameDialog
          passkey={open.passkey}
          returnFocusTo={open.returnFocusTo}
          onClose={() => setOpen(null)}
          onRenamed={(renamed) => {
            change((list) => list.map((item) => (item.id === renamed.id ? renamed : item)));
            setOpen(null);
          }}
          onGone={() => {
            change((list) => list.filter((item) => item.id !== open.passkey.id));
            setOpen(null);
          }}
        />
      )}
      {open?.kind === 'removing' && (
        <RemoveDialog
          passkey={open.passkey}
          onClose={() => setOpen(null)}
          onRemoved={() => {
            change((list) => list.filter((item) => item.id !== open.passkey.id));
            setOpen(null);
            onToast('Passkey removed.');
          }}
          onFailed={(message) => {
            setOpen(null);
            onToast(message);
          }}
        />
      )}
    </Group>
  );
}

/** W-ACCOUNT-03.name-the-passkey: the name it was added with, to keep (Skip) or change (Save). */
function NameDialog({
  passkey,
  returnFocusTo,
  onClose,
  onRenamed,
  onGone,
}: {
  passkey: Passkey;
  returnFocusTo: HTMLElement | null;
  onClose: () => void;
  onRenamed: (passkey: Passkey) => void;
  onGone: () => void;
}) {
  const [name, setName] = useState(passkey.name);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function save(event: FormEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    if (trimmed === passkey.name) return onClose();
    if (!trimmed) return setError('Enter a name.');
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      onRenamed(
        await callWithFreshToken<Passkey>(`/api/auth/passkeys/${encodeURIComponent(passkey.id)}`, {
          method: 'PATCH',
          body: { name: trimmed },
        }),
      );
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 404) return onGone();
      if (failure instanceof ApiError && failure.code === 'validation') {
        setError(sentence(failure.message));
      } else setError(changeFailure(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      testId="W-ACCOUNT-03.name-the-passkey"
      title="Passkey added"
      onClose={onClose}
      returnFocusTo={returnFocusTo}
    >
      <form noValidate onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
        <p className="text-neutral-300">Give it a name so you can recognise it later.</p>
        <Field
          testId="W-ACCOUNT-03.name"
          label="Name"
          maxLength={64}
          value={name}
          onChange={(event) => setName(event.target.value)}
          error={error}
        />
        <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
          <button
            type="button"
            data-testid="W-ACCOUNT-03.skip"
            onClick={onClose}
            className={buttonStyles.small}
          >
            Skip
          </button>
          <button
            type="submit"
            data-testid="W-ACCOUNT-03.save"
            disabled={busy}
            aria-busy={busy}
            className={`${buttonStyles.small} border-0 bg-rose-700 text-white hover:bg-rose-600`}
          >
            Save
          </button>
        </div>
      </form>
    </Dialog>
  );
}

/** W-ACCOUNT-03.remove-a-passkey: asks before removing. */
function RemoveDialog({
  passkey,
  onClose,
  onRemoved,
  onFailed,
}: {
  passkey: Passkey;
  onClose: () => void;
  onRemoved: () => void;
  onFailed: (message: string) => void;
}) {
  const [busy, setBusy] = useState(false);

  async function remove() {
    if (busy) return;
    setBusy(true);
    try {
      await callWithFreshToken(`/api/auth/passkeys/${encodeURIComponent(passkey.id)}`, {
        method: 'DELETE',
      });
      onRemoved();
    } catch (failure) {
      // Already gone (removed in another tab): the same outcome.
      if (failure instanceof ApiError && failure.status === 404) onRemoved();
      else onFailed(changeFailure(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      testId="W-ACCOUNT-03.remove-a-passkey"
      title={`Remove "${passkey.name}"?`}
      onClose={onClose}
    >
      <p className="text-neutral-300">
        You won't be able to log in with this passkey any more. Your other ways to log in stay.
      </p>
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        <button
          type="button"
          data-testid="W-ACCOUNT-03.cancel"
          onClick={onClose}
          className={buttonStyles.small}
        >
          Cancel
        </button>
        <button
          type="button"
          data-testid="W-ACCOUNT-03.remove"
          disabled={busy}
          aria-busy={busy}
          onClick={() => void remove()}
          className={buttonStyles.dangerConfirm}
        >
          Remove passkey
        </button>
      </div>
    </Dialog>
  );
}

function tooMany(failure: ApiError): string {
  const minutes = Math.max(1, Math.ceil((failure.retryAfterSeconds ?? 60) / 60));
  return `Too many attempts. Try again in ${minutes} ${minutes === 1 ? 'minute' : 'minutes'}.`;
}

/** What to say when adding a passkey did not work. */
function addFailure(error: unknown, step: 'start' | 'finish', count: number): string {
  // The browser refuses a passkey the account already has (`excludeCredentials`).
  if (error instanceof DOMException && error.name === 'InvalidStateError') {
    return 'This passkey is already added to your account.';
  }
  if (!(error instanceof ApiError)) return copy.failed;
  if (error.code === 'conflict') {
    return step === 'start' || count >= MAX_PASSKEYS
      ? `You can have up to ${MAX_PASSKEYS} passkeys. Remove one to add another.`
      : 'This passkey is already added to your account.';
  }
  if (error.code === 'rate_limited') return tooMany(error);
  if (error.code === 'validation') return "Couldn't add the passkey. Try again.";
  if (error.status === 404) return "Passkeys aren't available right now.";
  return error.status === 0 ? copy.noConnection : copy.failed;
}

/** What to say when renaming or removing a passkey did not work. */
function changeFailure(error: unknown): string {
  if (!(error instanceof ApiError)) return copy.failed;
  if (error.code === 'rate_limited') return tooMany(error);
  return error.status === 0 ? copy.noConnection : copy.failed;
}
