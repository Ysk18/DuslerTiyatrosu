import { type InputHTMLAttributes, type KeyboardEvent, type Ref, useId, useState } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

type InputType = 'text' | 'email' | 'password' | 'search' | 'url' | 'tel' | 'number';

/** A status line under a field (C-TEXT-FIELD help lines). */
export interface FieldNote {
  tone: 'ok' | 'pending' | 'warn' | 'tip' | 'error';
  text: string;
  testId?: string;
}

const NOTE_ICONS: Record<FieldNote['tone'], string> = {
  ok: 'check_circle',
  pending: 'progress_activity',
  warn: 'warning',
  tip: 'lightbulb',
  error: 'error',
};

const NOTE_COLORS: Record<FieldNote['tone'], string> = {
  ok: 'text-success-text',
  pending: 'text-text-secondary',
  warn: 'text-warning-text',
  tip: 'text-text-secondary',
  error: 'text-danger-text',
};

export interface TextFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  /** A hint under the field, until an error replaces it. */
  hint?: string;
  /** What is wrong with the value, under the field, tied with `aria-describedby`. */
  error?: string | null;
  /** The content filter refused it: the reason under the field; the text stays. */
  refusal?: string | null;
  /** Shows "n / limit" from 80 % of the limit, and stops typing at it. */
  counterLimit?: number;
  /** Always shows the counter (report comment), not only near the limit. */
  alwaysCount?: boolean;
  /** The counter at the right of the label's row, as the forms draw it; `false`: under the field. */
  counterBesideLabel?: boolean;
  multiline?: boolean;
  rows?: number;
  type?: InputType;
  /**
   * Password strength under a new password: the estimator's score, 0 (weakest) to 4, as filled
   * bars out of four, with its word ("STRONG · 4/4").
   */
  strength?: { score: number; label: string } | null;
  /**
   * Status lines under the field, before the hint or error, each with its icon: `ok` ("Available",
   * "Strong password"), `pending` ("Checking availability…"), `warn` and `tip` (the estimator's
   * warning and suggestion) and `error`.
   */
  notes?: FieldNote[];
  placeholder?: string;
  autoComplete?: string;
  inputMode?: InputHTMLAttributes<HTMLInputElement>['inputMode'];
  name?: string;
  id?: string;
  readOnly?: boolean;
  disabled?: boolean;
  required?: boolean;
  /** Hides the visible label (the search field); it stays the accessible name. */
  hideLabel?: boolean;
  icon?: string;
  testId?: string;
  /** The error line's test id; `<testId>-error` by default (`W-AUTH-02.password-error`). */
  errorTestId?: string;
  counterTestId?: string;
  inputRef?: Ref<HTMLInputElement & HTMLTextAreaElement>;
  onKeyDown?: (event: KeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => void;
  onBlur?: () => void;
  /**
   * The field drives a list of suggestions (a search with results): `role="combobox"`, the
   * list's id, whether it is shown and the id of the highlighted option.
   */
  combobox?: { controls: string; expanded: boolean; activeId?: string };
}

/**
 * C-TEXT-FIELD: single line, multi-line with a counter, password with show/hide (and a strength
 * meter), search. Error and refusal texts sit under the field and are tied to it; the error line
 * carries `<testId>-error`. `hideLabel` keeps the label only for screen readers (a search field).
 * The show-password button sits inside the bordered box beside the input, never over the text.
 */
