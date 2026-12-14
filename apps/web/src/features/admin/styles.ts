/** Tailwind classes shared by the admin dialogs. */
export const reasonStyle =
  'min-h-16 w-full rounded-lg border border-neutral-600 bg-neutral-950 px-3 py-2 text-sm placeholder:text-neutral-400 focus:border-rose-400 focus:outline-none aria-invalid:border-2 aria-invalid:border-orange-400';

const button =
  'inline-flex h-11 items-center justify-center gap-2 rounded-lg px-4 text-sm font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-rose-400 disabled:cursor-not-allowed';

export const dialogButtons = {
  cancel: `${button} border border-neutral-700 bg-neutral-800 hover:bg-neutral-700`,
  primary: `${button} bg-rose-700 text-white hover:bg-rose-600 disabled:bg-neutral-800 disabled:text-neutral-400`,
  danger: `${button} bg-red-800 text-white hover:bg-red-700 disabled:opacity-60`,
};
