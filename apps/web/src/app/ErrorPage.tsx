import { Link, useRouteError } from 'react-router';

/**
 * Shown when a page throws while rendering or loading. The error itself is logged by React and
 * is never shown to the user, because it may contain internal details.
 */
export default function ErrorPage() {
  useRouteError();
  return (
    <section
      role="alert"
      className="flex min-h-[50vh] flex-1 flex-col items-center justify-center gap-4 px-4 py-16 text-center"
    >
      <h1 className="text-3xl font-bold">Something went wrong</h1>
      <p className="text-neutral-400">Please try again. If it keeps happening, tell us.</p>
      <Link to="/" className="underline underline-offset-4 hover:text-neutral-300">
        Back to the lobby
      </Link>
    </section>
  );
}
