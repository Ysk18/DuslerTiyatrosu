import { setPageTitle } from '../../../app/pageTitle.ts';
import type { Schemas } from '@solaris/api-types';
import { type KeyboardEvent, type ReactNode, useEffect, useRef, useState } from 'react';
import { Link, Navigate, useLocation, useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { useLive } from '../../../api/live.ts';
import { useCurrentUser } from '../../../api/session.ts';
import { paths } from '../../../app/paths.ts';
import {
  BlueTick,
  Button,
  ButtonLink,
  cx,
  ErrorState,
  Icon,
  Skeleton,
  TextField,
  useLayout,
} from '../../../design/index.ts';
import { notificationFrame } from '../../../notifications/data.ts';
import { endpoints, type MyApplication, rateLimitUntil, shortDate } from '../data.ts';
import { useFocusAfter } from '../../discovery/focus.ts';
import {
  ACCOUNT_TYPES,
  accountTypeLabel,
  DESCRIPTION_LIMIT,
  DESCRIPTION_MIN,
  DESCRIPTION_MISSING,
  DESCRIPTION_SHORT,
  descriptionTooLong,
  descriptionTooShort,
  LINK_INSECURE,
  LINK_INVALID,
  normalisedLink,
  linkTooLong,
  refusedField,
  shownLink,
} from '../verification.ts';

type AccountType = Schemas['AccountType'];
type Loaded =
  | { status: 'loading' }
  | { status: 'ready'; application: MyApplication | null }
  | { status: 'failed' };

const VERIFIED = paths.settings('verified');
const APPLY = `${VERIFIED}/apply`;
/** The state of the navigation after Send: the status takes the focus (WDI-019). */
const SENT = { sent: true };

/** The user's application; a decision that arrives live is read at once (WDI-013). */
function useApplication(): [Loaded, () => void] {
  const [loaded, setLoaded] = useState<Loaded>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['MyVerification']>(endpoints.verification, { signal: controller.signal })
      .then((answer) => setLoaded({ status: 'ready', application: answer.application ?? null }))
      .catch(() => {
        if (controller.signal.aborted) return;
        // A live reload that fails keeps what is shown.
        setLoaded((current) => (current.status === 'ready' ? current : { status: 'failed' }));
      });
    return () => controller.abort();
  }, [version]);
  const refresh = () => setVersion((value) => value + 1);
  useLive({
    frame: (raw) => {
      const frame = notificationFrame(raw);
      if (frame?.type !== 'notification.created' && frame?.type !== 'notification.updated') return;
      if (frame.data.notification.kind.startsWith('verification_')) refresh();
    },
    resync: refresh,
  });
  return [
    loaded,
    () => {
      setLoaded({ status: 'loading' });
      refresh();
    },
  ];
}

/**
 * `/settings/verified` (FR-03.1, FR-03.2, FR-03.5), inside Settings: the intro (W-VERIFIED-01)
 * without an application, otherwise its status (W-VERIFIED-03). `/settings/verified/apply` is the
 * form (W-VERIFIED-02); while an application is pending or approved it leads to the status.
 */
export default function VerifiedScreen({ mode }: { mode: 'status' | 'apply' }) {
  const [loaded, reload] = useApplication();
  // A failed load keeps the id of the route's first screen, with Try again inside.
  const entryId = mode === 'apply' ? 'W-VERIFIED-02' : 'W-VERIFIED-01';

  if (loaded.status === 'loading') {
    return (
      <Page testId="W-VERIFIED-03" title="Verified account" busy>
        <Skeleton shape="row" className="h-40" />
      </Page>
    );
  }
  if (loaded.status === 'failed') {
    return (
      <Page testId={entryId} title="Verified account">
        <ErrorState onRetry={reload} />
      </Page>
    );
  }
  const { application } = loaded;
  if (mode === 'apply') {
    if (application && (application.status === 'pending' || application.status === 'approved')) {
      return <Navigate to={VERIFIED} replace />;
    }
    return <ApplicationForm previous={application} />;
  }
  if (!application) return <Intro />;
  return <Status application={application} />;
}

