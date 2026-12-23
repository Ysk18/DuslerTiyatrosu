import { type FormEvent, type KeyboardEvent, type ReactNode, type RefObject, useId } from 'react';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

const LIMIT = 2000;

/**
 * C-COMPOSER: the message input of a room or a conversation (W-CHAT-07, W-CHAT-06). Enter
 * sends, Shift+Enter starts a new line, ↑ in the empty field asks for the last message
 * (`onArrowUp`); typing stops at 2,000 and the counter shows from `counterFrom`. The eye
 * (`onSpoiler`, pressed with `spoilerOn`) tags the message as a spoiler; `spoiler` is the row
 * above the field while it is tagged (the chip, Choose the film, the explanation). A `refusal`
 * stays above it as an alert with the text kept; `rateLimitedUntil` turns Send into "Try again
 * in m:ss"; `disabledReason` replaces it all (removed, blocked). `hint` is the keyboard line
 * under it from 1024 px.
 *
 * Test ids: `testId` on the root, `fieldTestId` on the text area, `sendTestId` on Send,
 * `spoilerTestId` on the eye.
 */
export function Composer({
  value,
  onChange,
  onSend,
  placeholder = 'Message',
  onSpoiler,
  spoilerOn = false,
  spoilerLabel,
  spoiler,
  refusal,
  hint,
  counterFrom = 1800,
  inputRef,
  onArrowUp,
  disabledReason,
  sending = false,
  rateLimitedUntil,
  testId,
  fieldTestId,
  sendTestId,
  spoilerTestId,
}: {
  value: string;
  onChange: (value: string) => void;
  onSend: () => void;
  placeholder?: string;
  onSpoiler?: () => void;
  spoilerOn?: boolean;
  /** The eye's name; "Mark as spoiler" by default. */
  spoilerLabel?: string;
  spoiler?: ReactNode;
  refusal?: string | null;
  hint?: string | null;
  counterFrom?: number;
  inputRef?: RefObject<HTMLTextAreaElement | null>;
  onArrowUp?: () => void;
  disabledReason?: string | null;
  sending?: boolean;
  rateLimitedUntil?: number | null;
  testId?: string;
  fieldTestId?: string;
  sendTestId?: string;
  spoilerTestId?: string;
}) {
  const hintId = useId();
  const counterId = useId();
  const near = value.length >= counterFrom;
  const empty = value.trim() === '';

  if (disabledReason) {
    return (
      <p
        data-testid={testId}
        className="flex min-h-14 items-center justify-center rounded-l bg-surface-1 px-4 text-center type-body-m text-text-secondary"
      >
        {disabledReason}
      </p>
    );
  }

  function submit(event?: FormEvent) {
    event?.preventDefault();
    if (!empty && !sending) onSend();
  }
  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      submit();
    } else if (event.key === 'ArrowUp' && value === '' && onArrowUp) {
      event.preventDefault();
      onArrowUp();
    }
  }

  const describedBy = [hint ? hintId : null, near ? counterId : null].filter(Boolean).join(' ');

  return (
    <div data-testid={testId} className="flex flex-col gap-2">
      {refusal && (
        <p
          role="alert"
          className="flex items-start gap-2 rounded-m border border-danger-text/40 bg-danger-container px-3 py-2 type-body-m text-text-primary"
        >
          <Icon name="error" size={20} className="mt-px shrink-0 text-danger-text" />
          <span>{refusal}</span>
        </p>
      )}
      {spoiler && <div className="flex flex-wrap items-center gap-3">{spoiler}</div>}
      <form
        onSubmit={submit}
        className={cx(
          'flex items-end gap-1.5 rounded-ticket border bg-surface-1 p-1.5',
          refusal
            ? 'border-danger-text ring-1 ring-danger-text'
            : 'border-outline-subtle focus-within:border-accent-text focus-within:ring-1 focus-within:ring-accent-text',
        )}
      >
        {onSpoiler && (
          <Button
            variant="ghost"
            size="s"
            icon="visibility_off"
            label={spoilerLabel ?? 'Mark as spoiler'}
            aria-pressed={spoilerOn}
            square
            testId={spoilerTestId}
            onClick={onSpoiler}
            className={cx('shrink-0', spoilerOn && 'bg-spoiler-veil text-spoiler-text')}
          />
        )}
        <textarea
          ref={inputRef}
          data-testid={fieldTestId}
          aria-label={placeholder}
          aria-describedby={describedBy || undefined}
          value={value}
          maxLength={LIMIT}
          rows={1}
          placeholder={placeholder}
          onChange={(event) => onChange(event.target.value)}
          onKeyDown={onKeyDown}
          className="max-h-40 min-h-11 tablet:min-h-15 min-w-0 flex-1 resize-none bg-transparent px-2 py-2.5 tablet:py-1.5 type-body-l text-text-primary [field-sizing:content] placeholder:text-text-tertiary focus:outline-none"
        />
        {near && (
          <span
            id={counterId}
            className={cx(
              'shrink-0 self-center type-mono-s normal-case',
              value.length >= LIMIT ? 'text-danger-text' : 'text-warning-text',
            )}
          >
            {value.length.toLocaleString('en')} / {LIMIT.toLocaleString('en')}
          </span>
        )}
        <Button
          type="submit"
          variant={empty ? 'secondary' : 'primary'}
          size="s"
          icon="send"
          iconFilled
          square
          label="Send"
          testId={sendTestId}
          loading={sending}
          rateLimitedUntil={rateLimitedUntil}
          aria-disabled={empty || undefined}
          // Nothing to send yet: a quiet solid square, not a dimmed one (W-CHAT-07).
          className={cx(
            'shrink-0',
            empty && 'border-transparent bg-outline-subtle! opacity-100! hover:bg-outline-subtle!',
          )}
        />
      </form>
      {hint && (
        <p
          id={hintId}
          className="hidden type-mono-s text-text-tertiary uppercase laptop-compact:block"
        >
          {hint}
        </p>
      )}
    </div>
  );
}
