import { type ReactNode, useId } from 'react';
import { Link, useNavigate } from 'react-router';
import { cx, Icon, Logo, useLayout } from '../../design/index.ts';
import { useDocumentTitle } from './authState.ts';

/**
 * The pieces the identity screens share: the auth page frame with its poster wall (W-AUTH-02 …
 * W-AUTH-06), the link pages (W-AUTH-07, W-AUTH-08), text links and the settings rows. Fields,
 * notices (C-BANNER inline), the inbox ticket (static C-TICKET-CARD) and the switch (C-SWITCH)
 * come from the design system.
 */

/** The hues of the poster tiles, in the order of the frames (W-AUTH-01, W-AUTH-02 …). */
const HUES = [
  30, 200, 120, 300, 60, 170, 10, 350, 140, 250, 330, 50, 80, 230, 90, 280, 190, 15, 220, 100, 160,
  40, 310, 260, 70,
];

/**
 * One poster of the wall: a hue at the lightness and strength of the frames' posters, as
 * `avatarColour` does for people, under the light stripes of a poster without a picture.
 */
const poster = (hue: number) =>
  'repeating-linear-gradient(135deg, color-mix(in srgb, var(--color-text-primary) 6%, transparent) 0 2px, transparent 2px 9px), ' +
  `linear-gradient(165deg, oklch(0.64 0.13 ${hue}), oklch(0.36 0.09 ${(hue + 20) % 360}))`;

/**
 * The poster wall (W-AUTH-01, W-AUTH-02 …): tilted posters that run past every edge of their
 * box, so only the page's own fade ends them. Decorative, hidden from screen readers. `className`
 * places the grid and sets its columns, gap and strength; the parent clips it.
 */
export function PosterWall({ className }: { className: string }) {
  return (
    <div aria-hidden="true" className={cx('pointer-events-none absolute grid', className)}>
      {HUES.map((hue) => (
        <div
          key={hue}
          className="aspect-poster rounded-poster"
          style={{ background: poster(hue) }}
        />
      ))}
    </div>
  );
}

/** Projector light from above the wall, at `x` (a class that sets the gradient's place). */
export function ProjectorLight({ className }: { className: string }) {
  return (
    <div
      aria-hidden="true"
      className={cx(
        'absolute inset-0 [--light:color-mix(in_srgb,var(--color-accent-on-fill)_20%,transparent)]',
        className,
      )}
    />
  );
}

/**
 * Back on a phone: the page before (WID-006), or the start page when the visit began here. A link,
 * so it still says where it leads without a history. The router numbers the entries of this tab from
 * 0; `location.key` cannot tell, because a redirect (a guest sent to Log in) gives a new key.
 */
function BackArrow() {
  const navigate = useNavigate();
  return (
    <Link
      to="/"
      aria-label="Back"
      onClick={(event) => {
        const entry = window.history.state as { idx?: number | null } | null;
        if (!((entry?.idx ?? 0) > 0)) return;
        event.preventDefault();
        void navigate(-1);
      }}
      className="grid size-11 place-items-center rounded-full text-text-primary hover:bg-surface-2"
    >
      <Icon name="arrow_back" size={24} />
    </Link>
  );
}

/**
 * The frame of the sign-in pages (W-AUTH-02 … W-AUTH-06), without the app shell: from 1024 px
 * the poster wall fills the left half with the SOLARIS wordmark and tagline, the form sits in a
 * 400 px column on the right; 768–1023 px a poster band over a 440 px column; phones only the
 * column, under the Back arrow (`phoneBack`; W-AUTH-06 has nothing to go back to).
 */
