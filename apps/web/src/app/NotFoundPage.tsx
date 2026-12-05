import { Link } from 'react-router';

/** Shown for any address that matches no page. */
export default function NotFoundPage() {
  return (
    <section
      data-testid="W-SYSTEM-01"
      className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center"
    >
      <h1 className="text-3xl font-bold">Page not found</h1>
      <p className="text-neutral-400">This screening does not exist, or it has already ended.</p>
      <Link
        to="/"
        data-testid="W-SYSTEM-01.back-to-lobby"
        className="underline underline-offset-4 hover:text-neutral-300"
      >
        Back to the lobby
      </Link>
    </section>
  );
}
