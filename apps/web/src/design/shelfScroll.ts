import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useLocation, useNavigationType } from 'react-router';
import { enterShelf } from './motion.ts';

export interface ShelfScroller {
  /** Give it to the scrolling row as its `ref`. */
  setRow: (element: HTMLDivElement | null) => void;
  ends: { start: boolean; end: boolean };
  scroll: (direction: 1 | -1) => void;
}

/**
 * How a shelf's row scrolls: without a scrollbar. While the mouse drags it (dragToScroll) it
 * follows the pointer, without snapping, and no text is selected.
 */
export const shelfRow =
  'overflow-x-auto overflow-y-hidden scroll-smooth [scrollbar-width:none] data-dragging:snap-none data-dragging:scroll-auto data-dragging:select-none data-dragging:cursor-grabbing data-dragging:[&_*]:cursor-grabbing';

/** Below this the mouse is clicking, not dragging. */
const DRAG_PX = 5;

/**
 * Lets the mouse drag a row sideways; touch and pen already do. The click that ends a drag is
 * dropped, so letting go over a poster does not open its film. Returns the clean-up.
 */
function dragToScroll(row: HTMLElement): () => void {
  let from: { x: number; left: number } | null = null;
  let dragged = false;
  const move = (event: PointerEvent) => {
    if (!from) return;
    // The button was let go where the page could not see it.
    if (!(event.buttons & 1)) return stop();
    const by = event.clientX - from.x;
    if (!dragged && Math.abs(by) < DRAG_PX) return;
    dragged = true;
    row.dataset.dragging = '';
    row.scrollLeft = from.left - by;
  };
  const stop = () => {
    from = null;
    delete row.dataset.dragging;
    window.removeEventListener('pointermove', move);
    window.removeEventListener('pointerup', stop);
    window.removeEventListener('pointercancel', stop);
  };
  const press = (event: PointerEvent) => {
    dragged = false;
    if (event.pointerType !== 'mouse' || event.button !== 0) return;
    if (row.scrollWidth <= row.clientWidth) return;
    from = { x: event.clientX, left: row.scrollLeft };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', stop);
    window.addEventListener('pointercancel', stop);
  };
  // A key press on a poster is a click too, with no `detail`: it always counts.
  const click = (event: MouseEvent) => {
    if (!dragged || event.detail === 0) return;
    event.preventDefault();
    event.stopPropagation();
  };
  // Without this the browser drags the poster's link or picture instead.
  const nativeDrag = (event: DragEvent) => from && event.preventDefault();
  row.addEventListener('pointerdown', press);
  row.addEventListener('click', click, true);
  row.addEventListener('dragstart', nativeDrag);
  return () => {
    stop();
    row.removeEventListener('pointerdown', press);
    row.removeEventListener('click', click, true);
    row.removeEventListener('dragstart', nativeDrag);
  };
}

/**
 * A horizontally scrolling row's ends and paging, for C-SHELF and the rows that draw their own
 * title (the cinema's shelves, W-PROFILE-05). `active`: the row is in the page. The mouse can
 * drag it. The first time
 * the row comes into view its posters slide in (W-PROFILE-06.shelves), but not on a page opened
 * again with Back.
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
    const stopDragging = dragToScroll(element);
    return () => {
      stopDragging();
      element.removeEventListener('scroll', measure);
      observer?.disconnect();
    };
  }, [element, active]);
  const location = useLocation();
  const back = useNavigationType() === 'POP' && location.key !== 'default';
  const entered = useRef(false);
  useLayoutEffect(() => {
    if (!element || !active || entered.current || back) return;
    return enterShelf(element, () => {
      entered.current = true;
    });
  }, [element, active, back]);
  const scroll = (direction: 1 | -1) =>
    element?.scrollBy({ left: direction * element.clientWidth * 0.85, behavior: 'smooth' });
  return { setRow: setElement, ends, scroll };
}