export function AuthLayout({
  testId,
  eyebrow,
  title,
  intro,
  phoneBack = true,
  children,
}: {
  testId: string;
  eyebrow: string;
  title: string;
  intro?: ReactNode;
  phoneBack?: boolean;
  children: ReactNode;
}) {
  useDocumentTitle(title);
  return (
    <main
      id="content"
      tabIndex={-1}
      data-testid="W-SYSTEM-05.content"
      className="min-h-dvh bg-surface-0 text-text-primary focus:outline-none laptop-compact:grid laptop-compact:grid-cols-2"
    >
      <div className="relative hidden min-h-dvh overflow-hidden laptop-compact:block">
        <PosterWall className="-inset-x-15 -top-15 -rotate-6 grid-cols-5 gap-3 opacity-70" />
        <ProjectorLight className="bg-[radial-gradient(60%_50%_at_30%_0,var(--light),transparent_70%)]" />
        <div
          aria-hidden="true"
          className="absolute inset-0 bg-linear-to-r from-surface-0/20 via-surface-0/55 via-70% to-surface-0"
        />
        <div className="absolute inset-x-12 bottom-12 flex flex-col gap-3">
          {/* The wordmark leads back to the start page (RR-034). */}
          <Logo
            variant="wordmark"
            size="l"
            className="self-start [&>span]:text-[length:calc(var(--text-display-xl)*1.4)]"
          />
          <p className="max-w-100 type-body-l text-text-secondary">
            Your own small cinema. Log films, find your film twin, watch together.
          </p>
        </div>
      </div>
      <div className="flex min-h-dvh flex-col">
        <div className="relative hidden h-60 shrink-0 overflow-hidden tablet:block laptop-compact:hidden">
          <PosterWall className="-inset-x-10 -top-10 -rotate-5 grid-cols-8 gap-2.5 opacity-60" />
          <div
            aria-hidden="true"
            className="absolute inset-0 bg-linear-to-b from-transparent to-surface-0"
          />
        </div>
        {phoneBack && (
          <div className="flex h-14 shrink-0 items-center px-1 tablet:hidden">
            <BackArrow />
          </div>
        )}
        <section
          data-testid={testId}
          className="mx-auto flex w-full flex-1 flex-col gap-3.5 px-5 pt-2 pb-5 tablet:max-w-134 tablet:px-12 tablet:pt-0 tablet:pb-8 laptop-compact:max-w-100 laptop-compact:justify-center laptop-compact:px-0 laptop-compact:pt-8"
        >
          <header className="flex flex-col gap-1.5">
            <p className="type-mono-s text-accent-text uppercase">{eyebrow}</p>
            {/* 44 px, as every auth frame draws it. */}
            <h1 className="type-display-xl text-[length:calc(var(--text-display-xl)*0.917)] text-text-primary uppercase [overflow-wrap:anywhere]">
              {title}
            </h1>
            {intro && <div className="type-body-l text-text-secondary">{intro}</div>}
          </header>
          {children}
        </section>
      </div>
    </main>
  );
}

/**
 * The calm page an e-mail link opens (W-AUTH-07, W-AUTH-08): the SOLARIS wordmark, an icon, a
 * display title, one or two lines and full-width actions in a 420 px column, centred under a
 * soft accent glow. No shell.
 */
export function LinkPage({
  testId,
  icon,
  iconTone = 'neutral',
  title,
  children,
  actions,
  busy = false,
  align = 'center',
}: {
  testId: string;
  icon?: string;
  iconTone?: 'neutral' | 'success';
  title: string;
  children?: ReactNode;
  actions?: ReactNode;
  busy?: boolean;
  /** `start` for the form (W-AUTH-08 new password), `center` for a result. */
  align?: 'center' | 'start';
}) {
  useDocumentTitle(title);
  return (
    <main
      id="content"
      tabIndex={-1}
      data-testid="W-SYSTEM-05.content"
      className="relative isolate flex min-h-dvh flex-col bg-surface-0 px-6 py-16 text-text-primary focus:outline-none"
    >
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 -z-10 bg-[radial-gradient(60%_40%_at_50%_20%,color-mix(in_srgb,var(--color-accent-fill)_12%,transparent),transparent)]"
      />
      <section
        data-testid={testId}
        aria-busy={busy || undefined}
        className={cx(
          'm-auto flex w-full max-w-105 flex-col gap-4',
          align === 'center' ? 'items-center text-center' : 'items-stretch text-left',
        )}
      >
        <Logo variant="wordmark" className="opacity-80" />
        {busy ? (
          <span
            aria-hidden="true"
            className="size-10 animate-spin rounded-full border-3 border-accent-text border-r-transparent motion-reduce:animate-none"
          />
        ) : icon ? (
          <Icon
            name={icon}
            size={48}
            filled={iconTone === 'success'}
            className={iconTone === 'success' ? 'text-success-text' : 'text-text-secondary'}
          />
        ) : null}
        {/* 40 px; the forms 34 px on a phone, so "Set a new password" keeps one line. */}
        <h1
          className={cx(
            'type-display-xl leading-none text-text-primary uppercase [overflow-wrap:anywhere]',
            align === 'start'
              ? 'text-[length:calc(var(--text-display-xl)*0.708)] tablet:text-[length:calc(var(--text-display-xl)*0.833)]'
              : 'text-[length:calc(var(--text-display-xl)*0.833)]',
          )}
        >
          {title}
        </h1>
        {children && <div className="type-body-l text-text-secondary">{children}</div>}
        {actions && <div className="mt-2 flex w-full flex-col gap-3">{actions}</div>}
      </section>
    </main>
  );
}

/** "or with e-mail" between Google and the form, when Google is not offered by GoogleSection. */
export function TextLink({
  to,
  children,
  testId,
  state,
}: {
  to: string;
  children: ReactNode;
  testId?: string;
  state?: unknown;
}) {
  return (
    <Link
      to={to}
      state={state}
      data-testid={testId}
      className="inline-flex min-h-8 items-center rounded-xs type-label-l text-accent-text underline underline-offset-4 hover:text-text-primary"
    >
      {children}
    </Link>
  );
}

/** A text button that looks like a link (Resend link). */
export function TextButton({
  onClick,
  children,
  testId,
  disabled = false,
}: {
  onClick: () => void;
  children: ReactNode;
  testId?: string;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      data-testid={testId}
      aria-disabled={disabled || undefined}
      onClick={() => !disabled && onClick()}
      className="inline-flex min-h-8 items-center rounded-xs type-label-l text-accent-text underline underline-offset-4 hover:text-text-primary aria-disabled:text-text-tertiary aria-disabled:no-underline"
    >
      {children}
    </button>
  );
}

