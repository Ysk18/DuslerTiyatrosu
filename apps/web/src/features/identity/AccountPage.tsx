import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useCallback, useEffect, useId, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { endSession, logOut, setUser, useCurrentUser } from '../../api/session.ts';
import { callWithFreshToken } from './bearer.ts';
import {
  DeleteAccountDialog,
  LogOutEverywhereDialog,
  PasswordDialog,
  UsernameDialog,
} from './AccountDialogs.tsx';
import GoogleButton from './GoogleButton.tsx';
import { googleClientId } from './google.ts';
import { leaveForHome } from './leave.ts';
import { copy } from './rules.ts';
import { buttonStyles } from './styles.ts';
import Toast from './Toast.tsx';

type Me = Schemas['Me'];
type Open = 'username' | 'password' | 'log-out-everywhere' | 'delete' | null;

/**
 * W-ACCOUNT-01 · Account (Settings): e-mail (read-only), username, password, the connected Google
 * account, sessions and account deletion. Passkeys (W-ACCOUNT-03) are not built (ADR 0032).
 */
export default function AccountPage() {
  const me = useCurrentUser();
  const navigate = useNavigate();
  const [open, setOpen] = useState<Open>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [settingPassword, setSettingPassword] = useState(false);
  const [googleBusy, setGoogleBusy] = useState(false);
  const [googleUnavailable, setGoogleUnavailable] = useState(false);
  const clearToast = useCallback(() => setToast(null), []);
  const adminHelpId = useId();
  const googleHelpId = useId();

  // The session's copy may be older than a change made in another tab or device.
  useEffect(() => {
    const controller = new AbortController();
    callWithFreshToken<Me>('/api/auth/me', { signal: controller.signal })
      .then(setUser)
      .catch(() => {
        // The session's copy stays; a refused session is handled by the API client.
      });
    return () => controller.abort();
  }, []);

  if (!me) {
    return (
      <p role="status" className="py-8 text-neutral-400">
        Loading…
      </p>
    );
  }

  async function sendPasswordLink(email: string) {
    setSettingPassword(true);
    try {
      await api('/api/auth/password/forgot', { method: 'POST', body: { email } });
      setToast("We'll e-mail you a link to set a password.");
    } catch {
      setToast(copy.failed);
    } finally {
      setSettingPassword(false);
    }
  }

  /** Reads the account again after a Google change, so the page shows it as the server has it. */
  async function reloadMe() {
    await callWithFreshToken<Me>('/api/auth/me')
      .then(setUser)
      .catch(() => {
        // The change is made; the page shows it after the next reload.
      });
  }

  /**
   * Connects the Google account Google's button returned: one step, no password (ADR 0027). The
   * API e-mails the account a notice (E-05) instead.
   */
  async function connectGoogle(credential: string) {
    if (googleBusy) return;
    setGoogleBusy(true);
    try {
      await callWithFreshToken('/api/auth/google/link', {
        method: 'POST',
        body: { id_token: credential },
      });
      await reloadMe();
      setToast('Google connected.');
    } catch (failure) {
      setToast(connectFailure(failure));
    } finally {
      setGoogleBusy(false);
    }
  }

  async function disconnectGoogle() {
    if (!me?.has_password || googleBusy) return;
    setGoogleBusy(true);
    try {
      await callWithFreshToken('/api/auth/google/link', { method: 'DELETE' });
      await reloadMe();
      setToast('Google disconnected.');
    } catch (failure) {
      setToast(disconnectFailure(failure));
    } finally {
      setGoogleBusy(false);
    }
  }

  async function leave() {
    await leaveForHome(navigate);
    await logOut();
  }

  const isAdmin = me.role === 'admin';
  const close = () => setOpen(null);

  return (
    <section data-testid="W-ACCOUNT-01" className="flex flex-col gap-6">
      <h1 className="text-4xl font-extrabold uppercase">Account</h1>

      <Group title="SIGN-IN">
        <Row
          label="E-mail"
          value={
            <span className="flex flex-wrap items-center gap-2">
              <span data-testid="W-ACCOUNT-01.email">{me.email}</span>
              <span className="rounded-full bg-emerald-950 px-2 py-0.5 font-mono text-[10px] tracking-widest text-emerald-300">
                VERIFIED
              </span>
            </span>
          }
          help="Your e-mail can't be changed."
        />
        <Row
          label="Username"
          value={<span data-testid="W-ACCOUNT-01.username">@{me.username}</span>}
          action={
            <button
              type="button"
              data-testid="W-ACCOUNT-01.change-username"
              onClick={() => setOpen('username')}
              className={buttonStyles.small}
            >
              Change
            </button>
          }
        />
        {me.has_password ? (
          <Row
            label="Password"
            action={
              <button
                type="button"
                data-testid="W-ACCOUNT-01.change-password"
                onClick={() => setOpen('password')}
                className={buttonStyles.small}
              >
                Change password
              </button>
            }
          />
        ) : (
          <Row
            label="Password"
            value="Not set"
            help="We'll e-mail you a link to set a password."
            action={
              <button
                type="button"
                data-testid="W-ACCOUNT-01.set-password"
                disabled={settingPassword}
                onClick={() => void sendPasswordLink(me.email)}
                className={`${buttonStyles.small} border-0 bg-rose-700 text-white hover:bg-rose-600`}
              >
                Set a password
              </button>
            }
          />
        )}
      </Group>

      {(me.google_linked || googleClientId()) && (
        <Group title="CONNECTED ACCOUNTS">
          {me.google_linked ? (
            <Row
              testId="W-ACCOUNT-01.google"
              label="Google"
              value={`Connected · ${me.google_email ?? ''}`}
              help={
                me.has_password ? undefined : (
                  <span id={googleHelpId}>
                    Set a password first, so you can still log in after disconnecting Google.
                  </span>
                )
              }
              action={
                <button
                  type="button"
                  data-testid="W-ACCOUNT-01.disconnect-google"
                  aria-disabled={!me.has_password || googleBusy}
                  aria-describedby={me.has_password ? undefined : googleHelpId}
                  onClick={() => void disconnectGoogle()}
                  className={buttonStyles.small}
                >
                  Disconnect
                </button>
              }
            />
          ) : (
            <Row
              testId="W-ACCOUNT-01.google"
              label="Google"
              value="Not connected"
              help={googleUnavailable ? "Google sign-in isn't available right now." : undefined}
              action={
                <GoogleButton
                  testId="W-ACCOUNT-01.connect-google"
                  text="continue_with"
                  onCredential={(credential) => void connectGoogle(credential)}
                  // Said in the row, not as a toast: the script fails while the page loads.
                  onUnavailable={() => setGoogleUnavailable(true)}
                />
              }
            />
          )}
        </Group>
      )}

      <Group title="SESSIONS">
        <Row
          label="Log out"
          value="This browser"
          action={
            <button
              type="button"
              data-testid="W-ACCOUNT-01.log-out"
              onClick={() => void leave()}
              className={buttonStyles.small}
            >
              Log out
            </button>
          }
        />
        <Row
          label="Log out of all devices"
          value="Including this browser"
          danger
          action={
            <button
              type="button"
              data-testid="W-ACCOUNT-01.log-out-everywhere"
              onClick={() => setOpen('log-out-everywhere')}
              className={buttonStyles.danger}
            >
              Log out everywhere
            </button>
          }
        />
      </Group>

      <Group title="DELETE ACCOUNT">
        <Row
          label="Delete account"
          danger
          help={isAdmin ? <span id={adminHelpId}>{copy.adminCannotDelete}</span> : undefined}
          action={
            <button
              type="button"
              data-testid="W-ACCOUNT-01.delete-account"
              aria-disabled={isAdmin}
              aria-describedby={isAdmin ? adminHelpId : undefined}
              onClick={() => {
                if (!isAdmin) setOpen('delete');
              }}
              className={buttonStyles.danger}
            >
              Delete account
            </button>
          }
        />
      </Group>

      {open === 'username' && (
        <UsernameDialog
          current={me.username}
          onClose={close}
          onSaved={(changed) => {
            setUser(changed);
            close();
            setToast('Saved.');
          }}
        />
      )}
      {open === 'password' && (
        <PasswordDialog
          onClose={close}
          onChanged={() => {
            close();
            setToast('Password changed. Other devices were logged out.');
          }}
        />
      )}
      {open === 'log-out-everywhere' && (
        <LogOutEverywhereDialog
          me={me}
          onClose={close}
          onDone={async () => {
            await leaveForHome(navigate);
            endSession();
          }}
        />
      )}
      {open === 'delete' && (
        <DeleteAccountDialog
          me={me}
          onClose={close}
          onDeleted={async () => {
            await leaveForHome(navigate, { accountDeleted: true });
            endSession();
          }}
        />
      )}
      {toast && <Toast testId="W-ACCOUNT-01.toast" message={toast} onDone={clearToast} />}
    </section>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h2 className="font-mono text-xs tracking-widest text-neutral-400">{title}</h2>
      <ul className="divide-y divide-neutral-950 overflow-hidden rounded-2xl bg-neutral-900">
        {children}
      </ul>
    </section>
  );
}

