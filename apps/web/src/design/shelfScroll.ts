import { useEffect, useState } from 'react';

export interface ShelfScroller {
  /** Give it to the scrolling row as its `ref`. */
  setRow: (element: HTMLDivElement | null) => void;
  ends: { start: boolean; end: boolean };
  scroll: (direction: 1 | -1) => void;
}

/**
 * A horizontally scrolling row's ends and paging, for C-SHELF and the rows that draw their own
 * title (the cinema's shelves, W-PROFILE-05). `active`: the row is in the page.
 */
export function useShelfScroll(active: boolean): ShelfScroller {
  const [element, setElement] = useState<HTMLDivElement | null>(null);
  const [ends, setEnds] = useState({ start: true, end: true });
  useEffect(() => {
    if (!element || !active) return;
    const measure = () =>
      setEnds({
        start: element.scrollLeft <= 1,
        end: element.scrollLeft + element.clientWidth >= element.scrollWidth - 1,
      });
    measure();
    element.addEventListener('scroll', measure, { passive: true });
    const observer = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(measure);
    observer?.observe(element);
    return () => {
      element.removeEventListener('scroll', measure);
      observer?.disconnect();
    };
  }, [element, active]);
  const scroll = (direction: 1 | -1) =>
    element?.scrollBy({ left: direction * element.clientWidth * 0.85, behavior: 'smooth' });
  return { setRow: setElement, ends, scroll };
}
