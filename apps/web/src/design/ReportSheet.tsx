import { type FormEvent, type ReactNode, type RefObject, useId } from 'react';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { Dialog } from './Dialog.tsx';
import { TextField } from './TextField.tsx';

export const REPORT_COMMENT_LIMIT = 500;

/**
 * C-REPORT-SHEET (look only): the report form, a dialog on the web and a sheet on phones. The
 * context line, a quoted message, six reasons (a radiogroup of radio rows, two columns from 768 px), an optional comment of up to
 * 500 characters with its counter, the error, Cancel and Send report. `src/safety/ReportDialog`
 * sends it and shows the thanks. Test ids `<testId>.reason-<value>`, `.comment`, `.count`,
 * `.send`, `.cancel`.
 */
export function ReportSheet({
  title,
  context,
  quote,
  reasons,
  reason,
  onReason,
  comment,
  onComment,
  error,
  errorDetail,
  missingReason = false,
  gone = false,
  sending = false,
  rateLimitedUntil,
  onSubmit,
  onCancel,
  cancelRef,
  returnFocusTo,
  testId = 'W-SAFETY-03',
}: {
  title: string;
  context?: string;
  quote?: { text: string; author: string };
  reasons: [value: string, label: string][];
  reason: string | null;
  onReason: (value: string) => void;
  comment: string;
  onComment: (value: string) => void;
  error?: string | null;
  errorDetail?: ReactNode;
  /** Send was pressed without a reason: the group is invalid and says so. */
  missingReason?: boolean;
  /** The target is gone: no Send any more. */
  gone?: boolean;
  sending?: boolean;
  rateLimitedUntil?: number | null;
  onSubmit: () => void;
  onCancel: () => void;
  cancelRef?: RefObject<HTMLButtonElement | null>;
  returnFocusTo?: HTMLElement | null;
  testId?: string;
}) {
  const errorId = useId();
  const formId = useId();

  function submit(event: FormEvent) {
    event.preventDefault();
    onSubmit();
  }

  return (
    <Dialog
      testId={testId}
      title={title}
      onClose={onCancel}
      returnFocusTo={returnFocusTo}
      description={context}
      size="l"
      actions={
        <>
          <Button
            ref={cancelRef}
            variant="secondary"
            testId={`${testId}.cancel`}
            onClick={onCancel}
          >
            Cancel
          </Button>
          {!gone && (
            <Button
              type="submit"
              form={formId}
              variant="primary"
              testId={`${testId}.send`}
              loading={sending}
              loadingLabel="Sending"
              rateLimitedUntil={rateLimitedUntil}
              aria-disabled={reason === null || undefined}
            >
              Send report
            </Button>
          )}
        </>
      }
    >
      {quote && (
        // Above the title (W-SAFETY-03.report-message): who wrote it, then the text.
        <figure className="-order-1 mr-10 rounded-m bg-surface-2 px-3.5 py-2.5 type-body-m">
          <figcaption className="type-label-m text-text-secondary">{quote.author}</figcaption>
          <blockquote className="mt-0.5 [overflow-wrap:anywhere]">{quote.text}</blockquote>
        </figure>
      )}
      <form id={formId} onSubmit={submit} noValidate className="flex flex-col gap-3">
        <div
          role="radiogroup"
          aria-label="Reason"
          aria-invalid={missingReason || undefined}
          aria-describedby={missingReason ? errorId : undefined}
          className="grid grid-cols-1 gap-1 tablet:grid-cols-2"
        >
          {reasons.map(([value, label]) => (
            <ReasonRow
              key={value}
              name={`${formId}-reason`}
              value={value}
              label={label}
              checked={reason === value}
              onChange={() => onReason(value)}
              testId={`${testId}.reason-${value.replace('_', '-')}`}
            />
          ))}
        </div>
        <TextField
          label="Comment (optional)"
          multiline
          rows={3}
          value={comment}
          onChange={onComment}
          counterLimit={REPORT_COMMENT_LIMIT}
          alwaysCount
          counterBesideLabel={false}
          placeholder="What happened? Moderators read this."
          testId={`${testId}.comment`}
          counterTestId={`${testId}.count`}
        />
        {error && (
          <div role="alert" className="flex flex-col gap-1 type-body-m">
            <p id={errorId} className="text-danger-text">
              {error}
            </p>
            {errorDetail && <p className="text-text-secondary">{errorDetail}</p>}
          </div>
        )}
      </form>
    </Dialog>
  );
}

/** One reason: a radio row, on accent.container when chosen (the dot says so too). */
function ReasonRow({
  name,
  value,
  label,
  checked,
  onChange,
  testId,
}: {
  name: string;
  value: string;
  label: string;
  checked: boolean;
  onChange: () => void;
  testId?: string;
}) {
  return (
    // The test id is on the visible row: the radio is visually hidden, so a browser driver
    // (the acceptance suite) taps the label, as a user does.
    <label
      data-testid={testId}
      className={cx(
        'flex min-h-11 cursor-pointer items-center gap-3 rounded-s px-2 type-body-l transition-colors duration-fast has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent-text',
        checked ? 'bg-accent-container text-text-primary' : 'text-text-primary hover:bg-surface-2',
      )}
    >
      <input
        type="radio"
        name={name}
        value={value}
        checked={checked}
        onChange={onChange}
        className="sr-only"
      />
      <span
        aria-hidden="true"
        className={cx(
          'grid size-5 shrink-0 place-items-center rounded-full border-2',
          checked ? 'border-accent-text' : 'border-outline-strong',
        )}
      >
        {checked && <span className="size-2.5 rounded-full bg-accent-text" />}
      </span>
      {label}
    </label>
  );
}
