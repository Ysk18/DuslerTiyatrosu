import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { getSuspensionProof, logOut } from '../../api/session.ts';
import { leaveForHome } from '../../auth/leave.ts';
import { Button, Icon } from '../../design/index.ts';
import { useDocumentTitle } from './authState.ts';
import { shortDate } from './checks.ts';

/** Where a suspended user writes (W-AUTH-09, the team's support mailbox). */
const SUPPORT = 'solaris.sinema@gmail.com';

/**
 * W-AUTH-09 · Account suspended: a full page without the app shell that replaces the app in
 * every tab while the account is suspended (FR-02.10). The `account_suspended` error says neither
 * until when nor why, so the page asks the suspension notice once (BG-ID-04, UI-014) with what
 * proved the account (the refresh cookie, or the refused login's e-mail and password or Google
 * token) and shows the reason card and "Until {date}." / "Until it's lifted."
 * (`.suspended-with-reason`). Without a notice (`404`, a failed proof) it shows no date and no
 * reason card (`.suspended-no-reason`). `SuspendedGate` (`src/auth/`) draws it.
 */
export default function SuspendedScreen() {
  const navigate = useNavigate();
  useDocumentTitle('Account suspended');
  const [notice, setNotice] = useState<Schemas['SuspensionNotice'] | null>(null);
  // Asked once, also under StrictMode: a password proof counts as a login attempt.
  const asked = useRef(false);

  useEffect(() => {
    if (asked.current) return;
    asked.current = true;
    const proof = getSuspensionProof();
    api<Schemas['SuspensionNotice']>('/api/auth/suspension', {
      method: 'POST',
      ...(proof ? { body: proof } : {}),
    })
      .then(setNotice)
      .catch(() => {});
  }, []);

  async function leave() {
    await leaveForHome(navigate);
    await logOut();
  }

  return (
    <main
      id="content"
      tabIndex={-1}
      className="flex min-h-dvh flex-col bg-surface-0 px-6 py-16 text-text-primary focus:outline-none"
    >
      <section data-testid="W-AUTH-09" className="m-auto flex w-full max-w-110 flex-col gap-4">
        <span className="grid size-16 place-items-center rounded-full bg-surface-2 text-text-secondary">
          <Icon name="do_not_disturb_on" size={32} />
        </span>
        <p className="type-mono-s text-text-secondary uppercase">Account suspended</p>
        <h1 className="type-display-l text-text-primary uppercase tablet:text-[length:var(--text-display-xl)] tablet:leading-[var(--text-display-xl--line-height)]">
          Your account is suspended
        </h1>
        <p className="type-body-l text-text-secondary">
          While your account is suspended, you can't use Solaris.
        </p>
        {notice && (
          <>
            <p data-testid="W-AUTH-09.until" className="type-body-m text-text-secondary">
              {notice.ends_at ? `Until ${shortDate(notice.ends_at)}.` : "Until it's lifted."}
            </p>
            <div
              data-testid="W-AUTH-09.reason"
              className="flex flex-col gap-1 rounded-m border border-outline-subtle bg-surface-1 px-4 py-3"
            >
              <p className="type-mono-s text-text-secondary uppercase">
                Reason from the Solaris team
              </p>
              <p className="type-body-l text-text-primary [overflow-wrap:anywhere] whitespace-pre-line">
                {notice.reason}
              </p>
            </div>
          </>
        )}
        <p className="type-body-m text-text-secondary">
          Think this is a mistake? Write to{' '}
          <a
            href={`mailto:${SUPPORT}`}
            className="text-accent-text underline underline-offset-2 [overflow-wrap:anywhere]"
          >
            {SUPPORT}
          </a>
          .
        </p>
        <Button
          variant="secondary"
          fullWidth
          icon="logout"
          testId="W-AUTH-09.log-out"
          onClick={() => void leave()}
        >
          Log out
        </Button>
      </section>
    </main>
  );
}
