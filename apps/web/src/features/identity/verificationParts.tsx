import type { Schemas } from '@solaris/api-types';
import { accountTypeLabel, shortDate } from './verification.ts';

type MyApplication = Schemas['MyApplication'];

const STATUS: Record<
  MyApplication['status'],
  { eyebrow: string; title: string; note: string; tone: string; icon: string }
> = {
  pending: {
    eyebrow: 'PENDING',
    title: 'Application sent',
    note: "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
    tone: 'border-amber-800 bg-amber-950/60 text-amber-300',
    icon: '◷',
  },
  approved: {
    eyebrow: 'VERIFIED',
    title: "You're verified",
    note: 'Your blue tick now shows next to your name everywhere on Solaris, and you can create public rooms.',
    tone: 'border-sky-800 bg-sky-950/60 text-sky-300',
    icon: '✓',
  },
  rejected: {
    eyebrow: 'NOT APPROVED',
    title: 'Not approved this time',
    note: "Thanks for applying. The team couldn't confirm the account from what was sent.",
    tone: 'border-neutral-700 bg-neutral-900 text-neutral-300',
    icon: 'i',
  },
  revoked: {
    eyebrow: 'TICK REMOVED',
    title: 'Your blue tick was removed',
    note: "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
    tone: 'border-neutral-700 bg-neutral-900 text-neutral-300',
    icon: '–',
  },
};

/** The lines a status shows (W-VERIFIED-03): the answers while pending, the reason after a no. */
/** The status card's test id suffix: the design's state names (W-VERIFIED-03). */
const STATE: Record<MyApplication['status'], string> = {
  pending: 'pending',
  approved: 'approved',
  rejected: 'not-approved',
  revoked: 'blue-tick-removed',
};

function lines(app: MyApplication): [string, string][] {
  switch (app.status) {
    case 'pending':
      return [
        ['TYPE', accountTypeLabel(app.account_type)],
        ['DESCRIPTION', app.description],
        ['LINK', app.link],
        ['SENT', shortDate(app.created_at)],
      ];
    case 'approved':
      return [['TYPE', accountTypeLabel(app.account_type)]];
    case 'rejected':
      return app.rejection_reason ? [['REASON', app.rejection_reason]] : [];
    case 'revoked':
      return app.revocation_reason ? [['REASON', app.revocation_reason]] : [];
  }
}

/**
 * The status card. `compact` is the card above the form when applying again: the eyebrow
 * with the decision date, the title and the reason (W-VERIFIED-02 re-apply).
 */
export function StatusCard({ app, compact = false }: { app: MyApplication; compact?: boolean }) {
  const status = STATUS[app.status];
  const shown = compact ? lines(app).filter(([key]) => key === 'REASON') : lines(app);
  const screen = compact ? 'W-VERIFIED-02' : 'W-VERIFIED-03';
  return (
    <section
      aria-labelledby={`verification-${app.id}`}
      data-testid={`${screen}.${STATE[app.status]}`}
      className={`flex flex-col gap-3 rounded-xl border p-5 ${status.tone}`}
    >
      <p className="flex items-center gap-2 text-xs font-semibold tracking-widest">
        <span aria-hidden="true">{status.icon}</span>
        {compact
          ? `${status.eyebrow} · ${shortDate(app.revoked_at ?? app.decided_at ?? app.created_at)}`
          : status.eyebrow}
      </p>
      <h2
        id={`verification-${app.id}`}
        className={
          compact ? 'text-lg font-bold text-neutral-100' : 'text-2xl font-bold text-neutral-100'
        }
      >
        {status.title}
      </h2>
      {shown.length > 0 && (
        <dl className="flex flex-col gap-2">
          {shown.map(([key, value]) => (
            <div key={key} className="flex flex-col gap-0.5">
              <dt className="text-xs font-semibold tracking-widest text-neutral-400">{key}</dt>
              {/* The link is text: admins open it, this page never does. */}
              <dd
                data-testid={key === 'REASON' ? `${screen}.reason` : undefined}
                className="break-words text-neutral-100"
              >
                {value}
              </dd>
            </div>
          ))}
        </dl>
      )}
      {!compact && <p className="text-neutral-300">{status.note}</p>}
    </section>
  );
}
