import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import Icon from '../../design/Icon.tsx';
import type { IconName } from '../../design/iconPaths.ts';
import { buttonClass } from '../../design/styles.ts';

/** Shared states of the catalogue pages, with the texts of the design hand-off (`design/copy.md`). */

export function Loading() {
  return (
    <p role="status" className="py-16 text-center text-secondary">
      Loading…
    </p>
  );
}

/**
 * A state in place of the content: icon, title, one sentence and what to do next, centred
 * (C-EMPTY-STATE). `heading` is `h1` when the message is the whole page.
 */
export function Message({
  icon,
  title,
  text,
  heading: Heading = 'h2',
  testId,
  children,
}: {
  icon: IconName;
  title: string;
  text?: string;
  heading?: 'h1' | 'h2';
  testId?: string;
  children?: ReactNode;
}) {
  return (
    <section
      data-testid={testId}
      className="flex flex-1 flex-col items-center justify-center gap-2.5 py-16 text-center"
    >
      <Icon name={icon} className="size-11 text-outline-strong" />
      <Heading className="text-[30px] leading-9 [overflow-wrap:anywhere]">{title}</Heading>
      {text && <p className="max-w-[380px] text-[15px] leading-[22px] text-secondary">{text}</p>}
      {children && <div className="mt-1.5 flex flex-wrap justify-center gap-2">{children}</div>}
    </section>
  );
}

/** W-SYSTEM-01: an unknown film or person, or an address that is not one (UC-05.1 E2). */
export function NothingHere() {
  const navigate = useNavigate();
  return (
    <Message
      icon="search_off"
      heading="h1"
      testId="W-SYSTEM-01"
      title="Nothing here"
      text="This page doesn't exist, or it's no longer available."
    >
      <button type="button" onClick={() => navigate(-1)} className={buttonClass('secondary')}>
        Go back
      </button>
    </Message>
  );
}

/** W-SYSTEM-02: the page could not be loaded. */
export function LoadFailed({ retry }: { retry: () => void }) {
  return (
    <Message
      icon="cloud_off"
      heading="h1"
      title="Couldn't load this."
      text="Check your connection and try again."
    >
      <button type="button" onClick={retry} className={buttonClass()}>
        Try again
      </button>
    </Message>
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
