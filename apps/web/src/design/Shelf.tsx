import { type ReactNode, useId } from 'react';
import { type ShelfScroller, useShelfScroll } from './shelfScroll.ts';
import { Link } from 'react-router';
import { Button } from './Button.tsx';
import { PosterSkeleton } from './PosterCard.tsx';

/**
 * C-SHELF: a horizontal row of posters with a title, an optional "See all" link and, on the
 * web, arrows that scroll by a page ("Scroll <title> left/right", disabled at the ends).
 * `loading` shows skeletons; an empty shelf shows `empty` (or nothing). `subtitle` sits between
 * the title row and the posters, full width (a line of text, or For you's hint card), and is
 * read as the shelf's description; `caption` is a short line on the title's row (W-HOME-01).
 */
export function Shelf({
  title,
  subtitle,
  caption,
  seeAllTo,
  seeAllLabel = 'See all',
  loading = false,
  empty,
  children,
  testId,
}: {
  title: string;
  subtitle?: ReactNode;
  /** A short line on the title's row, before the arrows ("Turkish release dates"). */
  caption?: string;
  seeAllTo?: string;
  seeAllLabel?: string;
  loading?: boolean;
  empty?: ReactNode;
  children?: ReactNode;
  testId?: string;
}) {
  const headingId = useId();
  const subtitleId = useId();
  const hasItems = Array.isArray(children) ? children.length > 0 : Boolean(children);
  const { setRow, ends, scroll } = useShelfScroll(hasItems && !loading);

  if (!loading && !hasItems && !empty) return null;
  return (
    <section
      aria-labelledby={headingId}
      aria-describedby={subtitle ? subtitleId : undefined}
      data-testid={testId}
      className="flex min-w-0 flex-col gap-3"
    >
      <div className="flex items-center gap-2">
        <h2 id={headingId} className="flex-1 type-display-s text-text-primary">
          {title}
        </h2>
        {caption && <p className="min-w-0 text-right type-body-m text-text-secondary">{caption}</p>}
        {seeAllTo && (
          <Link
            to={seeAllTo}
            className="flex h-11 items-center rounded-s px-2 type-label-l text-accent-text hover:underline"
          >
            {seeAllLabel}
          </Link>
        )}
        {hasItems && <ShelfArrows title={title} scroller={{ ends, scroll }} />}
      </div>
      {subtitle && (
        <div id={subtitleId} className="type-body-m text-text-secondary">
          {subtitle}
        </div>
      )}
      {loading ? (
        <div aria-busy="true" className="flex gap-3 overflow-hidden">
          {Array.from({ length: 8 }, (_, index) => (
            <PosterSkeleton key={index} />
          ))}
        </div>
      ) : hasItems ? (
        <div
          ref={setRow}
          className="-mx-1 flex snap-x scroll-px-1 gap-3 overflow-x-auto overflow-y-hidden scroll-smooth px-1 pb-2 [scrollbar-width:thin] [&>*]:snap-start"
        >
          {children}
        </div>
      ) : (
        empty
      )}
    </section>
  );
}

/** The ‹ › buttons of a shelf from 1024 px ("Scroll <title> left/right", disabled at the ends). */
export function ShelfArrows({
  title,
  scroller,
}: {
  title: string;
  scroller: Pick<ShelfScroller, 'ends' | 'scroll'>;
}) {
  const { ends, scroll } = scroller;
  if (ends.start && ends.end) return null;
  return (
    <span className="hidden gap-1 laptop-compact:flex">
      <Button
        variant="ghost"
        size="s"
        icon="chevron_left"
        label={`Scroll ${title} left`}
        aria-disabled={ends.start || undefined}
        onClick={() => !ends.start && scroll(-1)}
      />
      <Button
        variant="ghost"
        size="s"
        icon="chevron_right"
        label={`Scroll ${title} right`}
        aria-disabled={ends.end || undefined}
        onClick={() => !ends.end && scroll(1)}
      />
    </span>
  );
}
