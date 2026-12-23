import { useLayoutEffect, useRef } from 'react';
import { Button, ButtonLink } from './Button.tsx';
import { cx } from './cx.ts';

export type Relation = 'none' | 'sent' | 'received' | 'matched';

/**
 * C-RELATION-BUTTON: the match relation with a user. none → Send request; sent → Request sent
 * (dashed) with Withdraw; received → Accept and Decline; matched → Message. Sizes L (profile
 * header), M (rows, cards), S (member lists: icon-only, named). Every name includes the user:
 * "Accept match request from deniz". Test ids `C-RELATION-BUTTON.send|withdraw|accept|decline|
 * message|error`. `look="outline"` draws Send request and Message outlined (the twin cards of
 * W-TWINS-02); Accept stays filled. Size S is quiet (W-TWINS-01 member list): outlined squares,
 * and a sent request one dashed square with the "sent" glyph that withdraws. `stretch` fills the
 * width given to it (an action row of equal halves).
 */
export function RelationButton({
  relation,
  username,
  size = 'm',
  busy = false,
  error,
  rateLimitedUntil,
  messageTo,
  onMessage,
  onSend,
  onWithdraw,
  onAccept,
  onDecline,
  look = 'filled',
  stretch = false,
}: {
  relation: Relation;
  username: string;
  size?: 'l' | 'm' | 's';
  busy?: boolean;
  error?: string | null;
  rateLimitedUntil?: number | null;
  /** Where Message opens (the private conversation). */
  messageTo?: string;
  /** Message as a button, when the conversation must be opened before its address is known. */
  onMessage?: () => void;
  onSend?: () => void;
  onWithdraw?: () => void;
  onAccept?: () => void;
  onDecline?: () => void;
  look?: 'filled' | 'outline';
  stretch?: boolean;
}) {
  const box = useRef<HTMLSpanElement>(null);
  const pressed = useRef(false);
  // The pressed button is replaced by the next state's: the keyboard goes on from there, unless
  // the user has moved on meanwhile (WDI-019).
  useLayoutEffect(() => {
    if (!pressed.current) return;
    pressed.current = false;
    if (document.activeElement && document.activeElement !== document.body) return;
    box.current?.querySelector<HTMLElement>('button, a')?.focus();
  }, [relation]);

  const iconOnly = size === 's';
  const buttonSize = size === 'l' ? 'm' : 's';
  const common = { size: buttonSize, loading: busy, rateLimitedUntil } as const;
  const text = (visible: string) => (iconOnly ? undefined : visible);
  const quiet = look === 'outline' || iconOnly ? 'outline' : 'secondary';
  // Size S: square 44 px buttons (W-TWINS-01 "Member list · 40 visual, 48 target").
  const wide = stretch && 'w-full';

  let content;
  if (relation === 'none') {
    content = (
      <Button
        {...common}
        variant={look === 'outline' || iconOnly ? 'outline' : 'primary'}
        icon="person_add"
        square={iconOnly}
        className={cx(wide)}
        testId="C-RELATION-BUTTON.send"
        label={`Send match request to ${username}`}
        // The visible words come first, for voice control (WCAG 2.5.3, WPR-040).
        aria-label={iconOnly ? undefined : `Send request to ${username}`}
        loadingLabel="Sending"
        onClick={onSend}
      >
        {text('Send request')}
      </Button>
    );
  } else if (relation === 'sent' && iconOnly) {
    content = (
      <Button
        {...common}
        variant="ghost"
        icon="schedule_send"
        testId="C-RELATION-BUTTON.withdraw"
        label={`Request sent to ${username}. Withdraw`}
        loadingLabel="Withdrawing"
        onClick={onWithdraw}
        square
        className="border border-dashed border-outline-strong bg-surface-1 text-text-secondary"
      />
    );
  } else if (relation === 'sent') {
    content = (
      <span className={cx('inline-flex items-center gap-2', wide)}>
        <span className="inline-flex h-10 items-center gap-1.5 rounded-m border border-dashed border-outline-strong px-3 type-label-l text-text-secondary">
          Request sent
        </span>
        <Button
          {...common}
          variant="ghost"
          testId="C-RELATION-BUTTON.withdraw"
          label={`Withdraw match request to ${username}`}
          aria-label={`Withdraw match request to ${username}`}
          loadingLabel="Withdrawing"
          onClick={onWithdraw}
        >
          {text('Withdraw')}
        </Button>
      </span>
    );
  } else if (relation === 'received') {
    content = (
      <span className={cx('inline-flex items-center gap-2', stretch && 'w-full [&>*]:flex-1')}>
        <Button
          {...common}
          variant="primary"
          icon="check"
          testId="C-RELATION-BUTTON.accept"
          label={`Accept match request from ${username}`}
          aria-label={iconOnly ? undefined : `Accept match request from ${username}`}
          onClick={onAccept}
        >
          {text('Accept')}
        </Button>
        <Button
          {...common}
          loading={false}
          variant="secondary"
          icon="close"
          testId="C-RELATION-BUTTON.decline"
          label={`Decline match request from ${username}`}
          aria-label={iconOnly ? undefined : `Decline match request from ${username}`}
          onClick={onDecline}
        >
          {text('Decline')}
        </Button>
      </span>
    );
  } else {
    content = messageTo ? (
      <ButtonLink
        to={messageTo}
        size={buttonSize}
        variant={quiet}
        icon="chat_bubble"
        testId="C-RELATION-BUTTON.message"
        aria-label={`Message ${username}`}
        title={iconOnly ? `Message ${username}` : undefined}
        className={cx(iconOnly && 'w-11 rounded-m px-0', wide)}
      >
        {text('Message')}
      </ButtonLink>
    ) : onMessage ? (
      <Button
        {...common}
        variant={quiet}
        icon="chat_bubble"
        testId="C-RELATION-BUTTON.message"
        label={`Message ${username}`}
        aria-label={iconOnly ? undefined : `Message ${username}`}
        square={iconOnly}
        className={cx(wide)}
        loadingLabel="Opening"
        onClick={onMessage}
      >
        {text('Message')}
      </Button>
    ) : null;
  }

  return (
    <span
      ref={box}
      onClickCapture={() => {
        pressed.current = true;
      }}
      className={cx('inline-flex flex-col gap-1', stretch ? 'w-full items-stretch' : 'items-start')}
    >
      {content}
      {error && (
        <span
          role="alert"
          data-testid="C-RELATION-BUTTON.error"
          className="type-body-m text-danger-text"
        >
          {error}
        </span>
      )}
    </span>
  );
}