function Row({
  testId,
  label,
  value,
  help,
  action,
  danger = false,
}: {
  testId?: string;
  label: string;
  value?: ReactNode;
  help?: ReactNode;
  action?: ReactNode;
  danger?: boolean;
}) {
  return (
    <li data-testid={testId} className="flex flex-col gap-2 px-4 py-3">
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex min-w-0 flex-1 flex-col">
          <span className={`font-medium ${danger ? 'text-orange-300' : ''}`}>{label}</span>
          {value && <span className="text-sm text-neutral-400">{value}</span>}
        </div>
        {action}
      </div>
      {help && <p className="text-xs text-neutral-400">{help}</p>}
    </li>
  );
}

/** What to say when connecting Google did not work (`409`: the Google account is someone else's). */
function connectFailure(failure: unknown): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'conflict')
    return 'That Google account is connected to another Solaris account.';
  if (failure.code === 'validation') return "Couldn't connect Google. Try again.";
  if (failure.code === 'not_found') return "Google sign-in isn't available right now.";
  if (failure.code === 'rate_limited') {
    const minutes = Math.max(1, Math.ceil((failure.retryAfterSeconds ?? 60) / 60));
    return `Too many attempts. Try again in ${minutes} ${minutes === 1 ? 'minute' : 'minutes'}.`;
  }
  return failure.status === 0 ? copy.noConnection : copy.failed;
}

/** What to say when disconnecting Google did not work (`409`: the account has no password). */
function disconnectFailure(failure: unknown): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'conflict') {
    return 'Set a password first, so you can still log in after disconnecting Google.';
  }
  if (failure.code === 'rate_limited') {
    const minutes = Math.max(1, Math.ceil((failure.retryAfterSeconds ?? 60) / 60));
    return `Too many attempts. Try again in ${minutes} ${minutes === 1 ? 'minute' : 'minutes'}.`;
  }
  return failure.status === 0 ? copy.noConnection : copy.failed;
}
