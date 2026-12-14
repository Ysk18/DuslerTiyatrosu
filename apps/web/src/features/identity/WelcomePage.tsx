import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { setUser, useCurrentUser } from '../../api/session.ts';
import { safeNext } from './next.ts';
import { AuthFrame, Field } from './parts.tsx';
import { copy, formatWait, sentence, usernameError } from './rules.ts';
import { buttonStyles } from './styles.ts';

/**
 * W-AUTH-06 · Choose your username, only after a first Google sign-up: the server generated a
 * name from the Google e-mail; the user keeps it or picks another, then goes on to `next`.
 */
export default function WelcomePage() {
  const me = useCurrentUser();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  const [username, setUsername] = useState(me?.username ?? '');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function save(event: FormEvent) {
    event.preventDefault();
    if (busy || !me) return;
    const name = username.trim().toLowerCase();
    if (name === me.username) return navigate(next, { replace: true });
    const invalid = usernameError(name);
    setError(invalid);
    if (invalid) return;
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
      setError(failureText(failure));
      setBusy(false);
    }
  }

  return (
    <AuthFrame
      testId="W-AUTH-06"
      eyebrow="ONE LAST THING"
      title="Pick your username"
      intro="It's how people find your cinema. Keep our suggestion or make it yours. You can change it later."
    >
      <form noValidate onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
        <Field
          testId="W-AUTH-06.username"
          label="Username"
          name="username"
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          prefix="@"
          value={username}
          onChange={(event) => setUsername(event.target.value)}
          error={error}
          help="3–30 characters: a–z, 0–9 and _"
        />
        <button
          type="submit"
          data-testid="W-AUTH-06.continue"
          disabled={busy}
          aria-busy={busy}
          className={buttonStyles.primary}
        >
          Continue to Solaris
        </button>
      </form>
    </AuthFrame>
  );
}

function failureText(failure: unknown): string {
  if (!(failure instanceof ApiError)) return copy.failed;
  if (failure.code === 'conflict') return copy.usernameTaken;
  if (failure.code === 'validation') return sentence(failure.message);
  if (failure.code === 'rate_limited') {
    return `Too many changes. Try again in ${formatWait(failure.retryAfterSeconds ?? 60)}.`;
  }
  return failure.status === 0 ? copy.noConnection : copy.failed;
}
