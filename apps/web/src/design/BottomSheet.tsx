import { Dialog, type DialogProps } from './Dialog.tsx';

/**
 * C-BOTTOM-SHEET: the phone form of a secondary surface (menu, form, confirmation), with a
 * decorative drag handle and a Close button; the focus is trapped like in a dialog. Pages
 * normally use `Dialog`, which becomes a sheet under 768 px by itself; use this to force one.
 */
export function BottomSheet(props: Omit<DialogProps, 'presentation'>) {
  return <Dialog {...props} presentation="sheet" />;
}
