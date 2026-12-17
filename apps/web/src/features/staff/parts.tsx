import type { ReactNode } from 'react';
import { Button, cx, Icon, Menu, Skeleton } from '../../design/index.ts';

/**
 * A staff page: its root (the frozen screen ID as test id), the title in the display face, a
 * line under it and the page's own actions on the right.
 */
export function StaffPage({
  id,
  title,
  subtitle,
  actions,
  busy,
  children,
  className,
}: {
  id: string;
  title: ReactNode;
  subtitle?: ReactNode;
  actions?: ReactNode;
  busy?: boolean;
  children?: ReactNode;
  className?: string;
}) {
  return (
    <section
      data-testid={id}
      aria-busy={busy || undefined}
      className={cx('flex min-w-0 flex-1 flex-col gap-5', className)}
    >
      <div className="flex flex-wrap items-start justify-between gap-x-4 gap-y-3">
        <div className="flex min-w-0 flex-col gap-1.5">
          <h1 className="type-display-l [overflow-wrap:anywhere] text-text-primary">{title}</h1>
          {subtitle && <div className="type-body-m text-text-secondary">{subtitle}</div>}
        </div>
        {actions && <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div>}
      </div>
      {children}
    </section>
  );
}

/** The staff pages' error card: "… couldn't be loaded", "Nothing has changed…", Reload. */
export function StaffError({
  testId,
  title,
  text = 'Nothing has changed. Try again in a moment.',
  onReload,
}: {
  testId: string;
  title: string;
  text?: string;
  onReload: () => void;
}) {
  return (
    <div
      role="alert"
      data-testid={testId}
      className="flex flex-col items-start gap-3 rounded-l border border-outline-subtle bg-surface-1 p-6"
    >
      <Icon name="error" size={28} className="text-danger-text" />
      <div className="flex flex-col gap-1">
        <p className="type-title-m text-text-primary">{title}</p>
        <p className="type-body-m text-text-secondary">{text}</p>
      </div>
      <Button variant="secondary" size="s" icon="refresh" onClick={onReload}>
        Reload
      </Button>
    </div>
  );
}

/** Rows of grey bars while a card or a list loads. */
export function LoadingRows({ rows = 4 }: { rows?: number }) {
  return (
    <div className="flex flex-col gap-3" aria-hidden="true">
      {Array.from({ length: rows }, (_, index) => (
        <Skeleton key={index} shape="row" />
      ))}
      <p className="sr-only">Loading…</p>
    </div>
  );
}

/** A small label: "CURRENT", "REPORTED", "STAFF ONLY". */
export function Tag({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <span
      className={cx(
        'inline-flex h-5 items-center rounded-xs border border-outline-subtle px-1.5 type-mono-s text-text-secondary',
        className,
      )}
    >
      {children}
    </span>
  );
}

/** "Role: Any ▾": a filter as a menu button; the chosen value is shown and checked. */
export function FilterMenu<T extends string>({
  label,
  value,
  options,
  onChange,
  testId,
}: {
  label: string;
  value: T | null;
  options: [T | null, string][];
  onChange: (value: T | null) => void;
  testId?: string;
}) {
  const current = options.find(([option]) => option === value)?.[1] ?? 'Any';
  const active = value !== null;
  return (
    <Menu
      label={`${label}: ${current}`}
      testId={testId}
      align="start"
      buttonClassName={cx(
        'inline-flex h-10 items-center gap-1.5 rounded-m border px-3 type-label-l transition-colors duration-fast',
        active
          ? 'border-accent-text bg-accent-container text-text-primary'
          : 'border-outline-subtle text-text-secondary hover:bg-surface-2 hover:text-text-primary',
      )}
      button={
        <>
          <span>
            {label}: <span className="text-text-primary">{current}</span>
          </span>
          <Icon name="expand_more" size={18} />
        </>
      }
      entries={options.map(([option, text]) => ({
        kind: 'button' as const,
        label: text,
        icon: option === value ? 'check' : undefined,
        onSelect: () => onChange(option),
      }))}
    />
  );
}

/** The keyboard hints under a staff table: "↑↓ Move between rows · Enter Open". */
export function KeyHints({ keys }: { keys: [string, string][] }) {
  return (
    <p
      aria-hidden="true"
      className="hidden flex-wrap items-center gap-x-4 gap-y-1 type-body-m text-text-tertiary laptop-compact:flex"
    >
      {keys.map(([key, what]) => (
        <span key={key} className="inline-flex items-center gap-1.5">
          <kbd className="inline-grid h-5 min-w-5 place-items-center rounded-xs border border-outline-subtle px-1 type-mono-s text-text-secondary">
            {key}
          </kbd>
          {what}
        </span>
      ))}
    </p>
  );
}

/** One line of a history timeline: date | icon on the line | what happened, who, the reason. */
export interface TimelineEntry {
  key: string;
  at: string;
  icon: string;
  tone: 'danger' | 'success' | 'neutral' | 'warning' | 'verified';
  title: ReactNode;
  lines?: ReactNode[];
  reason?: ReactNode;
  testId?: string;
}

