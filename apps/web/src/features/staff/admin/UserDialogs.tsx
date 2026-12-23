import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useRef, useState } from 'react';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { useCurrentUser } from '../../../api/session.ts';
import GoogleButton from '../../../auth/GoogleButton.tsx';
import { googleClientId } from '../../../auth/google.ts';
import { copy } from '../../../auth/rules.ts';
import {
  Avatar,
  Banner,
  Button,
  Chip,
  cx,
  Dialog,
  Icon,
  TextField,
} from '../../../design/index.ts';
import {
  actionError,
  type AdminUser,
  deciderLine,
  formatDay,
  formatLongDateTime,
  formatLongDay,
  isStale,
  localDay,
  paths,
  REASON_MAX,
  ROLE_LABELS,
  ROLES,
  type UserRole,
} from '../adminData.ts';
import { Effects } from '../parts.tsx';

const DAY = 24 * 60 * 60 * 1000;
/** The API's limit on the revoke reason (`RevokeRequest.reason`). */
const REVOKE_MAX = 500;

/**
 * Who the dialog is about. The title already names them, and the admin API has no display name,
 * so the line adds only what is new (WST-023).
 */
function Who({ user }: { user: AdminUser }) {
  return (
    <div className="flex items-center gap-2.5 rounded-m bg-surface-1 px-2.5 py-2">
      <Avatar name={user.username} size="s" />
      <p className="min-w-0 type-body-m text-text-secondary">
        <span className="type-label-l text-text-primary">{ROLE_LABELS[user.role]}</span> ·
        registered {formatDay(user.registered_at)}
      </p>
    </div>
  );
}

/** A failed action, inside the dialog: the dialog stays open with everything filled in. */
function ActionError({ testId, children }: { testId: string; children: ReactNode }) {
  return (
    <Banner variant="inline" tone="danger" testId={testId}>
      {children}
    </Banner>
  );
}

const ROLE_TEXTS: Record<UserRole, string> = {
  user: 'Uses Solaris as usual. No staff tools.',
  moderator:
    'Works the moderation queue: hides content, handles reports and can suspend for up to 30 days.',
  admin:
    'Everything a moderator can do, plus users, roles, suspensions, verification and statistics.',
};

/** The answers to a refused confirmation of a role change (ADR 0037). */
const WRONG_PASSWORD = "Your password is incorrect. The role wasn't changed.";
const GOOGLE_REFUSED =
  "Couldn't confirm with Google. Use the Google account connected to Solaris. The role wasn't changed.";

/**
 * W-ADMIN-04: give a user another role (FR-04.3). Every change is confirmed in the same request
 * with the acting Admin's password, or for an Admin without one by signing in with their Google
 * account again (a fresh ID token), as account deletion is (SR-08, ADR 0037). Every Admin and the
 * user get the notice E-06 afterwards.
 */
