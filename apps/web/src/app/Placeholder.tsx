import { Logo } from '../design/index.ts';
import { SCREEN_NAMES } from './screens.ts';

/**
 * The stand-in of a screen that its area has not rebuilt yet: its frozen ID (as its test id)
 * and its name. Area builders replace `<Placeholder id="W-…" />` in their `routes.tsx` with the
 * screen. `fullScreen` is for screens drawn without the shell (Log in, Create account).
 */
export default function Placeholder({
  id,
  fullScreen = false,
}: {
  id: string;
  fullScreen?: boolean;
}) {
  const body = (
    <section
      data-testid={id}
      className="flex flex-1 flex-col items-start justify-center gap-3 py-12"
    >
      <p className="type-mono-s text-accent-text">{id}</p>
      <h1 className="type-display-l text-text-primary">{SCREEN_NAMES[id] ?? id}</h1>
      <p className="max-w-120 type-body-l text-text-secondary">
        This screen is being rebuilt from the design.
      </p>
    </section>
  );
  if (!fullScreen) return body;
  return (
    <main
      id="content"
      tabIndex={-1}
      data-testid="W-SYSTEM-05.content"
      className="mx-auto flex min-h-dvh w-full max-w-120 flex-col px-6 py-8 focus:outline-none"
    >
      <Logo />
      {body}
    </main>
  );
}
