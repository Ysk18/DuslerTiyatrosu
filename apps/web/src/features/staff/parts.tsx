import { type FormEvent, type ReactNode, type Ref, useId, useRef } from 'react';
import {
  Button,
  type ButtonProps,
  cx,
  Dialog,
  Icon,
  Menu,
  Skeleton,
  Spinner,
} from '../../design/index.ts';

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
      className="flex flex-col items-start gap-4 rounded-m border border-outline-subtle bg-surface-1 p-7 tablet:flex-row tablet:items-center"
    >
      <Icon name="error" size={32} className="shrink-0 text-danger-text" />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <p className="type-title-m text-text-primary">{title}</p>
        <p className="type-body-m text-text-secondary">{text}</p>
      </div>
      <Button variant="secondary" size="s" icon="refresh" onClick={onReload}>
        Reload
      </Button>
    </div>
  );
}

/** The mono face for a value (a date, an age, a count): `type-mono-s` alone is for labels. */
export const MONO_VALUE = 'type-mono-s tracking-normal normal-case';

/** The empty state inside a staff table's box: the header row stays above it. */
export function TableEmpty({
  icon,
  title,
  text,
  action,
  testId,
}: {
  icon: string;
  title: string;
  text?: string;
  action?: ReactNode;
  testId: string;
}) {
  return (
    <div
      data-testid={testId}
      className="flex flex-col items-center gap-2 px-4 py-14 text-center [overflow-wrap:anywhere]"
    >
      <Icon name={icon} size={40} className="text-outline-strong" />
      <p className="type-title-m text-text-primary">{title}</p>
      {text && <p className="max-w-100 type-body-m text-text-secondary">{text}</p>}
      {action && <div className="mt-1 flex flex-wrap justify-center gap-2">{action}</div>}
    </div>
  );
}

/**
 * An action this person cannot use here: a dashed grey outline at full strength, with the
 * reason and an info icon under it. It keeps the focus, so the reason is read with it.
 */
export function BlockedButton({
  reason,
  className,
  ...button
}: Omit<ButtonProps, 'disabledReason' | 'onClick' | 'variant'> & { reason: string }) {
  const id = useId();
  return (
    <span
      className={cx('flex flex-col items-start gap-1', button.fullWidth ? 'w-full' : 'max-w-55')}
    >
      <Button
        {...button}
        aria-disabled
        aria-describedby={id}
        className={cx(
          'border border-dashed border-outline-subtle! bg-surface-1! text-text-tertiary! opacity-100!',
          className,
        )}
      />
      <span id={id} className="flex gap-1 type-label-m font-regular text-text-secondary">
        <Icon name="info" size={15} className="shrink-0" />
        {reason}
      </span>
    </span>
  );
}

/** A state inside a page or a panel: "Already closed by another moderator", a running scan. */
export function StateBox({
  tone,
  icon = 'info',
  title,
  children,
  busy = false,
  testId,
  ref,
}: {
  tone: 'info' | 'warning';
  icon?: string;
  title: ReactNode;
  children?: ReactNode;
  /** A spinner at the right end. */
  busy?: boolean;
  testId: string;
  ref?: Ref<HTMLDivElement>;
}) {
  const info = tone === 'info';
  return (
    <div
      ref={ref}
      role="status"
      tabIndex={-1}
      data-testid={testId}
      className={cx(
        'flex gap-2.5 rounded-m border px-3.5 py-3',
        info
          ? 'border-verified-text/30 bg-verified-container'
          : 'border-warning-text/30 bg-warning-container',
      )}
    >
      <Icon
        name={icon}
        size={20}
        className={cx('shrink-0', info ? 'text-verified-text' : 'text-warning-text')}
      />
      <div className="flex min-w-0 flex-1 flex-col gap-0.5 [overflow-wrap:anywhere]">
        <p className="type-label-l text-text-primary">{title}</p>
        {children && <div className="type-body-m text-text-secondary">{children}</div>}
      </div>
      {busy && (
        <span className="shrink-0 text-warning-text">
          <Spinner />
        </span>
      )}
    </div>
  );
}

