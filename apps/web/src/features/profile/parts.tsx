import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import type { Schemas } from '@solaris/api-types';
import { useCurrentUser } from '../../api/session.ts';
import Icon from '../../design/Icon.tsx';
import { linkClass } from '../../design/styles.ts';
import { posterUrl, type FilmCard, type Loaded, type ToastMessage } from './data.ts';

/** A film poster (`C-POSTER`): the image, or the title on a frame when there is none. */
export function Poster({ film, className = '' }: { film: FilmCard; className?: string }) {
  const url = posterUrl(film.poster_path);
  const frame = `aspect-[2/3] w-full rounded-md border border-neutral-800 bg-neutral-900 ${className}`;
  return url ? (
    <img src={url} alt={film.title} loading="lazy" className={`${frame} object-cover`} />
  ) : (
    <div
      role="img"
      aria-label={film.title}
      className={`${frame} flex items-center justify-center overflow-hidden p-1 text-center text-xs [overflow-wrap:anywhere] text-neutral-300 sm:p-2`}
    >
      {film.title}
    </div>
  );
}

/**
 * Opens the page of `film` (W-FILM-01) from its poster, caption or title (`C-POSTER-CARD`).
 * `decorative` hides the link from keyboards and screen readers: for a poster beside a title that
 * is a link itself.
 */
export function FilmLink({
  film,
  decorative = false,
  children,
}: {
  film: FilmCard;
  decorative?: boolean;
  children: ReactNode;
}) {
  return (
    <Link
      to={`/film/${film.id}`}
      {...(decorative ? { 'aria-hidden': true, tabIndex: -1 } : {})}
      className="block rounded-md hover:underline hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-rose-400"
    >
      {children}
    </Link>
  );
}

/** The title and year under a poster. */
export function FilmCaption({ film }: { film: FilmCard }) {
  return (
    <p className="mt-1 truncate text-sm" title={film.title}>
      <span aria-hidden="true">{film.title}</span>
      {film.release_year != null && (
        <span className="text-neutral-400"> · {film.release_year}</span>
      )}
    </p>
  );
}

/** A rating in stars (0.5–5), read by screen readers as "4.5 stars". */
export function Stars({ rating }: { rating: number }) {
  return (
    <span
      role="img"
      aria-label={`${rating} stars`}
      className="font-mono text-xs font-semibold text-accent-text"
    >
      {'★'.repeat(Math.floor(rating))}
      {rating % 1 !== 0 && '½'}
    </span>
  );
}

/**
 * A review (FR-08.3), cut to four lines until "Read more". A spoiler review stays hidden behind a
 * veil until the reader chooses to show it. `testId` marks the text once it is shown.
 */
export function ReviewText({
  review,
  testId,
}: {
  review: Pick<Schemas['ReviewDto'], 'text' | 'spoiler'>;
  testId?: string;
}) {
  const [shown, setShown] = useState(!review.spoiler);
  const [open, setOpen] = useState(false);
  const [cut, setCut] = useState(false);
  const text = useRef<HTMLParagraphElement>(null);
  useEffect(() => {
    const box = text.current;
    if (box && !open) setCut(box.scrollHeight > box.clientHeight + 1);
  }, [shown, open, review.text]);
  if (!shown) {
    return (
      <button
        type="button"
        aria-label="Contains spoilers · show"
        onClick={() => setShown(true)}
        className="flex h-16 w-full cursor-pointer items-center justify-center gap-2 rounded-[10px] bg-[repeating-linear-gradient(135deg,var(--color-spoiler-veil)_0_2px,#241b36_2px_9px)] text-sm font-semibold text-spoiler-text focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
      >
        <Icon name="visibility_off" className="size-5" />
        <span>Contains spoilers</span>
        <span>· show</span>
      </button>
    );
  }
  return (
    <div>
      <p
        ref={text}
        data-testid={testId}
        className={`max-w-[720px] text-[15px] leading-[22px] whitespace-pre-line ${open ? '' : 'line-clamp-4'}`}
      >
        {review.text}
      </p>
      {cut && (
        <button
          type="button"
          aria-expanded={open}
          onClick={() => setOpen((value) => !value)}
          className={`${linkClass} h-8 cursor-pointer text-sm`}
        >
          {open ? 'Show less' : 'Read more'}
        </button>
      )}
    </div>
  );
}

/** A grid of posters that adapts from 360 px phones to desktop. */
export function PosterGrid({ children }: { children: ReactNode }) {
  return <ul className="grid grid-cols-3 gap-3 sm:grid-cols-4 md:grid-cols-6">{children}</ul>;
}