export function ChangeRoleDialog({
  user,
  onClose,
  onStale,
  onChanged,
}: {
  user: AdminUser;
  onClose: () => void;
  onStale: () => void;
  onChanged: (role: UserRole) => void;
}) {
  const me = useCurrentUser();
  const hasPassword = me?.has_password ?? true;
  const googleHere = googleClientId() !== null;
  const [role, setRole] = useState<UserRole>(user.role);
  const [confirmation, setConfirmation] = useState('');
  const [confirmationError, setConfirmationError] = useState<string | null>(null);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const chosen = useRef<HTMLInputElement>(null);
  const passwordField = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  async function confirm() {
    if (!confirmation) return;
    setSending(true);
    setError(null);
    setConfirmationError(null);
    try {
      await api(paths.role(user.id), {
        method: 'PUT',
        body: hasPassword
          ? { role, password: confirmation }
          : { role, google_id_token: confirmation },
      });
      onChanged(role);
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 422) {
        setConfirmationError(hasPassword ? WRONG_PASSWORD : GOOGLE_REFUSED);
        // A Google confirmation is used up: the Admin confirms again.
        if (!hasPassword) setConfirmation('');
        else passwordField.current?.focus();
      } else {
        setError(actionError(failure, 'role', user.username));
        if (isStale(failure)) onStale();
      }
      setSending(false);
    }
  }

  return (
    <Dialog
      titleStyle="plain"
      testId="W-ADMIN-04"
      title={`Change role for @${user.username}`}
      onClose={() => !sending && onClose()}
      initialFocus={chosen}
      actions={
        <>
          <Button variant="secondary" disabled={sending} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            testId="W-ADMIN-04.confirm"
            disabled={role === user.role || !confirmation}
            loading={sending}
            loadingLabel="Saving"
            onClick={() => void confirm()}
          >
            Make {ROLE_LABELS[role]}
          </Button>
        </>
      }
    >
      <Who user={user} />
      <p className="type-body-m text-text-secondary">
        The new role applies from their next request. Every Admin and @{user.username} get an e-mail
        about the change.
      </p>
      <fieldset className="flex flex-col gap-2">
        <legend className="sr-only">Role</legend>
        {ROLES.map((option) => (
          <label
            key={option}
            className={cx(
              'flex cursor-pointer gap-3 rounded-m border p-3 transition-colors duration-fast',
              option === role
                ? 'border-accent-text bg-accent-container'
                : 'border-outline-subtle hover:bg-surface-2',
            )}
          >
            <input
              ref={option === role ? chosen : undefined}
              type="radio"
              name="role"
              value={option}
              checked={option === role}
              onChange={() => setRole(option)}
              data-testid={`W-ADMIN-04.role-${option}`}
              aria-describedby={`W-ADMIN-04-${option}`}
              className="mt-0.5 size-5 shrink-0 cursor-pointer appearance-none rounded-full border-2 border-outline-strong checked:border-6 checked:border-accent-text"
            />
            <span className="flex min-w-0 flex-col gap-0.5">
              <span className="flex items-center gap-2 type-label-l text-text-primary">
                {ROLE_LABELS[option]}
                {option === user.role && (
                  <span className="rounded-xs border border-outline-subtle px-1.5 type-mono-s text-text-secondary">
                    Current
                  </span>
                )}
              </span>
              <span id={`W-ADMIN-04-${option}`} className="type-body-m text-text-secondary">
                {ROLE_TEXTS[option]}
              </span>
            </span>
          </label>
        ))}
      </fieldset>
      {hasPassword ? (
        <TextField
          testId="W-ADMIN-04.password"
          label="Your password"
          hint="Enter your password to confirm the change."
          type="password"
          name="current-password"
          autoComplete="current-password"
          inputRef={passwordField}
          value={confirmation}
          onChange={(next) => {
            setConfirmation(next);
            setConfirmationError(null);
          }}
          error={confirmationError}
        />
      ) : googleHere ? (
        <div className="flex flex-col gap-3">
          <p className="type-body-m text-text-secondary">
            {confirmation ? 'Confirmed with Google.' : 'Sign in with Google again to confirm.'}
          </p>
          {!confirmation && (
            <GoogleButton
              testId="W-ADMIN-04.google"
              text="continue_with"
              onCredential={(credential) => {
                setConfirmationError(null);
                setConfirmation(credential);
              }}
              onUnavailable={() => setConfirmationError(copy.failed)}
            />
          )}
          {confirmationError && (
            <p
              role="alert"
              data-testid="W-ADMIN-04.confirmation-error"
              className="type-body-m text-danger-text"
            >
              {confirmationError}
            </p>
          )}
        </div>
      ) : (
        <p className="type-body-m text-text-secondary">
          Google sign-in is not available here. Set a password first, then confirm with it.
        </p>
      )}
      {error && <ActionError testId="W-ADMIN-04.error">{error}</ActionError>}
    </Dialog>
  );
}

const CHIPS = ['Spam', 'Harassment', 'Repeated violations', 'Other'] as const;
const DURATIONS = ['1 day', '7 days', '30 days', 'Custom date', 'Until lifted'] as const;
type Duration = (typeof DURATIONS)[number];
const DAYS: Partial<Record<Duration, number>> = { '1 day': 1, '7 days': 7, '30 days': 30 };

/** A chip's text at the start of the reason ("Spam: "); "Other" adds none. */
const prefix = (chip: string) => (chip === 'Other' ? '' : `${chip}: `);

/** The reason without a chip's prefix, and the chip it had. */
function split(reason: string): { chip: string | null; rest: string } {
  for (const chip of CHIPS) {
    const start = prefix(chip);
    if (start && reason.startsWith(start)) return { chip, rest: reason.slice(start.length) };
  }
  return { chip: null, rest: reason };
}