const TONES: Record<TimelineEntry['tone'], string> = {
  danger: 'bg-danger-container text-danger-text',
  success: 'bg-success-container text-success-text',
  neutral: 'bg-surface-2 text-text-secondary',
  warning: 'bg-warning-container text-warning-text',
  verified: 'bg-verified-container text-verified-tick',
};

export function Timeline({ entries, label }: { entries: TimelineEntry[]; label: string }) {
  return (
    <ol aria-label={label} className="flex flex-col">
      {entries.map((entry, index) => (
        <li
          key={entry.key}
          data-testid={entry.testId}
          className="grid grid-cols-[2rem_minmax(0,1fr)] gap-x-3 tablet:grid-cols-[9.5rem_2rem_minmax(0,1fr)]"
        >
          <p className="col-span-2 type-mono-s text-text-tertiary max-tablet:pb-1 max-tablet:normal-case tablet:col-span-1 tablet:pt-1.5">
            {entry.at}
          </p>
          <div className="flex flex-col items-center">
            <span
              aria-hidden="true"
              className={cx(
                'grid size-7 shrink-0 place-items-center rounded-full',
                TONES[entry.tone],
              )}
            >
              <Icon name={entry.icon} size={16} />
            </span>
            {index < entries.length - 1 && <span className="w-px flex-1 bg-outline-subtle" />}
          </div>
          <div className="flex min-w-0 flex-col gap-1 pb-6">
            <p className="pt-1 type-label-l [overflow-wrap:anywhere] text-text-primary">
              {entry.title}
            </p>
            {entry.lines?.map((line, at) => (
              <p key={at} className="type-body-m [overflow-wrap:anywhere] text-text-secondary">
                {line}
              </p>
            ))}
            {entry.reason && (
              <p className="type-body-m [overflow-wrap:anywhere] text-text-secondary">
                <span className="text-text-tertiary">Reason: </span>
                {entry.reason}
              </p>
            )}
          </div>
        </li>
      ))}
    </ol>
  );
}

/** A box of facts: "USERNAME @mertkaya", "E-MAIL …". */
export function Facts({ facts, className }: { facts: [string, ReactNode][]; className?: string }) {
  return (
    <dl className={cx('grid gap-x-6 gap-y-3 tablet:grid-cols-2', className)}>
      {facts.map(([term, value]) => (
        <div key={term} className="flex min-w-0 flex-col gap-0.5">
          <dt className="type-mono-s text-text-tertiary">{term}</dt>
          <dd className="type-body-m [overflow-wrap:anywhere] text-text-primary">{value}</dd>
        </div>
      ))}
    </dl>
  );
}

/** A section heading with a mono note: "History  NEWEST FIRST · ALL STAFF ACTIONS". */
export function SectionTitle({ children, note }: { children: ReactNode; note?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
      <h2 className="type-title-m text-text-primary">{children}</h2>
      {note && <span className="type-mono-s text-text-tertiary">{note}</span>}
    </div>
  );
}

/** "WHAT HAPPENS" with one line per effect. */
export function Effects({ title, effects }: { title: string; effects: [string, string][] }) {
  return (
    <div className="flex flex-col gap-2 rounded-m bg-surface-2 p-4">
      <p className="type-mono-s text-text-tertiary">{title}</p>
      <ul className="flex flex-col gap-1.5">
        {effects.map(([icon, text]) => (
          <li key={text} className="flex gap-2.5 type-body-m text-text-secondary">
            <Icon name={icon} size={18} className="mt-px shrink-0" />
            <span>{text}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Flag / Block as one joined choice; each option's label carries the test id. */
export function ChoiceGroup<T extends string>({
  label,
  name,
  options,
  value,
  onChange,
  testId,
}: {
  label: string;
  name: string;
  options: [T, string, string][];
  value: T;
  onChange: (value: T) => void;
  testId: string;
}) {
  return (
    <fieldset className="flex flex-col gap-1.5">
      <legend className="mb-1.5 type-label-l text-text-secondary">{label}</legend>
      <div className="flex h-12 overflow-hidden rounded-m border border-outline-subtle">
        {options.map(([option, text, icon]) => (
          <label
            key={option}
            data-testid={`${testId}-${option}`}
            className={cx(
              'relative flex cursor-pointer items-center justify-center gap-1.5 px-4 type-label-l transition-colors duration-fast not-last:border-r not-last:border-outline-subtle has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-accent-text',
              value === option
                ? 'bg-accent-container text-text-primary'
                : 'text-text-secondary hover:bg-surface-2',
            )}
          >
            <input
              type="radio"
              name={name}
              value={option}
              checked={value === option}
              onChange={() => onChange(option)}
              className="absolute inset-0 cursor-pointer appearance-none opacity-0"
            />
            <Icon name={icon} size={18} />
            {text}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

/**
 * "Clear filters" beside a toolbar's filter chips: a rose underlined link-style button
 * (W-ADMIN-02.1600-filtered, RR-073).
 */
export function ClearFilters({ onClick }: { onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="inline-flex min-h-11 items-center px-1 type-label-l text-accent-text underline underline-offset-2 hover:no-underline"
    >
      Clear filters
    </button>
  );
}