export function EmptyState({
  title,
  text,
  testId,
}: {
  title: string;
  text?: string;
  testId?: string;
}) {
  return (
    <div data-testid={testId} className="py-10 text-center">
      <p className="font-semibold">{title}</p>
      {text && <p className="mt-1 text-sm text-neutral-400">{text}</p>}
    </div>
  );
}

/**
 * The common states of a read: loading, private or missing, failed (with Try again), or the
 * content. `hiddenTestId` marks the private-or-missing text.
 */
export function LoadState<T>({
  loaded,
  hiddenText,
  hiddenTestId,
  retry,
  children,
}: {
  loaded: Loaded<T>;
  hiddenText: string;
  hiddenTestId?: string;
  retry: () => void;
  children: (data: T) => ReactNode;
}) {
  switch (loaded.status) {
    case 'loading':
      return (
        <p role="status" className="py-10 text-center text-neutral-400">
          Loading…
        </p>
      );
    case 'hidden':
      return <EmptyState title={hiddenText} testId={hiddenTestId} />;
    case 'failed':
      return (
        <div className="py-10 text-center">
          <p>Couldn&apos;t load this. Check your connection.</p>
          <button
            type="button"
            onClick={retry}
            className="mt-2 rounded border border-neutral-600 px-3 py-1 hover:bg-neutral-800"
          >
            Try again
          </button>
        </div>
      );
    case 'ready':
      return <>{children(loaded.data)}</>;
  }
}

export function LoadMore({ onClick, busy }: { onClick: () => void; busy: boolean }) {
  return (
    <div className="py-6 text-center">
      <button
        type="button"
        onClick={onClick}
        disabled={busy}
        className="rounded border border-neutral-600 px-4 py-1.5 hover:bg-neutral-800 disabled:opacity-50"
      >
        {busy ? 'Loading…' : 'Load more'}
      </button>
    </div>
  );
}

/**
 * A modal dialog (`C-DIALOG`): a sheet on phones, centred on wider screens. Escape or the
 * backdrop closes it; focus moves into it when it opens and back when it closes. `testId` is the
 * dialog's design ID.
 */
export function Dialog({
  title,
  testId,
  onClose,
  children,
}: {
  title: string;
  testId?: string;
  onClose: () => void;
  children: ReactNode;
}) {
  const titleId = useId();
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    const first = box.current?.querySelector<HTMLElement>(
      'input, textarea, select, button:not([data-close])',
    );
    first?.focus();
    return () => previous?.focus();
  }, []);
  return (
    <div
      className="fixed inset-0 z-50 flex items-end justify-center bg-black/70 sm:items-center sm:p-4"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div
        ref={box}
        role="dialog"
        data-testid={testId}
        aria-modal="true"
        aria-labelledby={titleId}
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        className="max-h-[90vh] w-full max-w-lg overflow-y-auto rounded-t-xl border border-neutral-800 bg-neutral-900 p-5 sm:rounded-xl"
      >
        <h2 id={titleId} className="mb-4 text-lg font-semibold">
          {title}
        </h2>
        {children}
      </div>
    </div>
  );
}

/** A failure inside a dialog, read out at once. */
export function ErrorLine({ text, testId }: { text: string | null; testId?: string }) {
  return text ? (
    <p
      role="alert"
      data-testid={testId}
      className="rounded bg-red-950 px-3 py-2 text-sm text-red-200"
    >
      {text}
    </p>
  ) : null;
}

/**
 * The blue tick of a verified account (FR-03.4), right after the @username. The colour is the design
 * token `verified.tick` (8.0:1 on the page background).
 */
export function VerifiedTick({ testId }: { testId: string }) {
  return (
    <svg
      role="img"
      aria-label="Verified account"
      data-testid={testId}
      viewBox="0 0 24 24"
      className="ml-1 inline-block size-4 shrink-0 align-[-0.2em] text-[#5AA9FF]"
    >
      <title>Verified account</title>
      <circle cx="12" cy="12" r="11" fill="currentColor" />
      <path
        d="m7 12.5 3.2 3.2L17 9"
        fill="none"
        stroke="#0D0A0A"
        strokeWidth="2.4"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** Shows the current toast, read out politely by screen readers. */
export function Toast({ toast }: { toast: ToastMessage | null }) {
  const member = useCurrentUser() !== null;
  if (!toast) return null;
  return (
    <p
      role="status"
      key={toast.id}
      className={`fixed inset-x-4 bottom-4 z-40 mx-auto max-w-sm rounded-lg bg-neutral-100 px-4 py-2 text-center text-sm text-neutral-950 shadow-lg ${
        // Above the bottom bar, which guests do not have.
        member ? 'max-lg:bottom-[calc(88px+env(safe-area-inset-bottom))]' : ''
      }`}
    >
      {toast.text}
    </p>
  );
}