/** 23:59 local time on a `YYYY-MM-DD` day, or `null`. */
function endOfDay(value: string): Date | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) return null;
  return new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]), 23, 59);
}

/** The time of the click that sends the suspension (read in the handler, never in render). */
const clickTime = () => Date.now();

/** The end to send at `now`: an ISO time, `null` (until lifted), or `undefined` (no valid date). */
function endFor(duration: Duration, custom: Date | null, now: number): string | null | undefined {
  const days = DAYS[duration];
  if (days !== undefined) return new Date(now + days * DAY).toISOString();
  if (duration === 'Until lifted') return null;
  return custom && custom.getTime() > now ? custom.toISOString() : undefined;
}

const kebab = (text: string) => text.toLowerCase().replace(/\s+/g, '-');

/**
 * W-ADMIN-05: suspend a user (FR-04.4, FR-02.10). The reason is required (the user sees it on
 * the suspended screen); a chip only starts it ("Spam: "), so a chip alone is no reason
 * (UI-166). The end is 1, 7 or 30 days from now, 23:59 of a chosen day, or none.
 */
export function SuspendDialog({
  user,
  onClose,
  onStale,
  onSuspended,
}: {
  user: AdminUser;
  onClose: () => void;
  onStale: () => void;
  onSuspended: (endsAt: string | null) => void;
}) {
  const [reason, setReason] = useState('');
  const [duration, setDuration] = useState<Duration>('7 days');
  const [date, setDate] = useState('');
  const [reasonError, setReasonError] = useState(false);
  const [dateError, setDateError] = useState(false);
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const reasonField = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const dateField = useRef<HTMLInputElement>(null);
  const [openedAt] = useState(() => Date.now());
  const { chip, rest } = split(reason);
  const custom = endOfDay(date);

  function pick(next: string) {
    setReason(prefix(next) + rest);
    setReasonError(false);
    reasonField.current?.focus();
  }

  async function confirm() {
    const trimmed = reason.trim();
    if (!trimmed || (chip !== null && !rest.trim())) {
      setReasonError(true);
      reasonField.current?.focus();
      return;
    }
    const end = endFor(duration, custom, clickTime());
    if (end === undefined) {
      setDateError(true);
      dateField.current?.focus();
      return;
    }
    setSending(true);
    setFailed(null);
    try {
      await api(paths.suspension(user.id), {
        method: 'POST',
        body: { reason: trimmed, ends_at: end },
      });
      onSuspended(end);
    } catch (error) {
      setFailed(actionError(error, 'suspend', user.username));
      if (isStale(error)) onStale();
      setSending(false);
    }
  }

  const days = DAYS[duration];
  const until =
    days !== undefined
      ? `Ends ${formatLongDateTime(new Date(openedAt + days * DAY).toISOString())} (your time zone)`
      : duration === 'Until lifted'
        ? 'No end date. It lasts until an admin lifts it.'
        : custom
          ? `Ends ${formatLongDay(custom.toISOString())}, 23:59 (your time zone)`
          : '';

  return (
    <Dialog
      titleStyle="plain"
      testId="W-ADMIN-05"
      size="l"
      title={`Suspend @${user.username}?`}
      onClose={() => !sending && onClose()}
      initialFocus={reasonField}
      actions={
        <>
          <Button variant="secondary" disabled={sending} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="destructive-confirm"
            testId="W-ADMIN-05.confirm"
            loading={sending}
            loadingLabel="Suspending"
            onClick={() => void confirm()}
          >
            {failed ? 'Try again' : 'Suspend user'}
          </Button>
        </>
      }
    >
      <Who user={user} />
      <div className="flex flex-col gap-2">
        <p className="type-label-m text-text-secondary">Reason · required</p>
        <div className="flex flex-wrap gap-2">
          {CHIPS.map((name) => (
            <Chip
              key={name}
              label={name}
              selected={chip === name || (name === 'Other' && chip === null && reason !== '')}
              onToggle={() => pick(name)}
            />
          ))}
        </div>
        <TextField
          label="Reason"
          hideLabel
          multiline
          rows={2}
          inputRef={reasonField}
          value={reason}
          counterLimit={REASON_MAX}
          placeholder="Write the reason the user will see"
          testId="W-ADMIN-05.reason"
          error={
            reasonError ? 'Add a reason. The user sees it on the suspended screen.' : undefined
          }
          onChange={(next) => {
            setReason(next);
            setReasonError(false);
          }}
        />
      </div>
      <fieldset className="flex flex-col gap-2">
        <legend className="mb-1.5 type-label-m text-text-secondary">Duration</legend>
        <div className="grid grid-cols-2 overflow-hidden rounded-m border border-outline-strong tablet:grid-cols-5">
          {DURATIONS.map((option) => (
            <label
              key={option}
              data-testid={`W-ADMIN-05.duration-${kebab(option)}`}
              className={cx(
                'relative flex h-10 cursor-pointer items-center justify-center border-outline-subtle px-2 text-center type-label-l transition-colors duration-fast not-last:border-r has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-accent-text max-tablet:border-b',
                duration === option
                  ? 'bg-accent-container text-text-primary'
                  : 'text-text-secondary hover:bg-surface-2',
              )}
            >
              <input
                type="radio"
                name="duration"
                value={option}
                checked={duration === option}
                onChange={() => {
                  setDuration(option);
                  setDateError(false);
                }}
                className="absolute inset-0 cursor-pointer appearance-none opacity-0"
              />
              {option}
            </label>
          ))}
        </div>
        {duration === 'Custom date' && (
          <div className="flex flex-col gap-1">
            <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1">
              <input
                ref={dateField}
                type="date"
                aria-label="End date"
                value={date}
                min={localDay(openedAt)}
                data-testid="W-ADMIN-05.custom-date"
                aria-invalid={dateError || undefined}
                onChange={(event) => {
                  setDate(event.target.value);
                  setDateError(false);
                }}
                className={cx(
                  'h-10 w-45 rounded-m border bg-surface-1 px-2.5 type-body-m text-text-primary',
                  dateError ? 'border-danger-text' : 'border-outline-strong',
                )}
              />
              {until && <p className="type-body-m text-text-secondary">{until}</p>}
            </div>
            {dateError && (
              <p role="alert" className="type-body-m text-danger-text">
                Choose a date in the future.
              </p>
            )}
          </div>
        )}
        {until && duration !== 'Custom date' && (
          <p className="type-body-m text-text-secondary">{until}</p>
        )}
      </fieldset>
      <Effects
        title="What happens"
        effects={[
          [
            'logout',
            'Their next request is refused, and they see the suspended screen with your reason.',
          ],
          ['link_off', 'Their open connections close (chat and live updates).'],
          [
            'visibility_off',
            'Their profile, reviews and messages are hidden from everyone except staff.',
          ],
          duration === 'Until lifted'
            ? ['event_available', 'It lasts until an admin lifts it.']
            : ['event_available', 'It ends by itself at the end date. You can lift it earlier.'],
        ]}
      />
      {failed && <ActionError testId="W-ADMIN-05.error">{failed}</ActionError>}
    </Dialog>
  );
}