export function TextField({
  label,
  value,
  onChange,
  hint,
  error,
  refusal,
  counterLimit,
  counterBesideLabel = true,
  alwaysCount = false,
  multiline = false,
  rows = 4,
  type = 'text',
  strength,
  notes,
  placeholder,
  autoComplete,
  inputMode,
  name,
  id,
  readOnly = false,
  disabled = false,
  required,
  hideLabel = false,
  icon,
  testId,
  errorTestId,
  counterTestId,
  inputRef,
  onKeyDown,
  onBlur,
  combobox,
}: TextFieldProps) {
  const ownId = useId();
  const fieldId = id ?? ownId;
  const messageId = `${fieldId}-message`;
  const [shown, setShown] = useState(false);
  const message = error || refusal || hint;
  const problem = Boolean(error || refusal);
  const beside = counterBesideLabel && !hideLabel;
  const showCounter =
    counterLimit !== undefined && (alwaysCount || value.length >= counterLimit * 0.8);

  const fieldClasses = cx(
    'w-full rounded-m border bg-surface-1 px-4 type-body-l text-text-primary placeholder:text-text-tertiary transition-colors duration-fast',
    'focus:outline-none focus-visible:outline-none',
    // Focused and wrong fields have a 2 px border; the ring adds the second pixel without moving the text.
    problem
      ? 'border-danger-text ring-1 ring-danger-text'
      : 'border-outline-subtle focus:border-accent-text focus:ring-1 focus:ring-accent-text',
    readOnly && 'border-dashed text-text-secondary',
    disabled && 'opacity-55',
  );
  const common = {
    id: fieldId,
    name,
    value,
    placeholder,
    readOnly,
    disabled,
    required,
    'data-testid': testId,
    'aria-invalid': problem || undefined,
    'aria-describedby': message ? messageId : undefined,
    onBlur,
    onKeyDown,
    ...(combobox && {
      role: 'combobox',
      'aria-autocomplete': 'list' as const,
      'aria-controls': combobox.controls,
      'aria-expanded': combobox.expanded,
      'aria-activedescendant': combobox.activeId,
    }),
  };

  const counter = showCounter && (
    <p data-testid={counterTestId} className="ml-auto type-mono-s text-text-tertiary normal-case">
      {value.length} / {counterLimit}
    </p>
  );
  const labelText = (
    <label
      htmlFor={fieldId}
      className={cx(
        'type-label-l',
        problem
          ? 'text-danger-text'
          : 'text-text-secondary group-focus-within/field:text-accent-text',
        hideLabel && 'sr-only',
      )}
    >
      {label}
    </label>
  );
  return (
    <div className="group/field flex min-w-0 flex-col gap-1.5">
      {beside ? (
        <div className="flex items-baseline gap-3">
          {labelText}
          {counter}
        </div>
      ) : (
        labelText
      )}
      <div className="relative flex items-center">
        {icon && (
          <Icon
            name={icon}
            size={20}
            className="pointer-events-none absolute left-3.5 text-text-secondary"
          />
        )}
        {multiline ? (
          <textarea
            {...common}
            ref={inputRef}
            rows={rows}
            maxLength={counterLimit}
            onChange={(event) => onChange(event.target.value)}
            className={cx(fieldClasses, 'resize-y py-3')}
          />
        ) : type === 'password' ? (
          // The box is the border; the input and the button share it side by side.
          <div
            className={cx(
              fieldClasses,
              'flex h-12 items-center gap-1 pr-0.5',
              !problem &&
                'focus-within:border-accent-text focus-within:ring-1 focus-within:ring-accent-text',
              icon && 'pl-11',
            )}
          >
            <input
              {...common}
              ref={inputRef}
              type={shown ? 'text' : 'password'}
              autoComplete={autoComplete}
              inputMode={inputMode}
              maxLength={counterLimit}
              onChange={(event) => onChange(event.target.value)}
              className="h-full min-w-0 flex-1 bg-transparent type-body-l text-text-primary placeholder:text-text-tertiary focus:outline-none focus-visible:outline-none"
            />
            <button
              type="button"
              aria-label={shown ? 'Hide password' : 'Show password'}
              title={shown ? 'Hide password' : 'Show password'}
              aria-pressed={shown}
              disabled={disabled}
              onClick={() => setShown((now) => !now)}
              className="grid size-11 shrink-0 place-items-center rounded-full text-text-secondary hover:bg-surface-2"
            >
              <Icon name={shown ? 'visibility_off' : 'visibility'} size={20} />
            </button>
          </div>
        ) : (
          <input
            {...common}
            ref={inputRef}
            type={type}
            autoComplete={autoComplete}
            inputMode={inputMode}
            maxLength={counterLimit}
            onChange={(event) => onChange(event.target.value)}
            className={cx(
              fieldClasses,
              'h-12',
              icon && 'pl-11',
              type === 'search' && '[&::-webkit-search-cancel-button]:hidden',
            )}
          />
        )}
      </div>
      {strength && (
        <div
          className="flex items-center gap-2"
          aria-live="polite"
          data-testid={testId ? `${testId}-strength` : undefined}
        >
          <span aria-hidden="true" className="flex flex-1 gap-1">
            {[0, 1, 2, 3].map((step) => (
              <span
                key={step}
                className={cx(
                  'h-1 flex-1 rounded-full',
                  step < strength.score
                    ? strength.score < 2
                      ? 'bg-danger-text'
                      : strength.score < 3
                        ? 'bg-warning-text'
                        : 'bg-success-text'
                    : 'bg-surface-3',
                )}
              />
            ))}
          </span>
          <span
            className={cx(
              'type-mono-s uppercase',
              strength.score < 2
                ? 'text-danger-text'
                : strength.score < 3
                  ? 'text-warning-text'
                  : 'text-success-text',
            )}
          >
            {strength.label} · {Math.min(4, Math.max(0, strength.score))}/4
          </span>
        </div>
      )}
      {notes && notes.length > 0 && (
        <ul className="flex flex-col gap-1" aria-live="polite">
          {notes.map((note) => (
            <li
              key={`${note.tone}-${note.text}`}
              data-testid={note.testId}
              className={cx('flex items-start gap-1.5 type-body-m', NOTE_COLORS[note.tone])}
            >
              <Icon
                name={NOTE_ICONS[note.tone]}
                size={16}
                className={cx(
                  'mt-0.5 shrink-0',
                  note.tone === 'pending' && 'motion-safe:animate-spin',
                )}
              />
              <span className="min-w-0 [overflow-wrap:anywhere]">{note.text}</span>
            </li>
          ))}
        </ul>
      )}
      {(message || (showCounter && !beside)) && (
        <div className="flex items-start gap-1.5">
          {message && (
            <Icon
              name={problem ? 'error' : 'info'}
              size={16}
              className={cx('mt-0.5 shrink-0', problem ? 'text-danger-text' : 'text-text-tertiary')}
            />
          )}
          {message && (
            <p
              id={messageId}
              data-testid={
                problem && (errorTestId ?? testId) ? (errorTestId ?? `${testId}-error`) : undefined
              }
              className={cx(
                'flex-1 type-body-m',
                problem ? 'text-danger-text' : 'text-text-tertiary',
              )}
            >
              {message}
            </p>
          )}
          {!beside && counter}
        </div>
      )}
    </div>
  );
}