/** The settings page frame: on phones a way back to the Settings list (no sidebar there). */
function Page({
  testId,
  title,
  eyebrow,
  sub,
  busy = false,
  hideTitle = false,
  children,
}: {
  testId: string;
  title: string;
  /** The state card is the page's head (W-VERIFIED-03): the title is for screen readers. */
  hideTitle?: boolean;
  eyebrow?: string;
  sub?: string;
  busy?: boolean;
  children: ReactNode;
}) {
  const phone = useLayout() === 'phone';
  useEffect(() => setPageTitle(title), [title]);
  return (
    <section
      data-testid={testId}
      aria-busy={busy || undefined}
      className="flex w-full max-w-180 min-w-0 flex-col gap-6"
    >
      <header className="flex flex-col gap-2">
        {/* On a phone a card-headed page names itself beside the arrow: "← VERIFIED ACCOUNT"
            (W-VERIFIED-03.pending-phone-web, RR-055). */}
        {phone && (
          <div className={cx(hideTitle && 'flex items-center gap-1')}>
            <Link
              to="/settings"
              aria-label="Back to Settings"
              data-testid={`${testId}.back`}
              className="-ml-3 grid size-11 shrink-0 place-items-center rounded-full text-text-primary hover:bg-surface-2"
            >
              <Icon name="arrow_back" size={24} />
            </Link>
            {hideTitle && (
              <h1 className="type-display-m text-text-primary uppercase [overflow-wrap:anywhere]">
                {title}
              </h1>
            )}
          </div>
        )}
        {eyebrow && (
          <p className="type-mono-s tracking-widest text-accent-text uppercase">{eyebrow}</p>
        )}
        {!(phone && hideTitle) && (
          <h1
            className={cx(
              hideTitle && 'sr-only',
              'type-display-l text-text-primary uppercase [overflow-wrap:anywhere]',
            )}
          >
            {title}
          </h1>
        )}
        {sub && <p className="type-body-l text-text-secondary">{sub}</p>}
      </header>
      {children}
    </section>
  );
}

function SectionTitle({ children }: { children: ReactNode }) {
  return <h2 className="type-display-s text-text-primary uppercase">{children}</h2>;
}

function Checklist({ items, kind }: { items: string[]; kind: 'yes' | 'no' }) {
  return (
    <ul className="flex flex-col gap-3">
      {items.map((item) => (
        <li key={item} className="flex items-start gap-3 type-body-l text-text-primary">
          <Icon
            name={kind === 'yes' ? 'check' : 'remove'}
            size={20}
            className={cx(
              'mt-0.5 shrink-0',
              kind === 'yes' ? 'text-success-text' : 'text-text-tertiary',
            )}
          />
          {item}
        </li>
      ))}
    </ul>
  );
}

/** W-VERIFIED-01.intro: what the blue tick is, who it is for, what it does and does not do. */
function Intro() {
  return (
    <Page
      testId="W-VERIFIED-01"
      eyebrow="Verified account"
      title="The blue tick"
      sub="It shows people that a film club, cinema, festival or critic on Solaris is the real one."
    >
      <SectionTitle>Who it&apos;s for</SectionTitle>
      <ul className="grid grid-cols-1 gap-3 tablet:grid-cols-2">
        {ACCOUNT_TYPES.map((type) => (
          <li
            key={type.value}
            className="flex items-start gap-3 rounded-m border border-outline-subtle bg-surface-1 p-4"
          >
            <Icon name={type.icon} size={24} className="shrink-0 text-text-secondary" />
            <span className="flex flex-col gap-0.5">
              <span className="type-title-m text-text-primary">{type.label}</span>
              <span className="type-body-m text-text-secondary">{type.description}</span>
            </span>
          </li>
        ))}
      </ul>
      <SectionTitle>What it unlocks</SectionTitle>
      <Checklist
        kind="yes"
        items={[
          'Create public rooms that anyone can find and join',
          'A blue tick next to your name, everywhere',
          'Your account type on your cinema, like "Film club"',
        ]}
      />
      <SectionTitle>What it doesn&apos;t do</SectionTitle>
      <Checklist
        kind="no"
        items={[
          "It doesn't change matching, privacy or recommendations",
          "It isn't for personal or fan accounts",
        ]}
      />
      <div>
        <ButtonLink to={APPLY} variant="primary" testId="W-VERIFIED-01.apply">
          Apply
        </ButtonLink>
      </div>
    </Page>
  );
}

type Problems = { type?: string; description?: string; link?: string };

/**
 * W-VERIFIED-02: the account type (four radio cards), the description (counted to 500) and a
 * supporting link. After a rejection or a removed tick, that status sits above the form and the
 * last answers are filled in.
 */