/** W-ADMIN-06: lift a suspension early, with a reason kept in the history (FR-04.4). */
export function LiftDialog({
  user,
  suspension,
  onClose,
  onStale,
  onLifted,
}: {
  user: AdminUser;
  suspension: Schemas['ActiveSuspension'];
  onClose: () => void;
  onStale: () => void;
  onLifted: () => void;
}) {
  const [reason, setReason] = useState('');
  const [missing, setMissing] = useState(false);
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const field = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  async function confirm() {
    const trimmed = reason.trim();
    if (!trimmed) {
      setMissing(true);
      field.current?.focus();
      return;
    }
    setSending(true);
    setFailed(null);
    try {
      await api(paths.suspension(user.id), { method: 'DELETE', body: { reason: trimmed } });
      onLifted();
    } catch (error) {
      setFailed(actionError(error, 'lift', user.username));
      if (isStale(error)) onStale();
      setSending(false);
    }
  }

  const by = deciderLine(suspension.by, suspension.origin);
  return (
    <Dialog
      titleStyle="plain"
      testId="W-ADMIN-06"
      title={`Lift the suspension for @${user.username}?`}
      onClose={() => !sending && onClose()}
      initialFocus={field}
      actions={
        <>
          <Button variant="secondary" disabled={sending} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            testId="W-ADMIN-06.confirm"
            loading={sending}
            loadingLabel="Lifting"
            onClick={() => void confirm()}
          >
            Lift suspension
          </Button>
        </>
      }
    >
      <p className="type-body-l text-text-secondary">
        They can use Solaris again from their next request, and their profile, reviews and messages
        become visible again.
      </p>
      <div className="flex flex-col gap-2 rounded-m bg-surface-2 p-4">
        <p className="type-mono-s text-text-tertiary">Current suspension</p>
        <p className="flex items-start gap-2 type-label-l text-text-primary">
          <Icon name="block" size={18} className="mt-px shrink-0 text-danger-text" />
          <span>
            {suspension.ends_at ? `Until ${formatLongDay(suspension.ends_at)}` : 'Until lifted'}
            {by && <span className="font-regular text-text-secondary"> · {by}</span>}
          </span>
        </p>
        <p className="flex items-start gap-2 type-body-m [overflow-wrap:anywhere] text-text-secondary">
          <Icon name="notes" size={18} className="mt-px shrink-0" />
          {suspension.reason}
        </p>
      </div>
      <TextField
        label="Reason · required"
        hint="Why you lift it. Only staff see it, in the history."
        multiline
        rows={3}
        inputRef={field}
        value={reason}
        counterLimit={REASON_MAX}
        testId="W-ADMIN-06.reason"
        error={missing ? "Add a reason. It is kept in the user's history." : undefined}
        onChange={(next) => {
          setReason(next);
          setMissing(false);
        }}
      />
      {failed && <ActionError testId="W-ADMIN-06.error">{failed}</ActionError>}
    </Dialog>
  );
}

