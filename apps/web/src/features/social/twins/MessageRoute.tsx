import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { paths } from '../../../app/paths.ts';
import { ErrorState, NotFound, Spinner } from '../../../design/index.ts';
import { endpoints } from '../data.ts';

/**
 * Message on a match (twins, matched moment): `POST /api/conversations` opens the private
 * conversation (or starts it: `created`), then the conversation replaces this address, so Back
 * returns to where Message was. No match any more, or a hidden user: "Nothing here".
 */
export default function MessageRoute() {
  const { userId = '' } = useParams();
  const navigate = useNavigate();
  const [state, setState] = useState<'opening' | 'hidden' | 'failed'>('opening');
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let current = true;
    api<Schemas['OpenedConversationView']>(endpoints.conversations, {
      method: 'POST',
      body: { user_id: userId },
    })
      .then((opened) => {
        if (current) navigate(paths.chat(opened.room), { replace: true });
      })
      .catch((error) => {
        if (!current) return;
        setState(
          error instanceof ApiError && (error.status === 404 || error.status === 422)
            ? 'hidden'
            : 'failed',
        );
      });
    return () => {
      current = false;
    };
  }, [userId, attempt, navigate]);

  if (state === 'hidden') return <NotFound />;
  if (state === 'failed') {
    return (
      <ErrorState
        variant="page"
        title="Couldn't open the conversation."
        onRetry={() => {
          setState('opening');
          setAttempt((value) => value + 1);
        }}
      />
    );
  }
  return (
    <p role="status" className="flex items-center gap-2 p-6 type-body-m text-text-secondary">
      <Spinner />
      Opening the conversation…
    </p>
  );
}
