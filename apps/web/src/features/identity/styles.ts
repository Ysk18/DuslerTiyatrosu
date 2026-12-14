/** Tailwind classes shared by the identity screens, until the design tokens are generated. */
const button =
  'inline-flex items-center justify-center gap-2 rounded-xl px-4 font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-rose-400 aria-disabled:cursor-not-allowed disabled:cursor-not-allowed';

export const buttonStyles = {
  /** One per screen: the main action (accent fill). */
  primary: `${button} h-12 bg-rose-700 text-white hover:bg-rose-600 disabled:bg-neutral-800 disabled:text-neutral-400 aria-disabled:bg-neutral-800 aria-disabled:text-neutral-400`,
  secondary: `${button} h-12 border border-neutral-700 bg-neutral-900 hover:bg-neutral-800`,
  /** Outlined danger: the button that opens a destructive confirmation. */
  danger: `${button} h-10 border border-orange-400 text-orange-300 hover:bg-orange-950 aria-disabled:border-neutral-800 aria-disabled:text-neutral-500`,
  /** Filled danger: only the confirm button inside a destructive confirmation. */
  dangerConfirm: `${button} h-10 bg-red-700 text-white hover:bg-red-600 disabled:opacity-60`,
  small: `${button} h-10 border border-neutral-700 hover:bg-neutral-800`,
};

export const linkStyle =
  'font-semibold text-rose-300 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-rose-400';

export const fieldStyle =
  'h-12 w-full rounded-xl border border-neutral-600 bg-neutral-900 px-3 text-neutral-100 placeholder:text-neutral-500 focus:border-rose-400 focus:outline-none focus:ring-2 focus:ring-rose-400/30 aria-invalid:border-orange-400';
