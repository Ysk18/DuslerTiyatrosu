import type { Schemas } from '@solaris/api-types';
import { useEffect, useId, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { endSession, logOut, setUser, useCurrentUser } from '../../api/session.ts';
import { callWithFreshToken } from '../../auth/bearer.ts';
import GoogleButton from '../../auth/GoogleButton.tsx';
import { googleClientId } from '../../auth/google.ts';
import { leaveForHome } from '../../auth/leave.ts';
import { copy } from '../../auth/rules.ts';
import { Button, Skeleton, useToast } from '../../design/index.ts';
import {
  DeleteAccountDialog,
  LogOutEverywhereDialog,
  PasswordDialog,
  UsernameDialog,
} from './accountDialogs.tsx';
import { tooManyAttempts } from './authState.ts';
import { shortDate } from './checks.ts';
import { SettingsGroup, SettingsPage, SettingsRow } from './ui.tsx';

type Me = Schemas['Me'];
type Open = 'username' | 'password' | 'log-out-everywhere' | 'delete' | null;

/**
 * W-ACCOUNT-01 · Account (Settings): e-mail (read-only), username, password, the connected Google
 * account, sessions and account deletion. Passkeys (W-ACCOUNT-03) are not built (ADR 0032). The
 * password row says "Last changed {date}" when the account has the date (BG-ID-05), else "Set".
 */
export default function AccountScreen() {
  const me = useCurrentUser();
  const navigate = useNavigate();
  const toast = useToast();
  const [open, setOpen] = useState<Open>(null);
  const [settingPassword, setSettingPassword] = useState(false);
  const [googleBusy, setGoogleBusy] = useState(false);
  const [googleUnavailable, setGoogleUnavailable] = useState(false);
  const disconnectReason = useId();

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

  const say = (message: string, tone: 'success' | 'error' | 'info' = 'success') =>
    toast.show({ message, tone, testId: 'W-ACCOUNT-01.toast' });

  if (!me) {
    return (
      <SettingsPage testId="W-ACCOUNT-01" title="Account" busy>
        <Skeleton className="h-60 w-full rounded-l" />
      </SettingsPage>
    );
  }

  async function sendPasswordLink(email: string) {
    setSettingPassword(true);
    try {
      await api('/api/auth/password/forgot', { method: 'POST', body: { email } });
      say("We'll e-mail you a link to set a password.", 'info');
    } catch {
      say(copy.failed, 'error');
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

  /** Connects the Google account: one step, no password (ADR 0027); the API e-mails a notice. */
  async function connectGoogle(credential: string) {
    if (googleBusy) return;
    setGoogleBusy(true);
    try {
      await callWithFreshToken('/api/auth/google/link', {
        method: 'POST',
        body: { id_token: credential },
      });
      await reloadMe();
      say('Google connected.');
    } catch (failure) {
      say(connectFailure(failure), 'error');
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
      say('Google disconnected. Other devices were logged out.');
    } catch (failure) {
      say(disconnectFailure(failure), 'error');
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
  const showGoogle = me.google_linked || googleClientId() !== null;

  return (
    <SettingsPage testId="W-ACCOUNT-01" title="Account">
      <SettingsGroup title="Sign-in">
        <SettingsRow
          icon="mail"
          label="E-mail"
          value={<span data-testid="W-ACCOUNT-01.email">{me.email}</span>}
          action={
            <span className="rounded-full bg-success-container px-2 py-0.5 type-mono-s text-success-text uppercase">
              Verified
            </span>
          }
          note="Your e-mail can't be changed."
        />
        <SettingsRow
          icon="alternate_email"
          label="Username"
          value={<span data-testid="W-ACCOUNT-01.username">@{me.username}</span>}
          action={
            <Button
              size="s"
              testId="W-ACCOUNT-01.change-username"
              onClick={() => setOpen('username')}
            >
              Change
            </Button>
          }
        />
        {me.has_password ? (
          <SettingsRow
            icon="password"
            label="Password"
            value={
              <span data-testid="W-ACCOUNT-01.password-changed">
                {me.password_changed_at
                  ? `Last changed ${shortDate(me.password_changed_at)}`
                  : 'Set'}
              </span>
            }
            action={
              <Button
                size="s"
                testId="W-ACCOUNT-01.change-password"
                onClick={() => setOpen('password')}
              >
                Change password
              </Button>
            }
          />
        ) : (
          <SettingsRow
            icon="password"
            label="Password"
            value="Not set"
            note="We'll e-mail you a link to set a password."
            action={
              <Button
                size="s"
                variant="primary"
                testId="W-ACCOUNT-01.set-password"
                loading={settingPassword}
                onClick={() => void sendPasswordLink(me.email)}
              >
                Set a password
              </Button>
            }
          />
        )}
      </SettingsGroup>

      {showGoogle && (
        <SettingsGroup title="Connected accounts">
          {me.google_linked ? (
            <SettingsRow
              testId="W-ACCOUNT-01.google"
              icon={<GoogleMark />}
              label="Google"
              value={`Connected · ${me.google_email ?? ''}`}
              note={me.has_password ? undefined : 'Set a password first, so you can still log in.'}
              noteId={disconnectReason}
              action={
                <Button
                  size="s"
                  testId="W-ACCOUNT-01.disconnect-google"
                  loading={googleBusy}
                  aria-disabled={!me.has_password || undefined}
                  aria-describedby={me.has_password ? undefined : disconnectReason}
                  onClick={() => void disconnectGoogle()}
                >
                  Disconnect
                </Button>
              }
            />
          ) : (
            <SettingsRow
              testId="W-ACCOUNT-01.google"
              icon={<GoogleMark />}
              label="Google"
              value="Not connected"
              note={googleUnavailable ? "Google sign-in isn't available right now." : undefined}
              actionClassName="basis-full tablet:basis-auto tablet:w-75"
              action={
                <div className="w-full">
                  <GoogleButton
                    testId="W-ACCOUNT-01.connect-google"
                    text="continue_with"
                    onCredential={(credential) => void connectGoogle(credential)}
                    // Said in the row, not as a toast: the script fails while the page loads.
                    onUnavailable={() => setGoogleUnavailable(true)}
                  />
                </div>
              }
            />
          )}
        </SettingsGroup>
      )}

      <SettingsGroup title="Sessions">
        <SettingsRow
          icon="logout"
          label="Log out"
          value="This browser"
          action={
            <Button size="s" testId="W-ACCOUNT-01.log-out" onClick={() => void leave()}>
              Log out
            </Button>
          }
        />
        <SettingsRow
          icon="devices"
          label="Log out of all devices"
          value="Including this browser"
          danger
          action={
            <Button
              size="s"
              variant="destructive"
              testId="W-ACCOUNT-01.log-out-everywhere"
              onClick={() => setOpen('log-out-everywhere')}
            >
              Log out everywhere
            </Button>
          }
        />
      </SettingsGroup>

      <SettingsGroup title="Delete account">
        <SettingsRow
          icon="delete_forever"
          label="Delete account"
          value="Your cinema and everything in it. This can't be undone."
          danger
          action={
            <Button
              size="s"
              variant="destructive"
              testId="W-ACCOUNT-01.delete-account"
              disabledReason={isAdmin ? copy.adminCannotDelete : null}
              onClick={() => setOpen('delete')}
            >
              Delete account
            </Button>
          }
        />
      </SettingsGroup>

      {open === 'username' && (
        <UsernameDialog
          current={me.username}
          onClose={close}
          onSaved={(changed) => {
            setUser(changed);
            close();
            say('Saved.');
          }}
        />
      )}
      {open === 'password' && (
        <PasswordDialog
          onClose={close}
          onChanged={() => {
            close();
            say('Password changed. Other devices were logged out.');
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
    </SettingsPage>
  );
}

/** Google's "G" in a white disc, as on the frame; decorative (the row says "Google"). */
function GoogleMark() {
  return (
    <span
      aria-hidden="true"
      className="grid size-6 place-items-center rounded-full bg-text-primary text-surface-0"
    >
      <span className="type-label-m font-bold">G</span>
    </span>
  );
}

/** What to say when connecting Google did not work (`409`: the Google account is someone else's). */
function connectFailure(failure: unknown): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'conflict') {
    return 'That Google account is connected to another Solaris account.';
  }
  if (failure.code === 'validation') return "Couldn't connect Google. Try again.";
  if (failure.code === 'not_found') return "Google sign-in isn't available right now.";
  if (failure.code === 'rate_limited') return tooManyAttempts(failure.retryAfterSeconds);
  return failure.status === 0 ? copy.noConnection : copy.failed;
}

/** What to say when disconnecting Google did not work (`409`: the account has no password). */
function disconnectFailure(failure: unknown): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'conflict') return 'Set a password first, so you can still log in.';
  if (failure.code === 'rate_limited') return tooManyAttempts(failure.retryAfterSeconds);
  return failure.status === 0 ? copy.noConnection : copy.failed;
}
