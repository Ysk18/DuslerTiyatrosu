import type { Schemas } from '@solaris/api-types';
import { Icon } from './Icon.tsx';
import { tickTooltip } from './labels.ts';

type AccountType = Schemas['AccountType'];

/**
 * C-BLUE-TICK: the verified mark, a rosette with a check (a distinct shape, not only a colour),
 * read as "Verified"; the tooltip says what it means, with the account type when it is known
 * (BG-SOC-01). 14–30 px by context.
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
  return (
    <span
      role="img"
      aria-label="Verified"
      title={tooltip}
      className="inline-grid shrink-0 place-items-center align-[-0.15em] text-verified-tick"
    >
      <Icon name="verified" filled size={size} />
    </span>
  );
}