function ApplicationForm({ previous }: { previous: MyApplication | null }) {
  const navigate = useNavigate();
  const [type, setType] = useState<AccountType | null>(previous?.account_type ?? null);
  const [description, setDescription] = useState(previous?.description ?? '');
  const [link, setLink] = useState(previous?.link ?? '');
  const [problems, setProblems] = useState<Problems>({});
  const [sending, setSending] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const [limited, setLimited] = useState<number | null>(null);
  const linkOk = normalisedLink(link);
  const form = useRef<HTMLFormElement>(null);
  const focusAfter = useFocusAfter();

  /** Shows the problems and leads to the first field to fix (WDI-014). */
  function show(found: Problems) {
    setProblems(found);
    const first = found.type
      ? '[role="radio"][tabindex="0"]'
      : found.description
        ? 'textarea'
        : found.link
          ? 'input'
          : null;
    if (first) focusAfter(() => form.current?.querySelector<HTMLElement>(first));
  }

  function check(): Problems {
    const found: Problems = {};
    if (!type) found.type = 'Choose the kind of account.';
    if (!description.trim()) found.description = DESCRIPTION_MISSING;
    else if (descriptionTooShort(description)) found.description = DESCRIPTION_SHORT;
    // A text kept from before the 500 limit (BG-SOC-06).
    else if (descriptionTooLong(description))
      found.description = `The description must be ${DESCRIPTION_MIN}–${DESCRIPTION_LIMIT} characters.`;
    if (!linkOk) found.link = LINK_INVALID;
    else if (linkOk.startsWith('http://')) found.link = LINK_INSECURE;
    return found;
  }

  async function send() {
    const found = check();
    show(found);
    setFailed(null);
    if (Object.keys(found).length > 0 || !type || !linkOk) return;
    setSending(true);
    try {
      await api(endpoints.applications, {
        method: 'POST',
        body: { account_type: type, description: description.trim(), link: linkOk },
      });
      navigate(VERIFIED, { replace: true, state: SENT });
    } catch (error) {
      setSending(false);
      if (error instanceof ApiError && error.status === 409) {
        // Already pending or verified (another tab): the status says which.
        navigate(VERIFIED, { replace: true, state: SENT });
      } else if (error instanceof ApiError && error.status === 422) {
        const field = refusedField(error.message);
        if (field) show({ [field]: error.message });
        else setFailed('refused');
      } else if (error instanceof ApiError && error.status === 429) {
        setLimited(rateLimitUntil(error));
        setFailed('You’ve sent a lot of applications today. Try again later.');
      } else {
        setFailed('network');
      }
    }
  }

  const linkFine = linkOk !== null && linkOk.startsWith('https://') && !linkTooLong(linkOk);
  return (
    <Page testId="W-VERIFIED-02" eyebrow="Verified account" title="Apply for the blue tick">
      {previous && (previous.status === 'rejected' || previous.status === 'revoked') && (
        <StatusCard application={previous} compact />
      )}
      <form
        ref={form}
        noValidate
        className="flex flex-col gap-6"
        onSubmit={(event) => {
          event.preventDefault();
          void send();
        }}
      >
        <TypeCards
          value={type}
          onChange={(next) => {
            setType(next);
            setProblems((current) => ({ ...current, type: undefined }));
          }}
          error={problems.type}
        />
        <TextField
          label="Description"
          value={description}
          onChange={(value) => {
            setDescription(value);
            if (problems.description)
              setProblems((current) => ({ ...current, description: undefined }));
          }}
          multiline
          rows={4}
          counterLimit={DESCRIPTION_LIMIT}
          alwaysCount
          counterBesideLabel
          error={problems.description}
          hint={
            descriptionTooShort(description) ? `At least ${DESCRIPTION_MIN} characters.` : undefined
          }
          placeholder="What the account does, where, and since when."
          testId="W-VERIFIED-02.description"
        />
        <TextField
          label="Supporting link"
          value={link}
          onChange={(value) => {
            setLink(value);
            if (problems.link) setProblems((current) => ({ ...current, link: undefined }));
          }}
          type="url"
          inputMode="url"
          autoComplete="url"
          placeholder="https://"
          error={problems.link}
          notes={linkFine && !problems.link ? [{ tone: 'ok', text: 'Looks good' }] : undefined}
          hint={linkFine ? undefined : 'A website or page that shows the account is yours.'}
          testId="W-VERIFIED-02.link"
        />
        <p className="type-body-m text-text-tertiary">
          The Solaris team reviews each application by hand and may open your link.
        </p>
        {failed && (
          <div
            role="alert"
            data-testid="W-VERIFIED-02.error"
            className="flex items-start gap-3 rounded-m bg-danger-container p-4 text-danger-text"
          >
            <Icon name="error" size={20} className="mt-0.5 shrink-0" />
            {failed === 'network' || failed === 'refused' ? (
              <p className="type-body-m">
                <strong className="block type-title-s">Couldn&apos;t send your application</strong>
                Your answers are kept.
                {/* A refusal comes back however often it is sent, so it is not the connection. */}
                {failed === 'network' && ' Check your connection and try again.'}
              </p>
            ) : (
              <p className="type-body-m">{failed}</p>
            )}
          </div>
        )}
        <div className="flex flex-col-reverse gap-3 tablet:flex-row tablet:justify-end">
          <ButtonLink to={VERIFIED} variant="secondary" testId="W-VERIFIED-02.cancel">
            Cancel
          </ButtonLink>
          <Button
            type="submit"
            variant="primary"
            loading={sending}
            loadingLabel="Sending"
            rateLimitedUntil={limited}
            testId="W-VERIFIED-02.send"
          >
            Send application
          </Button>
        </div>
      </form>
    </Page>
  );
}

