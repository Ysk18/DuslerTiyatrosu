import { type RefObject, useCallback, useEffect, useRef } from 'react';

/**
 * For a control that goes away when it is used (a removed row, a chosen person): call the
 * returned function together with the change; the element `find` gives gets the focus once the
 * page is drawn anew, instead of the page's top (WDI-020, WPR-046).
 */
export function useFocusAfter(): (find: () => HTMLElement | null | undefined) => void {
  const wanted = useRef<(() => HTMLElement | null | undefined) | null>(null);
  useEffect(() => {
    const target = wanted.current?.();
    if (!target) return;
    wanted.current = null;
    target.focus();
  });
  return useCallback((find) => {
    wanted.current = find;
  }, []);
}

/**
 * For "Load more": the last page takes the button away, and the focus goes to the first item it
 * brought. Call the returned function as the button is pressed. Nothing moves while the button
 * stays or when the reader has gone elsewhere meanwhile. The items are the `li` in `list`.
 */
export function useFocusNew(
  list: RefObject<HTMLElement | null>,
  count: number,
  hasMore: boolean,
): () => void {
  const from = useRef<number | null>(null);
  useEffect(() => {
    const start = from.current;
    if (start === null || (hasMore && count <= start)) return;
    from.current = null;
    const now = document.activeElement;
    if (hasMore || (now !== null && now !== document.body)) return;
    const items = list.current?.querySelectorAll('li');
    items?.[Math.min(start, count - 1)]?.querySelector<HTMLElement>('a, button')?.focus();
  }, [list, count, hasMore]);
  return () => {
    from.current = count;
  };
}
