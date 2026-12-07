import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import VerificationForm from './VerificationForm.tsx';
import { ACCOUNT_TYPES } from './verification.ts';
import { StatusCard } from './verificationParts.tsx';

type MyApplication = Schemas['MyApplication'];
type Loaded =
  { status: 'loading' } | { status: 'failed' } | { status: 'ready'; app: MyApplication | null };

/** Rejected and removed ticks can apply again (FR-03.5); pending and approved cannot. */
const canApply = (app: MyApplication | null) =>
  app === null || app.status === 'rejected' || app.status === 'revoked';

/**
 * The verified account page (W-VERIFIED-01 to 03, WBS-3.2, FR-03.1, FR-03.2): what the blue
 * tick is, the application form, and the latest application's status. The tick itself is
 * `UserName` (FR-03.4).
 */
export default function VerifiedAccountPage() {
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const [loaded, setLoaded] = useState<Loaded>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  const [formOpen, setFormOpen] = useState(false);

  useEffect(() => {
    if (!signedIn) return;
    const controller = new AbortController();
    api<Schemas['MyVerification']>('/api/verification/me', { signal: controller.signal })
      .then((answer) => setLoaded({ status: 'ready', app: answer.application ?? null }))
      .catch(() => {
        if (!controller.signal.aborted) setLoaded({ status: 'failed' });
      });
    return () => controller.abort();
  }, [signedIn, version]);

  const reload = useCallback(() => {
    setFormOpen(false);
    setVersion((current) => current + 1);
  }, []);

  const sent = (app: MyApplication) => {
    setFormOpen(false);
    setLoaded({ status: 'ready', app });
  };

  return (
    <div className="flex max-w-2xl flex-col gap-6 py-6">
      {session.status === 'anonymous' && <p>Log in to apply for the blue tick.</p>}
      {signedIn && loaded.status === 'loading' && <p className="text-neutral-400">Loading…</p>}
      {signedIn && loaded.status === 'failed' && (
        <p className="text-neutral-400">Something went wrong. Please try again in a moment.</p>
      )}
      {signedIn && loaded.status === 'ready' && formOpen && canApply(loaded.app) && (
        <VerificationForm
          previous={loaded.app}
          onCancel={() => setFormOpen(false)}
          onSent={sent}
          onConflict={reload}
        />
      )}
      {signedIn && loaded.status === 'ready' && !formOpen && loaded.app === null && (
        <Intro onApply={() => setFormOpen(true)} />
      )}
      {signedIn && loaded.status === 'ready' && !formOpen && loaded.app !== null && (
        <Status app={loaded.app} onApply={() => setFormOpen(true)} />
      )}
    </div>
  );
}

function Eyebrow() {
  return <p className="text-xs font-semibold tracking-widest text-rose-400">VERIFIED ACCOUNT</p>;
}

function Section({
  title,
  id,
  children,
}: {
  title: string;
  id: string;
  children: React.ReactNode;
}) {
  return (
    <section className="flex flex-col gap-3">
      <h2 id={id} className="text-lg font-bold">
        {title}
      </h2>
      <ul aria-labelledby={id} className="flex flex-col gap-2">
        {children}
      </ul>
    </section>
  );
}

function Point({ text, yes }: { text: string; yes: boolean }) {
  return (
    <li className="flex items-start gap-2 text-neutral-300">
      <span aria-hidden="true" className={yes ? 'text-emerald-400' : 'text-neutral-500'}>
        {yes ? '✓' : '–'}
      </span>
      {text}
    </li>
  );
}

/** W-VERIFIED-01: what the tick is, who it is for, what it unlocks and what it doesn't do. */
function Intro({ onApply }: { onApply: () => void }) {
  return (
    <div data-testid="W-VERIFIED-01" className="flex flex-col gap-6">
      <header className="flex flex-col gap-2">
        <Eyebrow />
        <h1 className="text-4xl font-extrabold tracking-tight uppercase">The blue tick</h1>
        <p className="text-neutral-300">
          It shows people that a film club, cinema, festival or critic on Solaris is the real one.
        </p>
      </header>
      <Section title="Who it's for" id="verified-who">
        {ACCOUNT_TYPES.map((type) => (
          <li key={type.value} className="rounded-lg border border-neutral-800 p-3">
            <p className="font-semibold">{type.label}</p>
            <p className="text-sm text-neutral-400">{type.description}</p>
          </li>
        ))}
      </Section>
      <Section title="What it unlocks" id="verified-unlocks">
        <Point yes text="Create public rooms that anyone can find and join" />
        <Point yes text="A blue tick next to your name, everywhere" />
        <Point yes text='Your account type on your cinema, like "Film club"' />
      </Section>
      <Section title="What it doesn't do" id="verified-not">
        <Point yes={false} text="It doesn't change matching, privacy or recommendations" />
        <Point yes={false} text="It isn't for personal or fan accounts" />
      </Section>
      <div>
        <button
          type="button"
          onClick={onApply}
          data-testid="W-VERIFIED-01.apply"
          className="rounded-full bg-rose-500 px-5 py-2 font-semibold text-neutral-950 hover:bg-rose-400"
        >
          Apply
        </button>
      </div>
    </div>
  );
}

/** W-VERIFIED-03: the latest application's status, with "Apply again" when allowed. */
function Status({ app, onApply }: { app: MyApplication; onApply: () => void }) {
  return (
    <div data-testid="W-VERIFIED-03" className="flex flex-col gap-6">
      <header className="flex flex-col gap-2">
        <Eyebrow />
      </header>
      <StatusCard app={app} />
      {canApply(app) && (
        <div>
          <button
            type="button"
            onClick={onApply}
            data-testid="W-VERIFIED-03.apply-again"
            className="rounded-full border border-neutral-600 px-5 py-2 font-semibold hover:bg-neutral-800"
          >
            Apply again
          </button>
        </div>
      )}
    </div>
  );
}
