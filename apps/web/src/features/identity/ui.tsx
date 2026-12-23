import { type ReactNode, useId } from 'react';
import { Link, useLocation, useNavigate } from 'react-router';
import { cx, Icon, Logo, useLayout } from '../../design/index.ts';
import { useDocumentTitle } from './authState.ts';

/**
 * The pieces the identity screens share: the auth page frame with its poster wall (W-AUTH-02 …
 * W-AUTH-06), the link pages (W-AUTH-07, W-AUTH-08), text links and the settings rows. Fields,
 * notices (C-BANNER inline), the inbox ticket (static C-TICKET-CARD) and the switch (C-SWITCH)
 * come from the design system.
 */

/** The tones of the decorative poster tiles: token containers, nothing else. */
const TILE_TONES = [
  'bg-accent-fill/35',
  'bg-verified-tick/30',
  'bg-success-text/25',
  'bg-warning-text/25',
  'bg-accent-text/25',
  'bg-verified-text/25',
  'bg-surface-3',
  'bg-danger-text/25',
  'bg-success-container',
  'bg-accent-container',
  'bg-warning-container',
];

/**
 * The poster wall under projector light (W-AUTH-01, W-AUTH-02 …): tilted poster-shaped tiles in
 * the token tones. Decorative only, hidden from screen readers. `rows` and `columns` set how
 * many tiles fill it.
 */
export function PosterWall({
  className,
  columns = 5,
  rows = 5,
}: {
  className?: string;
  columns?: number;
  rows?: number;
}) {
  return (
    <div aria-hidden="true" className={cx('pointer-events-none overflow-hidden', className)}>
      <div
        className="grid origin-top-left -translate-x-[8%] -translate-y-[6%] -rotate-6 scale-115 gap-3 overflow-hidden"
        style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
      >
        {Array.from({ length: columns * rows }, (_, index) => (
          <div
            key={index}
            className={cx(
              'aspect-[2/3] rounded-s',
              TILE_TONES[(index * 3 + Math.floor(index / columns)) % TILE_TONES.length],
            )}
          />
        ))}
      </div>
    </div>
  );
}

/**
 * Back on a phone: the page before (WID-006), or the start page when the visit began here. A link,
 * so it still says where it leads without a history.
 */
function BackArrow() {
  const location = useLocation();
  const navigate = useNavigate();
  return (
    <Link
      to="/"
      aria-label="Back"
      onClick={(event) => {
        if (location.key === 'default') return;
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
 * 400 px column on the right; 768–1023 px a poster band over the centred column; phones only
 * the column, under the logo.
 */
export function AuthLayout({
  testId,
  eyebrow,
  title,
  intro,
  children,
}: {
  testId: string;
  eyebrow: string;
  title: string;
  intro?: ReactNode;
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
        <PosterWall className="absolute inset-0" columns={5} rows={6} />
        <div
          aria-hidden="true"
          className="absolute inset-0 bg-linear-to-r from-transparent via-transparent to-surface-0"
        />
        <div aria-hidden="true" className="absolute inset-0 bg-(image:--gradient-scrim-poster)" />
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
          <PosterWall className="absolute inset-0" columns={8} rows={2} />
          <div aria-hidden="true" className="absolute inset-0 bg-(image:--gradient-scrim-poster)" />
          <Logo variant="wordmark" className="absolute top-4 left-6" />
        </div>
        <div className="flex items-center gap-1 px-2 pt-2 tablet:hidden">
          <BackArrow />
          <Logo variant="wordmark" size="s" />
        </div>
        <section
          data-testid={testId}
          className="mx-auto flex w-full max-w-110 flex-1 flex-col gap-4 px-5 py-6 tablet:justify-center tablet:px-6 tablet:py-8 laptop-compact:max-w-100 laptop-compact:px-0"
        >
          <header className="flex flex-col gap-2">
            <p className="type-mono-s text-accent-text uppercase">{eyebrow}</p>
            <h1 className="type-display-xl text-text-primary uppercase [overflow-wrap:anywhere]">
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
  iconTone?: 'neutral' | 'success' | 'accent';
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
        className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-2/3 bg-[radial-gradient(ellipse_at_top,var(--color-accent-container),transparent_65%)] opacity-70"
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
          <span
            className={cx(
              'grid size-12 place-items-center rounded-full',
              iconTone === 'success' && 'bg-success-text text-surface-0',
              iconTone === 'accent' && 'bg-accent-container text-accent-text',
              iconTone === 'neutral' && 'text-text-secondary',
            )}
          >
            <Icon
              name={icon}
              size={iconTone === 'neutral' ? 48 : 28}
              filled={iconTone !== 'neutral'}
            />
          </span>
        ) : null}
        <h1 className="type-display-xl text-text-primary uppercase [overflow-wrap:anywhere]">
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
 * One settings row: an icon, a label with its value under it, an action on the right (under
 * the text on phones) and an optional note with an info icon.
 */
export function SettingsRow({
  icon,
  label,
  value,
  note,
  action,
  actionClassName,
  danger = false,
  testId,
}: {
  icon: ReactNode;
  label: ReactNode;
  value?: ReactNode;
  note?: ReactNode;
  action?: ReactNode;
  /** Sizes the action's box (Google's button measures it). */
  actionClassName?: string;
  danger?: boolean;
  testId?: string;
}) {
  return (
    <li data-testid={testId} className="flex flex-col gap-2 px-4 py-4">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
        <span className={cx('shrink-0', danger ? 'text-danger-text' : 'text-text-secondary')}>
          {typeof icon === 'string' ? <Icon name={icon} size={22} /> : icon}
        </span>
        <div className="flex min-w-0 flex-1 basis-40 flex-col">
          <span className={cx('type-title-m', danger ? 'text-danger-text' : 'text-text-primary')}>
            {label}
          </span>
          {value && (
            <span className="type-body-m text-text-secondary [overflow-wrap:anywhere]">
              {value}
            </span>
          )}
        </div>
        {action && (
          <div className={cx('flex max-w-full shrink-0 items-center gap-2', actionClassName)}>
            {action}
          </div>
        )}
      </div>
      {note && (
        <p className="flex items-start gap-1.5 pl-10 type-body-m text-text-secondary">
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
    <div className="flex gap-10">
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
              className="type-display-l text-text-primary uppercase [overflow-wrap:anywhere] focus:outline-none"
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
      {aside && wide && <aside className="w-80 shrink-0 pt-20">{aside}</aside>}
    </div>
  );
}
