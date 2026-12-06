import { useId } from 'react';

const base =
  'flex h-11 w-full items-center gap-2 rounded-lg px-3 text-sm font-semibold focus-visible:outline-2 focus-visible:outline-rose-400';
const STYLES = {
  secondary: `${base} border border-neutral-700 bg-neutral-800 hover:bg-neutral-700`,
  danger: `${base} border-[1.5px] border-orange-400 text-orange-300 hover:bg-orange-950`,
  disabled: `${base} cursor-not-allowed border border-dashed border-neutral-700 text-neutral-400`,
};

/**
 * A staff action on the user page. When it is not allowed, it stays visible and focusable with
 * the reason as text under it (`aria-describedby`), so nobody wonders where it went.
 */
export default function ActionButton({
  label,
  variant,
  why,
  onClick,
  testId,
}: {
  label: string;
  variant: 'secondary' | 'danger';
  why?: string;
  onClick: () => void;
  testId: string;
}) {
  const whyId = useId();
  return (
    <div className="flex flex-col gap-1">
      <button
        type="button"
        data-testid={testId}
        aria-disabled={why ? 'true' : undefined}
        aria-describedby={why ? whyId : undefined}
        onClick={() => {
          if (!why) onClick();
        }}
        className={why ? STYLES.disabled : STYLES[variant]}
      >
        {label}
      </button>
      {why && (
        <span id={whyId} className="text-xs text-neutral-300">
          {why}
        </span>
      )}
    </div>
  );
}
