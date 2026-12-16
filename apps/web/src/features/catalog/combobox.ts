import { useState, type KeyboardEvent } from 'react';

/**
 * The list of a search field (a combobox): whether it is open, the highlighted option (-1 for
 * none), and the keys. Down and Up move and open the list, Enter takes the highlighted option
 * (`pick`) or calls `enter` without one, Escape closes the list. `show` on focus and typing,
 * `close` on blur.
 */
export function useCombobox() {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);

  function show() {
    setOpen(true);
    setActive(-1);
  }

  function close() {
    setOpen(false);
    setActive(-1);
  }

  /** Handles a key for a list that now has `count` options. */
  function onKey(
    event: KeyboardEvent<HTMLInputElement>,
    count: number,
    pick: (index: number) => void,
    enter?: () => void,
  ) {
    switch (event.key) {
      case 'ArrowDown':
      case 'ArrowUp':
        event.preventDefault();
        setOpen(true);
        if (count === 0) return;
        if (event.key === 'ArrowDown') setActive((active + 1) % count);
        else setActive(active <= 0 ? count - 1 : active - 1);
        return;
      case 'Enter':
        event.preventDefault();
        if (active >= 0 && active < count) pick(active);
        else enter?.();
        return;
      case 'Escape':
        // Only a list on screen closes, not a dialog around the field.
        if (open && count > 0) event.stopPropagation();
        close();
    }
  }

  return { open, active, show, close, onKey };
}
