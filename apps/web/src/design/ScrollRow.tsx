import { type ReactNode, useCallback, useEffect, useId, useRef, useState } from 'react';
import Icon from './Icon.tsx';

/**
 * A titled row that scrolls sideways (the shelves of W-HOME-01 and W-FILM-01): arrows from 768 px,
 * dimmed at the ends, and touch or the keyboard everywhere. `what` names the items for the arrows
 * ("Next films in For you"); `note` stands before the arrows; `children` are the `<li>`s.
 */
export default function ScrollRow({
  title,
  heading = title,
  headingClass = '',
  what,
  note,
  intro,
  testId,
  className = 'gap-3.5',
  children,
}: {
  title: string;
  /** The title with a link in it. */
  heading?: ReactNode;
  headingClass?: string;
  what: string;
  note?: ReactNode;
  /** Between the title and the row. */
  intro?: ReactNode;
  testId?: string;
  className?: string;
  children: ReactNode;
}) {
  const titleId = useId();
  const row = useRef<HTMLUListElement>(null);
  const [ends, setEnds] = useState({ start: true, end: false });

  const measure = useCallback(() => {
    const list = row.current;
    if (!list) return;
    const start = list.scrollLeft <= 1;
    const end = list.scrollLeft + list.clientWidth >= list.scrollWidth - 1;
    setEnds((now) => (now.start === start && now.end === end ? now : { start, end }));
  }, []);
  // After every render too: the items can change.
  useEffect(measure);
  useEffect(() => {
    window.addEventListener('resize', measure);
    return () => window.removeEventListener('resize', measure);
  }, [measure]);

  const scroll = (direction: 1 | -1) => {
    const list = row.current;
    if (!list) return;
    const reduce = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    // Most of a screen at a time, so the next items come into view.
    const step = Math.max(list.clientWidth * 0.8, 300);
    list.scrollBy({ left: direction * step, behavior: reduce ? 'auto' : 'smooth' });
  };

  return (
    <section
      aria-labelledby={titleId}
      data-testid={testId}
      className="flex w-full min-w-0 flex-col gap-3"
    >
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <h2 id={titleId} className={`min-w-0 flex-1 text-2xl leading-7 ${headingClass}`}>
          {heading}
        </h2>
        {note && <span className="text-xs text-tertiary">{note}</span>}
        <div className="flex gap-2 max-md:hidden">
          <Arrow label={`Previous ${what} in ${title}`} off={ends.start} onClick={() => scroll(-1)}>
            <Icon name="chevron_left" />
          </Arrow>
          <Arrow label={`Next ${what} in ${title}`} off={ends.end} onClick={() => scroll(1)}>
            <Icon name="chevron_right" />
          </Arrow>
        </div>
      </div>
      {intro}
      {/* The margin gives the focus ring of the items room: the row clips what leaves it. */}
      <ul
        ref={row}
        onScroll={measure}
        className={`-m-1 no-scrollbar flex overflow-x-auto p-1 ${className}`}
      >
        {children}
      </ul>
    </section>
  );
}

function Arrow({
  label,
  off,
  onClick,
  children,
}: {
  label: string;
  off: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      aria-disabled={off}
      onClick={onClick}
      className="grid size-11 cursor-pointer place-items-center rounded-full bg-surface-3 hover:bg-outline-subtle focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text aria-disabled:cursor-default aria-disabled:bg-surface-1 aria-disabled:text-outline-strong"
    >
      {children}
    </button>
  );
}