/** The four account types as radio cards (arrow keys move the choice, as in a radio group). */
function TypeCards({
  value,
  onChange,
  error,
}: {
  value: AccountType | null;
  onChange: (type: AccountType) => void;
  error?: string;
}) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const selected = ACCOUNT_TYPES.findIndex((type) => type.value === value);

  function onKeyDown(event: KeyboardEvent, index: number) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = (index + step + ACCOUNT_TYPES.length) % ACCOUNT_TYPES.length;
    onChange(ACCOUNT_TYPES[next].value);
    refs.current[next]?.focus();
  }

  return (
    <fieldset className="flex flex-col gap-3">
      <legend className="mb-3 type-display-s text-text-primary uppercase">Account type</legend>
      <div
        role="radiogroup"
        aria-label="Account type"
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? 'verified-type-error' : undefined}
        className="grid grid-cols-1 gap-3 tablet:grid-cols-2"
      >
        {ACCOUNT_TYPES.map((type, index) => {
          const checked = type.value === value;
          return (
            <button
              key={type.value}
              ref={(element) => {
                refs.current[index] = element;
              }}
              type="button"
              role="radio"
              aria-checked={checked}
              tabIndex={checked || (selected === -1 && index === 0) ? 0 : -1}
              data-testid={`W-VERIFIED-02.type.${type.testId}`}
              onClick={() => onChange(type.value)}
              onKeyDown={(event) => onKeyDown(event, index)}
              className={cx(
                'flex min-h-11 items-start gap-3 rounded-m border p-4 text-left transition-colors duration-fast',
                checked
                  ? 'border-accent-text bg-accent-container'
                  : 'border-outline-subtle bg-surface-1 hover:bg-surface-2',
              )}
            >
              {/* Type icon left, radio right (W-VERIFIED-02.application-form, RR-054). */}
              <Icon
                name={type.icon}
                size={24}
                className={cx(
                  'mt-0.5 shrink-0',
                  checked ? 'text-accent-text' : 'text-text-secondary',
                )}
              />
              <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                <span className="type-title-m text-text-primary">{type.label}</span>
                <span className="type-body-m text-text-secondary">{type.description}</span>
              </span>
              <Icon
                name={checked ? 'radio_button_checked' : 'radio_button_unchecked'}
                size={20}
                className={cx(
                  'mt-0.5 shrink-0',
                  checked ? 'text-accent-text' : 'text-text-tertiary',
                )}
              />
            </button>
          );
        })}
      </div>
      {error && (
        <p
          id="verified-type-error"
          className="flex items-start gap-1.5 type-body-m text-danger-text"
        >
          <Icon name="error" size={16} className="mt-0.5 shrink-0" />
          {error}
        </p>
      )}
    </fieldset>
  );
}

const LOOKS: Record<
  MyApplication['status'],
  {
    testId: string;
    label: string;
    icon: string;
    title: string;
    text: string;
    tone: string;
    mark: string;
  }
> = {
  pending: {
    testId: 'pending',
    label: 'Pending',
    icon: 'schedule',
    title: 'Application sent',
    text: "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
    tone: 'border-warning-text/40 bg-warning-container',
    mark: 'text-warning-text',
  },
  approved: {
    testId: 'approved',
    label: 'Verified',
    icon: 'verified',
    title: "You're verified",
    text: 'Your blue tick now shows next to your name everywhere on Solaris, and you can create public rooms.',
    tone: 'border-verified-text/40 bg-verified-container',
    mark: 'text-verified-tick',
  },
  rejected: {
    testId: 'not-approved',
    label: 'Not approved',
    icon: 'info',
    title: 'Not approved this time',
    text: "Thanks for applying. The team couldn't confirm the account from what was sent.",
    tone: 'border-outline-subtle bg-surface-1',
    mark: 'text-text-secondary',
  },
  revoked: {
    testId: 'blue-tick-removed',
    label: 'Tick removed',
    icon: 'remove_moderator',
    title: 'Your blue tick was removed',
    text: "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
    tone: 'border-outline-subtle bg-surface-1',
    mark: 'text-text-secondary',
  },
};

