import { useNavigate } from 'react-router';

/** Shared states of the catalogue pages, with the texts of the design hand-off (`design/copy.md`). */

export function Loading() {
  return (
    <p role="status" className="py-16 text-center text-secondary">
      Loading…
    </p>
  );
}

/** W-SYSTEM-01: an unknown film or person, or an address that is not one (UC-05.1 E2). */
export function NothingHere() {
  const navigate = useNavigate();
  return (
    <section
      data-testid="W-SYSTEM-01"
      className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center"
    >
      <h1 className="text-3xl font-bold">Nothing here</h1>
      <p className="text-neutral-400">This page doesn't exist, or it's no longer available.</p>
      <button
        type="button"
        onClick={() => navigate(-1)}
        className="underline underline-offset-4 hover:text-neutral-300"
      >
        Go back
      </button>
    </section>
  );
}

/** W-SYSTEM-02: the page could not be loaded. */
export function LoadFailed({ retry }: { retry: () => void }) {
  return (
    <section className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center">
      <h1 className="text-2xl font-bold">Couldn't load this.</h1>
      <p className="text-neutral-400">Check your connection and try again.</p>
      <button
        type="button"
        onClick={retry}
        className="rounded-md bg-rose-700 px-4 py-2 font-semibold hover:bg-rose-600"
      >
        Try again
      </button>
    </section>
  );
}

/** Required by TMDB's terms on every page with its data (NFR-28); `<screenId>.attribution`. */
export function TmdbAttribution({ screenId }: { screenId: string }) {
  return (
    <footer
      data-testid={`${screenId}.attribution`}
      className="border-t border-surface-2 pt-5 text-xs leading-[17px] text-tertiary"
    >
      This product uses the TMDB API but is not endorsed or certified by TMDB.
    </footer>
  );
}
