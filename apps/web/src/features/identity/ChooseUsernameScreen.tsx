import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { Navigate, useLocation, useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { setUser, useCurrentUser } from '../../api/session.ts';
import { safeNext } from '../../auth/next.ts';
import { usernameError } from '../../auth/rules.ts';
import { Button, TextField, useSecondsUntil } from '../../design/index.ts';
import { isFirstGoogleSignIn, limitEnds, usernameFailure, usernameFrom } from './authState.ts';
import { useUsernameCheck, usernameNotes } from './checks.ts';
import { AuthLayout } from './ui.tsx';

/**
 * W-AUTH-06 · Choose your username, only right after a first Google sign-up (UI-125): the server
 * generated a neutral name (`cinema_` and digits, nothing of the e-mail; SR-28); the user keeps
 * it or picks another, then goes on to `next`. Anyone else who opens the address goes on to
 * `next` at once.
 */
export default function ChooseUsernameScreen() {
  const me = useCurrentUser();
  const location = useLocation();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  const [username, setUsername] = useState(me?.username ?? '');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const limited = useSecondsUntil(limitedUntil) > 0;
  const input = useRef<HTMLInputElement & HTMLTextAreaElement>(null);

  useEffect(() => {
    input.current?.focus();
  }, []);

  const name = usernameFrom(username);
  const suggested = me !== null && name === me.username;
  const check = useUsernameCheck(name, suggested || usernameError(name) !== null);
  const shownError = error ?? (check.state === 'unavailable' ? check.message : null);
  // The sign promises the name: only for one the user can have (WID-037).
  const nowOpen = !shownError && (suggested || check.state === 'available');

  if (!isFirstGoogleSignIn(location.state)) return <Navigate to={next} replace />;

  async function save(event: FormEvent) {
    event.preventDefault();
    if (busy || limited || !me) return;
    if (name === me.username) {
      await navigate(next, { replace: true });
      return;
    }
    const invalid = usernameError(name);
    setError(invalid);
    if (invalid) {
      input.current?.focus();
      return;
    }
    setBusy(true);
    try {
      setUser(
        await api<Schemas['Me']>('/api/users/me/username', {
          method: 'PATCH',
          body: { username: name },
        }),
      );
      await navigate(next, { replace: true });
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === 'rate_limited') {
        setLimitedUntil(limitEnds(failure.retryAfterSeconds));
      } else {
        setError(usernameFailure(failure));
        input.current?.focus();
      }
      setBusy(false);
    }
  }

  return (
    <AuthLayout
      testId="W-AUTH-06"
      eyebrow="One last thing"
      title="Pick your username"
      phoneBack={false}
      intro="It's how people find your cinema. Keep our suggestion or make it yours. You can change it later."
    >
      <form noValidate onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
        <TextField
          testId="W-AUTH-06.username"
          label="Username"
          icon="alternate_email"
          name="username"
          autoComplete="username"
          inputRef={input}
          value={username}
          onChange={(value) => {
            setUsername(value);
            setError(null);
          }}
          error={shownError}
          notes={
            suggested
              ? [{ tone: 'ok', text: 'Suggested for you · available' }]
              : shownError
                ? []
                : usernameNotes(check, 'W-AUTH-06')
          }
          hint="3–30 characters: a–z, 0–9 and _"
        />
        {nowOpen && (
          <div
            aria-hidden="true"
            className="mx-auto flex max-w-full flex-col items-center rounded-s border-3 border-dotted border-text-primary px-4.5 py-3"
          >
            <span className="type-mono-s text-accent-text uppercase">Now open</span>
            <span className="type-display-m text-text-primary uppercase [overflow-wrap:anywhere]">
              @{name}
            </span>
          </div>
        )}
        <Button
          type="submit"
          variant="primary"
          fullWidth
          testId="W-AUTH-06.continue"
          loading={busy}
          loadingLabel="Saving"
          rateLimitedUntil={limitedUntil}
        >
          Continue to Solaris
        </Button>
      </form>
    </AuthLayout>
  );
}
