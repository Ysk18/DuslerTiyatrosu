import { useCallback, useRef } from 'react';
import { useFocusAfter } from '../../discovery/focus.ts';

/** Where a relation button was pressed: its row or card, and the row's place in its list. */
type Place = { box: Element; list: Element | null; index: number };

const RELATION = '[data-testid^="C-RELATION-BUTTON"]';

/**
 * Keeps the keyboard near an answered request (WDI-019). `remember()` as a relation button is
 * pressed, `keep()` once the answer is in: the focus goes to the same person's new button, else
 * to the next person in the list, else to the current tab. It waits for a dialog opened
 * meanwhile (the confirmation, the matched moment) to close.
 */
export function useKeptFocus() {
  const focusAfter = useFocusAfter();
  const place = useRef<Place | null>(null);

  const remember = useCallback(() => {
    const pressed = document.activeElement;
    const row = pressed?.closest('li') ?? null;
    const box = row ?? pressed?.closest('[data-testid="W-TWINS-01.actions"]');
    const list = row?.parentElement ?? null;
    place.current = box
      ? { box, list, index: row && list ? [...list.children].indexOf(row) : 0 }
      : null;
  }, []);

  const keep = useCallback(() => {
    const from = place.current;
    if (!from) return;
    focusAfter(() => {
      const over = [...document.querySelectorAll('[role="dialog"], [role="alertdialog"]')];
      if (over.some((dialog) => !dialog.contains(from.box))) return null;
      const now = document.activeElement;
      // The reader has moved on, or the button kept the focus by itself.
      if (now instanceof HTMLElement && now !== document.body) return now;
      if (from.box.isConnected) return from.box.querySelector<HTMLElement>(RELATION);
      const rows = from.list?.isConnected ? [...from.list.children] : [];
      const next = rows[Math.min(from.index, rows.length - 1)];
      return (
        next?.querySelector<HTMLElement>(RELATION) ??
        document.querySelector<HTMLElement>('[data-testid="W-TWINS-02"] nav [aria-current="page"]')
      );
    });
  }, [focusAfter]);

  return { remember, keep };
}
