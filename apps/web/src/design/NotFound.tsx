import { useEffect } from 'react';
import { setPageTitle } from '../app/pageTitle.ts';
import { useLocation, useNavigate } from 'react-router';
import { Button } from './Button.tsx';
import { SystemPage } from './SystemPage.tsx';

/**
 * C-NOT-FOUND (W-SYSTEM-01): one calm page for a missing, hidden, blocked or deleted target of
 * any kind, so it never tells "blocked" or "private" apart from "gone". "Go back" returns to the
 * previous page in the app, or Home when the page was opened from outside.
 */
export function NotFound() {
  const navigate = useNavigate();
  const location = useLocation();
  useEffect(() => setPageTitle('Nothing here'), []);
  return (
    <SystemPage
      testId="W-SYSTEM-01"
      title="Nothing here"
      glow={false}
      art={
        <span
          aria-hidden="true"
          className="type-display-xl text-[length:calc(var(--text-display-xl)*2)] leading-none text-outline-subtle"
        >
          404
        </span>
      }
      actions={
        <Button
          variant="outline"
          className="self-center"
          testId="W-SYSTEM-01.back-to-lobby"
          onClick={() => (location.key === 'default' ? navigate('/') : navigate(-1))}
        >
          Go back
        </Button>
      }
    >
      This page doesn't exist, or it's no longer available.
    </SystemPage>
  );
}
