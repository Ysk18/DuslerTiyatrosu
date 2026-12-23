import { useCallback, useEffect, useRef } from 'react';

const all = (testId: string) => [
  ...document.querySelectorAll<HTMLElement>(`[data-testid="${testId}"]`),
];

/**
 * The focus after a row is removed (RR-068): the remove button now in its place, or the add
 * field when none is left. `const place = placeOf(button's row)` before the change, `goTo(place)`
 * after it.
 */
export function useRefocus(removeTestId: string, fieldTestId: string) {
  const at = useRef<number | null>(null);
  useEffect(() => {
    if (at.current === null) return;
    const buttons = all(removeTestId);
    const target = buttons[Math.min(at.current, buttons.length - 1)] ?? all(fieldTestId)[0];
    at.current = null;
    target?.focus();
  });
  /** The place of the row `rowTestId` in the list, 0 when it is not shown. */
  const placeOf = useCallback(
    (rowTestId: string) =>
      Math.max(
        0,
        all(removeTestId).findIndex((button) => all(rowTestId)[0]?.contains(button)),
      ),
    [removeTestId],
  );
  const goTo = useCallback((place: number) => {
    at.current = place;
  }, []);
  return { placeOf, goTo };
}
