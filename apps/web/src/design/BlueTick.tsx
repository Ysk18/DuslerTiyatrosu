import type { Schemas } from '@solaris/api-types';
import { useCallback, useId, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from './Icon.tsx';
import { tickTooltip } from './labels.ts';

type AccountType = Schemas['AccountType'];

/**
 * C-BLUE-TICK: the verified mark, a rosette with a check (a distinct shape, not only a colour),
 * read as "Verified"; the tooltip says what it means, with the account type when it is known
 * (BG-SOC-01). 14–30 px by context.
 *
 * On its own it explains itself on hover, keyboard focus and tap (W-VERIFIED-04). Inside a link
 * or a button (a user chip, a notification) it can't be a second stop of its own: there the
 * browser's tooltip stays, and the cinema it leads to has the tick that explains itself.
 */
export function BlueTick({
  size = 16,
  accountType,
  tooltip = tickTooltip(accountType),
}: {
  size?: number;
  accountType?: AccountType | null;
  tooltip?: string;
}) {
  const tipId = useId();
  const [node, setNode] = useState<HTMLSpanElement | null>(null);
  const [at, setAt] = useState<{ left: number; top: number } | null>(null);
  const place = useCallback((tick: HTMLSpanElement | null) => setNode(tick), []);
  const alone = node !== null && node.closest('a, button, [role="menuitem"]') === null;

  function show() {
    if (!node) return;
    const box = node.getBoundingClientRect();
    // Kept on the screen at the right edge; 20rem is the tooltip's widest.
    const left = Math.max(8, Math.min(box.left - 8, window.innerWidth - 336));
    setAt({ left, top: box.bottom + 8 });
  }
  const hide = () => setAt(null);
  const stop = tooltip.indexOf('. ') + 1;

  return (
    <span
      ref={place}
      role="img"
      aria-label="Verified"
      aria-describedby={at ? tipId : undefined}
      // Dropped while its own tooltip is open, so there are never two.
      title={at ? undefined : tooltip}
      tabIndex={alone ? 0 : undefined}
      onMouseEnter={alone ? show : undefined}
      onMouseLeave={hide}
      onFocus={alone ? show : undefined}
      onBlur={hide}
      onClick={alone ? show : undefined}
      onKeyDown={(event) => {
        if (event.key === 'Escape' && at) {
          event.stopPropagation();
          hide();
        }
      }}
      className="inline-grid shrink-0 place-items-center rounded-full align-[-0.15em] text-verified-tick"
    >
      <Icon name="verified" filled size={size} />
      {at &&
        createPortal(
          <span
            role="tooltip"
            id={tipId}
            style={at}
            className="pointer-events-none fixed z-60 w-max max-w-80 rounded-m bg-text-primary px-3 py-2.5 type-body-m text-surface-0 shadow-2"
          >
            <strong className="font-bold">{tooltip.slice(0, stop)}</strong>
            {tooltip.slice(stop)}
          </span>,
          document.body,
        )}
    </span>
  );
}
