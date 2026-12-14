import type { Schemas } from '@solaris/api-types';
import { useId, useState, type FormEvent, type ReactNode } from 'react';
import { Link } from 'react-router';
import { api } from '../../api/client.ts';
import { failureText } from './data.ts';
import { Dialog, ErrorLine } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

/** The longest display name, in characters (FR-07.3; the server's `MAX_DISPLAY_NAME_CHARS`). */
export const MAX_DISPLAY_NAME_CHARS = 50;

/** The longest bio, in characters (FR-07.3; the server's `MAX_BIO_CHARS`). */
export const MAX_BIO_CHARS = 300;

const FAILED = "Couldn't save. Your changes are still here. Try again.";
const ID = 'W-PROFILE-05.about-dialog';

/** Characters as the server counts them (code points, not UTF-16 units). */
const chars = (text: string) => [...text].length;

/**
 * Edit name and bio (W-PROFILE-05 `.edit-mode`, FR-07.3): a display name of 1–50 characters on
 * one line and a bio of up to 300 (blank removes it), saved with `PUT /api/profiles/me/about`.
 * The server's content filter may refuse them; the dialog then shows its reason and keeps the
 * texts. Leaving with changes asks first. `onSaved` runs once the server has the new texts.
 */
export function AboutDialog({
  username,
  name: initialName,
  bio: initialBio,
  onSaved,
  onClose,
}: {
  username: string;
  name: string;
  bio: string;
  onSaved: () => void;
  onClose: () => void;
}) {
  const [name, setName] = useState(initialName);
  const [bio, setBio] = useState(initialBio);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const fieldId = useId();

  const dirty = name !== initialName || bio !== initialBio;
  const nameChars = chars(name.trim());
  const valid =
    nameChars > 0 && nameChars <= MAX_DISPLAY_NAME_CHARS && chars(bio.trim()) <= MAX_BIO_CHARS;

  function leave() {
    if (busy) return;
    if (dirty) setAsking(true);
    else onClose();
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (busy || !valid) return;
    setBusy(true);
    setError(null);
    try {
      const body: Schemas['AboutRequest'] = {
        display_name: name.trim(),
        bio: bio.trim() ? bio : null,
      };
      await api<Schemas['AboutDto']>('/api/profiles/me/about', { method: 'PUT', body });
      onSaved();
    } catch (failure) {
      setError(failureText(failure, FAILED));
      setBusy(false);
    }
  }

  if (asking) {
    return (
      <Dialog key="ask" title="Discard changes?" onClose={() => setAsking(false)}>
        <div data-testid={`${ID}.discard-dialog`} className="space-y-4">
          <p className="text-sm text-neutral-300">
            You changed your name or bio. Leave without saving?
          </p>
          <div className="flex flex-wrap justify-end gap-2">
            <button
              type="button"
              data-testid={`${ID}.discard-dialog.cancel`}
              onClick={() => setAsking(false)}
              className={buttonStyles.quiet}
            >
              Keep editing
            </button>
            <button
              type="button"
              data-testid={`${ID}.discard-dialog.confirm`}
              onClick={onClose}
              className={buttonStyles.danger}
            >
              Discard
            </button>
          </div>
        </div>
      </Dialog>
    );
  }

  return (
    <Dialog key="edit" title="Name and bio" onClose={leave}>
      <form onSubmit={submit} data-testid={ID} className="space-y-4">
        <Field
          id={`${fieldId}-name`}
          label="Display name"
          count={`${chars(name)} / ${MAX_DISPLAY_NAME_CHARS}`}
          hint={
            <>
              @{username} · Change your username in{' '}
              <Link to="/settings/account" className="underline underline-offset-2">
                Account settings
              </Link>
            </>
          }
        >
          {(props) => (
            <input
              {...props}
              value={name}
              onChange={(e) => setName(e.target.value)}
              maxLength={MAX_DISPLAY_NAME_CHARS}
              disabled={busy}
              autoComplete="nickname"
              data-testid={`${ID}.name`}
              className={fieldStyle}
            />
          )}
        </Field>
        <Field id={`${fieldId}-bio`} label="Bio" count={`${chars(bio)} / ${MAX_BIO_CHARS}`}>
          {(props) => (
            <textarea
              {...props}
              value={bio}
              onChange={(e) => setBio(e.target.value)}
              maxLength={MAX_BIO_CHARS}
              rows={4}
              disabled={busy}
              data-testid={`${ID}.bio`}
              className={fieldStyle}
            />
          )}
        </Field>
        <ErrorLine text={error} />
        <div className="flex flex-wrap justify-end gap-2">
          <button
            type="button"
            data-close
            data-testid={`${ID}.cancel`}
            onClick={leave}
            disabled={busy}
            className={buttonStyles.quiet}
          >
            Cancel
          </button>
          <button
            type="submit"
            data-testid={`${ID}.save`}
            disabled={busy || !valid}
            className={buttonStyles.primary}
          >
            {busy ? 'Saving…' : error === FAILED ? 'Try again' : 'Save'}
          </button>
        </div>
      </form>
    </Dialog>
  );
}

/** A labelled field with its character count, read with the field, and an optional hint. */
function Field({
  id,
  label,
  count,
  hint,
  children,
}: {
  id: string;
  label: string;
  count: string;
  hint?: ReactNode;
  children: (props: { id: string; 'aria-describedby': string }) => ReactNode;
}) {
  const described = hint ? `${id}-count ${id}-hint` : `${id}-count`;
  return (
    <div className="space-y-1 text-sm">
      <div className="flex justify-between gap-2">
        <label htmlFor={id}>{label}</label>
        <span id={`${id}-count`} className="font-mono text-xs text-neutral-400">
          {count}
        </span>
      </div>
      {children({ id, 'aria-describedby': described })}
      {hint && (
        <p id={`${id}-hint`} className="text-xs text-neutral-400">
          {hint}
        </p>
      )}
    </div>
  );
}
