/** Tailwind classes shared by the chat screens, until the design tokens are generated. */
const button =
  'inline-flex items-center justify-center rounded px-3 py-1.5 text-sm disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-rose-400';

export const buttonStyles = {
  primary: `${button} bg-rose-600 font-semibold text-white hover:bg-rose-500`,
  secondary: `${button} border border-neutral-600 hover:bg-neutral-800`,
  danger: `${button} bg-red-700 font-semibold text-white hover:bg-red-600`,
  quiet: `${button} text-neutral-300 hover:bg-neutral-800`,
};

export const fieldStyle =
  'w-full rounded border border-neutral-700 bg-neutral-950 px-2 py-1.5 text-neutral-100 focus-visible:outline-2 focus-visible:outline-rose-400';