/** A group of settings rows under a mono title (W-ACCOUNT-01 SIGN-IN, SESSIONS …). */
export function SettingsGroup({
  title,
  children,
  testId,
}: {
  title: string;
  children: ReactNode;
  testId?: string;
}) {
  const id = useId();
  return (
    <section aria-labelledby={id} data-testid={testId} className="flex flex-col gap-2">
      <h2 id={id} className="px-1 type-mono-s text-text-secondary uppercase">
        {title}
      </h2>
      <ul className="flex flex-col divide-y divide-surface-0 overflow-hidden rounded-l bg-surface-1">
        {children}
      </ul>
    </section>
  );
}

/**
 * One settings row: an icon, a label with its value under it, an action on the right (on phones
 * too; `actionClassName` can give it a line of its own) and an optional note with an info icon.
 */
export function SettingsRow({
  icon,
  label,
  value,
  note,
  noteId,
  action,
  actionClassName,
  danger = false,
  testId,
}: {
  icon: ReactNode;
  label: ReactNode;
  value?: ReactNode;
  note?: ReactNode;
  /** For an action whose reason is the note (`aria-describedby`). */
  noteId?: string;
  action?: ReactNode;
  /** Sizes the action's box (Google's button measures it). */
  actionClassName?: string;
  danger?: boolean;
  testId?: string;
}) {
  return (
    <li data-testid={testId} className="flex flex-col gap-2 py-2.5 pr-2.5 pl-4">
      <div
        className={cx(
          'flex min-h-10 items-center gap-x-3.5 gap-y-3',
          actionClassName && 'flex-wrap',
        )}
      >
        <span className={cx('grid shrink-0', danger ? 'text-danger-text' : 'text-text-secondary')}>
          {typeof icon === 'string' ? <Icon name={icon} size={22} /> : icon}
        </span>
        <div className="flex min-w-0 flex-1 flex-col">
          <span
            className={cx(
              'type-body-l font-medium',
              danger ? 'text-danger-text' : 'text-text-primary',
            )}
          >
            {label}
          </span>
          {value && (
            <span className="type-body-m text-text-tertiary [overflow-wrap:anywhere]">{value}</span>
          )}
        </div>
        {action && (
          <div className={cx('flex max-w-full shrink-0 items-center gap-2', actionClassName)}>
            {action}
          </div>
        )}
      </div>
      {note && (
        <p id={noteId} className="flex items-start gap-1.5 pl-9 type-body-m text-text-secondary">
          <Icon name="info" size={16} className="mt-0.5 shrink-0" />
          <span>{note}</span>
        </p>
      )}
    </li>
  );
}

/** "Saved" style status read by screen readers only. */
export function LiveStatus({ children }: { children: ReactNode }) {
  return (
    <p role="status" className="sr-only">
      {children}
    </p>
  );
}

/**
 * One settings section (W-ACCOUNT-01, W-PRIVACY-01 …): the display title, on phones with a way
 * back to the settings list, then the section in a 760 px column; `aside` sits beside it from
 * 1280 px (the privacy levels explained).
 */
export function SettingsPage({
  testId,
  title,
  intro,
  aside,
  children,
  busy = false,
}: {
  testId: string;
  title: string;
  intro?: ReactNode;
  aside?: ReactNode;
  children: ReactNode;
  busy?: boolean;
}) {
  useDocumentTitle(title);
  const layout = useLayout();
  const phone = layout === 'phone';
  const wide = layout === 'wide';
  return (
    <div className="flex gap-8">
      <section
        data-testid={testId}
        aria-busy={busy || undefined}
        className="flex w-full max-w-190 min-w-0 flex-col gap-6"
      >
        <header className="flex flex-col gap-2">
          <div className="flex items-center gap-1">
            {phone && (
              <Link
                to="/settings"
                aria-label="Back to Settings"
                data-testid={`${testId}.back`}
                className="-ml-3 grid size-11 shrink-0 place-items-center rounded-full text-text-primary hover:bg-surface-2"
              >
                <Icon name="arrow_back" size={24} />
              </Link>
            )}
            <h1
              tabIndex={-1}
              className={cx(
                'text-text-primary uppercase [overflow-wrap:anywhere] focus:outline-none',
                phone ? 'type-display-s' : 'type-display-l',
              )}
            >
              {title}
            </h1>
          </div>
          {intro && <div className="type-body-l text-text-secondary">{intro}</div>}
        </header>
        {children}
        {/* Below 1280 px the aside follows the sections (RR-033). */}
        {aside && !wide && <aside className="pt-4">{aside}</aside>}
      </section>
      {aside && wide && (
        <aside className="w-66 shrink-0 border-l border-outline-subtle pt-14 pl-6">{aside}</aside>
      )}
    </div>
  );
}