/**
 * The application's state as a card, tinted by the state: the mark, the state's label and
 * title, what was sent (pending) or why (not approved, removed), and what it means.
 */
function StatusCard({
  application,
  compact = false,
  focused = false,
}: {
  application: MyApplication;
  compact?: boolean;
  /** The title takes the focus as the card appears. */
  focused?: boolean;
}) {
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (focused) title.current?.focus();
  }, [focused]);
  const look = LOOKS[application.status];
  const decided = application.revoked_at ?? application.decided_at;
  const reason =
    (application.status === 'rejected'
      ? application.rejection_reason
      : application.revocation_reason) ?? 'No reason was given.';
  const rows: [string, ReactNode, string?][] =
    application.status === 'pending'
      ? [
          ['Type', accountTypeLabel(application.account_type)],
          ['Description', application.description],
          ['Link', shownLink(application.link)],
          ['Sent', shortDate(application.created_at)],
        ]
      : application.status === 'approved'
        ? [['Type', accountTypeLabel(application.account_type)]]
        : [['Reason', reason, compact ? undefined : 'W-VERIFIED-03.reason']];
  return (
    <section className={cx('flex flex-col gap-4 rounded-l border p-5', look.tone)}>
      <div className="flex items-center gap-3">
        <span
          className={cx(
            'grid size-12 shrink-0 place-items-center rounded-full bg-surface-0',
            look.mark,
          )}
        >
          <Icon name={look.icon} size={24} filled />
        </span>
        <div className="flex min-w-0 flex-col">
          <p className={cx('type-mono-s tracking-widest uppercase', look.mark)}>
            {look.label}
            {decided && application.status !== 'pending' && compact
              ? ` · ${shortDate(decided)}`
              : ''}
          </p>
          <h2
            ref={title}
            tabIndex={-1}
            className="type-display-m text-text-primary uppercase outline-none"
          >
            {look.title}
          </h2>
        </div>
      </div>
      <dl className="grid grid-cols-1 gap-x-6 gap-y-3 tablet:grid-cols-[8rem_1fr]">
        {rows.map(([label, value, testId]) => (
          <div key={label} className="contents">
            <dt className="pt-1 type-mono-s text-text-tertiary uppercase">{label}</dt>
            <dd
              data-testid={testId}
              className="type-body-l text-text-primary [overflow-wrap:anywhere]"
            >
              {value}
            </dd>
          </div>
        ))}
      </dl>
      <p className="type-body-m text-text-secondary">{look.text}</p>
    </section>
  );
}

/** W-VERIFIED-03: pending, approved, not approved or tick removed. */
function Status({ application }: { application: MyApplication }) {
  const me = useCurrentUser();
  const sent = (useLocation().state as { sent?: boolean } | null)?.sent === true;
  const look = LOOKS[application.status];
  const again = application.status === 'rejected' || application.status === 'revoked';
  return (
    <Page testId="W-VERIFIED-03" title="Verified account" hideTitle>
      <div data-testid={`W-VERIFIED-03.${look.testId}`} className="flex flex-col gap-4">
        <StatusCard application={application} focused={sent} />
        {application.status === 'approved' && (
          <>
            <div className="flex flex-col gap-2 rounded-l bg-surface-1 px-4 py-4 tablet:flex-row tablet:items-center tablet:gap-16">
              <p className="type-mono-s text-text-tertiary uppercase">Your name now</p>
              <p className="flex min-w-0 items-center gap-2 type-display-m text-text-primary uppercase">
                <span className="min-w-0 [overflow-wrap:anywhere]">{me?.username}</span>
                <BlueTick size={24} accountType={application.account_type} />
              </p>
            </div>
            <div>
              <ButtonLink
                to={paths.newRoom()}
                variant="primary"
                icon="add"
                testId="W-VERIFIED-03.create-room"
              >
                Create a public room
              </ButtonLink>
            </div>
          </>
        )}
        {again && (
          <div>
            <ButtonLink to={APPLY} variant="secondary" testId="W-VERIFIED-03.apply-again">
              Apply again
            </ButtonLink>
          </div>
        )}
      </div>
    </Page>
  );
}
