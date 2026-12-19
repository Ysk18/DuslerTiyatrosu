import type { ReactNode } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { Button, cx } from '../../design/index.ts';

/** The TMDB attribution every page with TMDB data carries (NFR-28). */
export function Attribution({ testId, className }: { testId: string; className?: string }) {
  return (
    <p
      data-testid={testId}
      className={cx('flex items-center gap-3 type-body-m text-text-tertiary', className)}
    >
      <span className="shrink-0 rounded-xs border border-dashed border-outline-strong px-2 py-1 type-mono-s text-text-secondary">
        TMDB
      </span>
      This product uses the TMDB API but is not endorsed or certified by TMDB.
    </p>
  );
}

/** A section's display title, with what sits on its right (a count, a link, arrows). */
export function SectionHeading({
  id,
  children,
  aside,
  level = 2,
}: {
  id?: string;
  children: ReactNode;
  aside?: ReactNode;
  level?: 2 | 3;
}) {
  const Heading = level === 2 ? 'h2' : 'h3';
  return (
    <div className="flex min-w-0 items-center gap-3">
      <Heading id={id} className="min-w-0 flex-1 type-display-s text-text-primary">
        {children}
      </Heading>
      {aside}
    </div>
  );
}

/** A small mono caption above a group ("DIRECTED 9", "PEOPLE"). */
export function Eyebrow({ children, className }: { children: ReactNode; className?: string }) {
  return <p className={cx('type-mono-s text-text-tertiary', className)}>{children}</p>;
}

/**
 * Back (phone and tablet layouts, where the frame draws an arrow): to the previous page in the
 * app, or Home when the page was opened from outside.
 */
export function BackButton({ className }: { className?: string }) {
  const navigate = useNavigate();
  const location = useLocation();
  return (
    <Button
      variant="ghost"
      size="m"
      icon="arrow_back"
      label="Back"
      className={className}
      onClick={() => (location.key === 'default' ? navigate('/') : navigate(-1))}
    />
  );
}
