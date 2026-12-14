import type { Schemas } from '@solaris/api-types';
import { useId, useState, type FormEvent } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { ACCOUNT_TYPES } from './verification.ts';
import { StatusCard } from './verificationParts.tsx';

type AccountType = Schemas['AccountType'];
type MyApplication = Schemas['MyApplication'];

/** The server's limits (identity `verification::domain`), checked here first. */
const DESCRIPTION_MIN = 20;
const DESCRIPTION_MAX = 1000;

const chars = (text: string) => [...text].length;

/** An https address with a host and no user part, as the server accepts it. */
function isWebLink(text: string): boolean {
  if (/\s/.test(text) || !/^https:\/\//i.test(text)) return false;
  try {
    const url = new URL(text);
    return url.protocol === 'https:' && url.hostname.includes('.') && url.username === '';
  } catch {
    return false;
  }
}

interface Errors {
  type?: string;
  description?: string;
  link?: string;
}

function check(type: AccountType | null, description: string, link: string): Errors {
  const errors: Errors = {};
  if (type === null) errors.type = 'Choose the kind of account.';
  const length = chars(description.trim());
  if (length === 0) {
    errors.description = 'Tell us a little about the account. This field is required.';
  } else if (length < DESCRIPTION_MIN) {
    errors.description = `Write at least ${DESCRIPTION_MIN} characters.`;
  } else if (length > DESCRIPTION_MAX) {
    errors.description = `Write at most ${DESCRIPTION_MAX} characters.`;
  }
  if (!isWebLink(link.trim())) errors.link = 'Enter a full web address, like https://example.com';
  return errors;
}

type Failure = { kind: 'offline' } | { kind: 'refused'; message: string };

/**
 * The application form (W-VERIFIED-02, FR-03.1). After a rejection or a removed tick,
 * `previous` fills in the last answers, and a rejection's card stays above the form.
 */
export default function VerificationForm({
  previous,
  onCancel,
  onSent,
  onConflict,
}: {
  previous: MyApplication | null;
  onCancel: () => void;
  onSent: (app: MyApplication) => void;
  /** Already verified or pending (another tab, another device): read the status again. */
  onConflict: () => void;
}) {
  const id = useId();
  const [type, setType] = useState<AccountType | null>(previous?.account_type ?? null);
  const [description, setDescription] = useState(previous?.description ?? '');
  const [link, setLink] = useState(previous?.link ?? '');
  const [errors, setErrors] = useState<Errors>({});
  const [sending, setSending] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    const found = check(type, description, link);
    setErrors(found);
    setFailure(null);
    if (Object.keys(found).length > 0 || type === null) return;
    setSending(true);
    try {
      const app = await api<MyApplication>('/api/verification/applications', {
        method: 'POST',
        body: { account_type: type, description: description.trim(), link: link.trim() },
      });
      onSent(app);
    } catch (error) {
      setSending(false);
      if (error instanceof ApiError && error.code === 'conflict') {
        onConflict();
      } else if (error instanceof ApiError && (error.status === 422 || error.status === 429)) {
        setFailure({ kind: 'refused', message: error.message });
      } else {
        setFailure({ kind: 'offline' });
      }
    }
  };

  const field = 'rounded-lg border bg-neutral-900 px-3 py-2 text-neutral-100';
  const border = (bad: boolean) => (bad ? 'border-orange-400' : 'border-neutral-600');

  return (
    <div data-testid="W-VERIFIED-02" className="flex flex-col gap-6">
      {previous?.status === 'rejected' && <StatusCard app={previous} compact />}
      <header className="flex flex-col gap-2">
        <p className="text-xs font-semibold tracking-widest text-rose-400">VERIFIED ACCOUNT</p>
        <h1 className="text-4xl font-extrabold tracking-tight uppercase">
          Apply for the blue tick
        </h1>
      </header>
      <form noValidate onSubmit={submit} className="flex flex-col gap-5">
        <fieldset
          aria-describedby={errors.type ? `${id}-type-error` : undefined}
          className="flex flex-col gap-3"
        >
          <legend className="mb-3 text-lg font-bold">Account type</legend>
          <div className="grid gap-3 sm:grid-cols-2">
            {ACCOUNT_TYPES.map((entry) => (
              <label
                key={entry.value}
                data-testid={`W-VERIFIED-02.type.${entry.value.replaceAll('_', '-')}`}
                className={`flex cursor-pointer gap-3 rounded-lg p-3 ${
                  type === entry.value
                    ? 'border-2 border-rose-500 bg-rose-950/60'
                    : 'border border-neutral-700 bg-neutral-900'
                }`}
              >
                <input
                  type="radio"
                  name={`${id}-type`}
                  value={entry.value}
                  checked={type === entry.value}
                  onChange={() => setType(entry.value)}
                  className="mt-1 accent-rose-500"
                />
                <span className="flex flex-col">
                  <span className="font-semibold">{entry.label}</span>
                  <span className="text-sm text-neutral-400">{entry.description}</span>
                </span>
              </label>
            ))}
          </div>
          {errors.type && (
            <p id={`${id}-type-error`} className="text-sm text-orange-400">
              {errors.type}
            </p>
          )}
        </fieldset>

        <div className="flex flex-col gap-1">
          <label htmlFor={`${id}-description`} className="font-semibold">
            Description
          </label>
          <textarea
            id={`${id}-description`}
            data-testid="W-VERIFIED-02.description"
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            rows={4}
            aria-invalid={errors.description ? true : undefined}
            aria-describedby={`${id}-description-count${errors.description ? ` ${id}-description-error` : ''}`}
            className={`${field} ${border(!!errors.description)}`}
          />
          <div className="flex justify-between gap-3 text-sm">
            <span id={`${id}-description-error`} className="text-orange-400">
              {errors.description}
            </span>
            <span id={`${id}-description-count`} className="shrink-0 text-neutral-400">
              {chars(description)} / {DESCRIPTION_MAX}
            </span>
          </div>
        </div>

        <div className="flex flex-col gap-1">
          <label htmlFor={`${id}-link`} className="font-semibold">
            Supporting link
          </label>
          <input
            id={`${id}-link`}
            data-testid="W-VERIFIED-02.link"
            type="url"
            inputMode="url"
            autoComplete="url"
            value={link}
            onChange={(event) => setLink(event.target.value)}
            aria-invalid={errors.link ? true : undefined}
            aria-describedby={errors.link ? `${id}-link-error` : undefined}
            className={`${field} ${border(!!errors.link)}`}
          />
          {errors.link && (
            <p id={`${id}-link-error`} className="text-sm text-orange-400">
              {errors.link}
            </p>
          )}
        </div>

        <p className="text-sm text-neutral-400">
          The Solaris team reviews each application by hand and may open your link.
        </p>

        {failure && (
          <div
            role="alert"
            data-testid="W-VERIFIED-02.error"
            className="rounded-lg border border-orange-800 bg-orange-950/50 p-3"
          >
            {failure.kind === 'offline' ? (
              <>
                <p className="font-semibold">Couldn&apos;t send your application</p>
                <p className="text-sm text-neutral-300">
                  Your answers are kept. Check your connection and try again.
                </p>
              </>
            ) : (
              <p>{failure.message}</p>
            )}
          </div>
        )}

        <div className="flex justify-end gap-3">
          <button
            type="button"
            onClick={onCancel}
            data-testid="W-VERIFIED-02.cancel"
            className="rounded-full border border-neutral-600 px-5 py-2 font-semibold hover:bg-neutral-800"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={sending}
            data-testid="W-VERIFIED-02.send"
            className="rounded-full bg-rose-500 px-5 py-2 font-semibold text-neutral-950 hover:bg-rose-400 disabled:opacity-60"
          >
            {sending ? 'Sending' : 'Send application'}
          </button>
        </div>
      </form>
    </div>
  );
}
