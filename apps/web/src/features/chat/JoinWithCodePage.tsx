import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useSession } from '../../api/session.ts';
import { errorText, joinErrorText } from './data.ts';
import { Loading } from './parts.tsx';
import { buttonStyles, fieldStyle } from './styles.ts';

const CODE_LENGTH = 8;

/** W-CHAT-03: joining a private room with an invite code (FR-11.3, FR-11.4). */
export default function JoinWithCodePage() {
  const session = useSession();
  if (session.status === 'anonymous') return <p className="p-4">Log in to use rooms.</p>;
  if (session.status !== 'authenticated') return <Loading />;
  return <JoinWithCode />;
}

function JoinWithCode() {
  const navigate = useNavigate();
  const [code, setCode] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [joining, setJoining] = useState(false);
  const ready = code.length === CODE_LENGTH && !joining;

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (!ready) return;
    setJoining(true);
    setError(null);
    try {
      const membership = await api<Schemas['Membership']>('/api/invites/join', {
        method: 'POST',
        body: { code },
      });
      navigate(`/rooms/${membership.room}`);
    } catch (failure) {
      setJoining(false);
      if (failure instanceof ApiError && failure.status === 422) {
        // Wrong, expired, revoked and removed-user codes all answer the same (#56, question 29).
        setError('Invalid invite code. Check it with the person who sent it.');
      } else {
        setError(failure instanceof ApiError ? joinErrorText(failure) : errorText(failure));
      }
    }
  }

  return (
    <form onSubmit={onSubmit} className="flex max-w-md flex-col gap-4 py-4" data-testid="W-CHAT-03">
      <div className="flex items-center gap-3">
        <Link to="/rooms" className="text-sm text-neutral-300">
          ← Rooms
        </Link>
        <h1 className="text-2xl font-bold">Join with code</h1>
      </div>
      <label className="flex flex-col gap-1">
        Invite code
        <input
          type="text"
          data-testid="W-CHAT-03.code"
          value={code}
          autoComplete="off"
          spellCheck={false}
          maxLength={CODE_LENGTH + 2}
          onChange={(event) => {
            // Pasted codes often bring spaces; codes are upper case.
            setCode(event.target.value.replace(/\s/g, '').toUpperCase().slice(0, CODE_LENGTH));
            setError(null);
          }}
          className={`${fieldStyle} font-mono tracking-widest uppercase`}
          aria-describedby="code-help"
        />
      </label>
      <p id="code-help" className="text-sm text-neutral-400">
        The 8-character code from the person who invited you.
      </p>
      {error && (
        <p role="alert" className="text-rose-300" data-testid="W-CHAT-03.error">
          {error}
        </p>
      )}
      <button
        type="submit"
        className={`${buttonStyles.primary} self-start`}
        disabled={!ready}
        data-testid="W-CHAT-03.join"
      >
        Join
      </button>
    </form>
  );
}