/**
 * A list with its open item: from 1024 px the panel is a column docked to the right edge, from
 * the staff bar to the bottom of the window, scrolling on its own (W-MOD-01, W-ADMIN-08).
 */
export function SplitView({
  list,
  panel,
  size,
}: {
  list: ReactNode;
  panel: ReactNode;
  /** The panel's width: `m` 380 / 440 px, `l` 420 / 480 px (from 1600 px). */
  size: 'm' | 'l';
}) {
  if (!panel) return <div className="flex min-w-0 flex-1 flex-col">{list}</div>;
  return (
    <div
      className={cx(
        'grid min-w-0 flex-1 gap-x-7',
        size === 'l'
          ? 'grid-cols-[minmax(0,1fr)_26.25rem] wide:grid-cols-[minmax(0,1fr)_30rem]'
          : 'grid-cols-[minmax(0,1fr)_23.75rem] wide:grid-cols-[minmax(0,1fr)_27.5rem]',
      )}
    >
      {list}
      <div className="-my-6 -mr-7 border-l border-surface-3 bg-surface-1">{panel}</div>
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

/**
 * The last row of a staff table's box (its `footer`): `children` at the left (rows per page),
 * the range and the arrows at the right. An arrow that leads nowhere is dimmed.
 */
export function PagerRow({
  range,
  rangeTestId,
  hasPrevious,
  hasNext,
  onPrevious,
  onNext,
  children,
}: {
  range: string;
  rangeTestId: string;
  hasPrevious: boolean;
  hasNext: boolean;
  onPrevious: () => void;
  onNext: () => void;
  children?: ReactNode;
}) {
  const arrow = 'disabled:text-outline-strong disabled:opacity-100';
  return (
    <div className="flex min-h-13 flex-wrap items-center gap-x-2.5 border-t border-surface-3 bg-surface-1 px-3 type-body-m text-text-secondary">
      {children}
      <p role="status" data-testid={rangeTestId} className="ml-auto">
        {range}
      </p>
      <div className="flex">
        <Button
          variant="ghost"
          size="s"
          icon="chevron_left"
          label="Previous page"
          disabled={!hasPrevious}
          onClick={onPrevious}
          className={arrow}
        />
        <Button
          variant="ghost"
          size="s"
          icon="chevron_right"
          label="Next page"
          disabled={!hasNext}
          onClick={onNext}
          className={arrow}
        />
      </div>
    </div>
  );
}

/** The keyboard hints under a staff table: "↑↓ Move between rows · Enter Open". */
export function KeyHints({ keys }: { keys: [string, string][] }) {
  return (
    <p
      aria-hidden="true"
      className={cx(
        'hidden flex-wrap items-center gap-x-4 gap-y-4 text-text-tertiary laptop-compact:flex',
        MONO_VALUE,
      )}
    >
      {keys.map(([key, what]) => (
        <span key={key} className="inline-flex items-center gap-1.5">
          <kbd className="inline-grid h-5 min-w-5 place-items-center rounded-xs border border-outline-strong px-1 text-text-secondary">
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
          <p
            className={cx(
              'col-span-2 text-text-secondary max-tablet:pb-1 tablet:col-span-1 tablet:pt-1.5',
              MONO_VALUE,
            )}
          >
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
    <fieldset className="flex flex-col">
      <legend className="mb-1 type-label-m text-text-secondary">{label}</legend>
      <div className="flex h-11 overflow-hidden rounded-m border border-outline-strong">
        {options.map(([option, text, icon]) => (
          <label
            key={option}
            data-testid={`${testId}-${option}`}
            className={cx(
              'relative flex cursor-pointer items-center justify-center gap-1.5 px-4 type-label-l transition-colors duration-fast not-last:border-r not-last:border-outline-strong has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-accent-text',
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

/**
 * The add form over a staff list (W-MOD-06, W-MOD-07): the field, what `children` add to the
 * row, the button, and one line under all of them: the hint, or the error with its icon, which
 * may run past the field.
 */
export function AddForm({
  label,
  value,
  onChange,
  placeholder,
  hint,
  error,
  counterLimit,
  submitLabel,
  busy,
  onSubmit,
  width,
  testId,
  errorTestId,
  submitTestId,
  children,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  hint: string;
  error: string | null;
  /** Counts the letters beside the label from 80 % of this many. */
  counterLimit?: number;
  submitLabel: string;
  busy: boolean;
  onSubmit: () => void;
  /** Tailwind width of the field from a tablet up. */
  width: string;
  testId: string;
  errorTestId: string;
  submitTestId: string;
  children?: ReactNode;
}) {
  const id = useId();
  const counted = counterLimit !== undefined && value.length >= counterLimit * 0.8;
  return (
    <form
      onSubmit={(event: FormEvent) => {
        event.preventDefault();
        onSubmit();
      }}
      className="flex flex-col gap-1.5"
    >
      <div className="flex flex-wrap items-end gap-2">
        <div className={cx('flex w-full flex-col gap-1', width)}>
          <div className="flex items-baseline justify-between gap-3">
            <label
              htmlFor={id}
              className={cx('type-label-m', error ? 'text-danger-text' : 'text-text-secondary')}
            >
              {label}
            </label>
            {counted && (
              <span className={cx('text-text-tertiary', MONO_VALUE)}>
                {value.length} / {counterLimit}
              </span>
            )}
          </div>
          <input
            id={id}
            type="text"
            value={value}
            placeholder={placeholder}
            data-testid={testId}
            aria-invalid={error ? true : undefined}
            aria-describedby={`${id}-line`}
            onChange={(event) => onChange(event.target.value)}
            className={cx(
              'h-11 w-full rounded-m border bg-surface-1 px-3 type-body-m text-text-primary placeholder:text-text-tertiary focus:outline-none focus-visible:outline-none',
              error
                ? 'border-danger-text shadow-[inset_0_0_0_1px_var(--color-danger-text)]'
                : 'border-outline-strong focus:border-accent-text focus:shadow-[inset_0_0_0_1px_var(--color-accent-text)]',
            )}
          />
        </div>
        {children}
        <Button
          type="submit"
          variant="primary"
          testId={submitTestId}
          loading={busy}
          className="h-11! px-4!"
        >
          {submitLabel}
        </Button>
      </div>
      <p
        id={`${id}-line`}
        role={error ? 'alert' : undefined}
        data-testid={error ? errorTestId : undefined}
        className={cx(
          'flex gap-1 type-label-m font-regular',
          error ? 'text-danger-text' : 'text-text-tertiary',
        )}
      >
        <Icon name={error ? 'error' : 'info'} size={16} className="shrink-0" />
        {error ?? hint}
      </p>
    </form>
  );
}

/**
 * The staff areas' confirmation: C-CONFIRMATION with the small heading of the frames ("WORD
 * LISTS") over the question. While the change is saved it cannot be closed (WST-064): it would
 * look cancelled and still happen.
 */
export function StaffConfirmation({
  eyebrow,
  title,
  text,
  confirmLabel,
  destructive = false,
  busy,
  onConfirm,
  onCancel,
  testId,
  children,
}: {
  eyebrow: string;
  title: string;
  text?: string;
  confirmLabel: string;
  destructive?: boolean;
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
  /** The buttons are `<testId>.cancel` and `<testId>.confirm`. */
  testId: string;
  children?: ReactNode;
}) {
  const cancel = useRef<HTMLButtonElement>(null);
  return (
    <Dialog
      eyebrow={eyebrow}
      title={title}
      titleStyle="plain"
      testId={testId}
      initialFocus={cancel}
      onClose={() => !busy && onCancel()}
      actions={
        <>
          <Button
            ref={cancel}
            variant="secondary"
            testId={`${testId}.cancel`}
            disabled={busy}
            onClick={onCancel}
          >
            Cancel
          </Button>
          <Button
            variant={destructive ? 'destructive-confirm' : 'primary'}
            testId={`${testId}.confirm`}
            loading={busy}
            onClick={onConfirm}
          >
            {confirmLabel}
          </Button>
        </>
      }
    >
      {text && <p className="type-body-m text-text-secondary">{text}</p>}
      {children}
    </Dialog>
  );
}