/** W-ADMIN-07: take a blue tick away (FR-03.5); the user sees the reason on their status card. */
export function RevokeDialog({
  user,
  onClose,
  onStale,
  onRevoked,
}: {
  user: AdminUser;
  onClose: () => void;
  onStale: () => void;
  onRevoked: () => void;
}) {
  const [reason, setReason] = useState('');
  const [missing, setMissing] = useState(false);
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const field = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  async function confirm() {
    const trimmed = reason.trim();
    if (!trimmed) {
      setMissing(true);
      field.current?.focus();
      return;
    }
    setSending(true);
    setFailed(null);
    try {
      await api(paths.revokeVerification(user.id), { method: 'POST', body: { reason: trimmed } });
      onRevoked();
    } catch (error) {
      setFailed(
        error instanceof ApiError && error.status === 404
          ? `@${user.username} no longer has a blue tick. Nothing has changed.`
          : error instanceof ApiError && error.status === 403
            ? "You can't do this. Reload the page to see what changed."
            : error instanceof ApiError && error.status === 422
              ? 'Check the reason, then try again.'
              : "The blue tick wasn't removed. Nothing has changed. Try again.",
      );
      if (isStale(error)) onStale();
      setSending(false);
    }
  }

  return (
    <Dialog
      titleStyle="plain"
      testId="W-ADMIN-07"
      title={`Revoke the blue tick for @${user.username}?`}
      onClose={() => !sending && onClose()}
      initialFocus={field}
      actions={
        <>
          <Button variant="secondary" disabled={sending} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="destructive-confirm"
            testId="W-ADMIN-07.confirm"
            loading={sending}
            loadingLabel="Revoking"
            onClick={() => void confirm()}
          >
            Revoke blue tick
          </Button>
        </>
      }
    >
      <p className="type-body-l text-text-secondary">
        The tick disappears everywhere, and they can no longer create public rooms. Their existing
        rooms stay. They are told in their notifications and can apply again.
      </p>
      <TextField
        label="Reason · shown to the user"
        multiline
        rows={3}
        inputRef={field}
        value={reason}
        counterLimit={REVOKE_MAX}
        testId="W-ADMIN-07.reason"
        error={missing ? 'Add a reason. They see it on their status card.' : undefined}
        onChange={(next) => {
          setReason(next);
          setMissing(false);
        }}
      />
      {failed && <ActionError testId="W-ADMIN-07.error">{failed}</ActionError>}
    </Dialog>
  );
}
