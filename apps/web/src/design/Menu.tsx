import {
  type KeyboardEvent,
  type ReactNode,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { Link } from 'react-router';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

export type MenuEntry =
  | {
      kind: 'link';
      to: string;
      label: string;
      icon?: string;
      testId?: string;
      /** Opens in a new tab (the staff areas). */
      newTab?: boolean;
    }
  | {
      kind: 'button';
      onSelect: () => void;
      label: string;
      icon?: string;
      testId?: string;
      danger?: boolean;
    }
  | { kind: 'separator'; key: string };

/** An opening menu grows from the corner at its button. */
const MENU_ORIGIN = {
  below: { start: 'origin-top-left', end: 'origin-top-right' },
  above: { start: 'origin-bottom-left', end: 'origin-bottom-right' },
} as const;

/**
 * A button that opens a `role="menu"` list (the avatar menu, C-SAFETY-MENU): the first entry
 * gets the focus; arrows, Home and End move; Escape closes with the focus back on the button;
 * Tab and a click outside close it.
 */
export function Menu({
  button,
  label,
  buttonClassName,
  testId,
  entries,
  align = 'end',
  placement = 'below',
  menuClassName,
  className,
  header,
}: {
  /** What the button shows (an icon, the avatar). */
  button: ReactNode;
  /** The button's name; also the menu's. */
  label: string;
  buttonClassName?: string;
  testId?: string;
  entries: MenuEntry[];
  align?: 'start' | 'end';
  placement?: 'below' | 'above';
  menuClassName?: string;
  /** Classes of the box around the button. */
  className?: string;
  /** Shown at the top of the open menu (who is signed in). */
  header?: ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const buttonId = useId();
  const menuId = useId();
  const box = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    list.current?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
    function onPointer(event: PointerEvent | MouseEvent) {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    }
    document.addEventListener('pointerdown', onPointer);
    document.addEventListener('mousedown', onPointer);
    return () => {
      document.removeEventListener('pointerdown', onPointer);
      document.removeEventListener('mousedown', onPointer);
    };
  }, [open]);

  function choose(action?: () => void) {
    opener.current?.focus();
    setOpen(false);
    action?.();
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const items = [...(list.current?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    const go = (index: number) => {
      event.preventDefault();
      items[(index + items.length) % items.length]?.focus();
    };
    if (event.key === 'ArrowDown') go(at + 1);
    else if (event.key === 'ArrowUp') go(at - 1);
    else if (event.key === 'Home') go(0);
    else if (event.key === 'End') go(items.length - 1);
    else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
      opener.current?.focus();
    } else if (event.key === 'Tab') setOpen(false);
  }

  const itemClasses =
    'flex min-h-11 w-full items-center gap-3 px-4 text-left type-body-m font-semibold hover:bg-surface-2 focus-visible:bg-surface-2 focus-visible:-outline-offset-2';

  return (
    <div ref={box} className={cx('relative', className)}>
      <button
        ref={opener}
        id={buttonId}
        type="button"
        data-testid={testId}
        aria-label={label}
        title={label}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        onClick={() => setOpen((now) => !now)}
        className={buttonClassName}
      >
        {button}
      </button>
      {open && (
        <div
          ref={list}
          id={menuId}
          role="menu"
          aria-labelledby={buttonId}
          onKeyDown={onKeyDown}
          className={cx(
            'absolute z-40 flex w-56 enter-menu flex-col overflow-hidden rounded-ticket border border-outline-subtle bg-surface-3 py-1.5 shadow-2',
            align === 'end' ? 'right-0' : 'left-0',
            placement === 'below' ? 'top-full mt-2' : 'bottom-full mb-2',
            MENU_ORIGIN[placement][align],
            menuClassName,
          )}
        >
          {header}
          {entries.map((entry) => {
            if (entry.kind === 'separator') {
              return <hr key={entry.key} className="my-1.5 border-outline-subtle" />;
            }
            const icon = entry.icon && <Icon name={entry.icon} size={20} />;
            if (entry.kind === 'link') {
              return (
                <Link
                  key={entry.label}
                  role="menuitem"
                  tabIndex={-1}
                  to={entry.to}
                  data-testid={entry.testId}
                  target={entry.newTab ? '_blank' : undefined}
                  rel={entry.newTab ? 'noopener' : undefined}
                  onClick={() => choose()}
                  className={cx(itemClasses, 'text-text-primary')}
                >
                  {icon}
                  <span className="flex-1">{entry.label}</span>
                  {entry.newTab && (
                    <Icon name="open_in_new" size={16} className="text-text-tertiary" />
                  )}
                </Link>
              );
            }
            return (
              <button
                key={entry.label}
                type="button"
                role="menuitem"
                tabIndex={-1}
                data-testid={entry.testId}
                onClick={() => choose(entry.onSelect)}
                className={cx(itemClasses, entry.danger ? 'text-danger-text' : 'text-text-primary')}
              >
                {icon}
                {entry.label}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

/**
 * A `role="menu"` at a point of the page: a right-click (context) menu, or the menu of a ⋯ More
 * button placed at it (W-CHAT-07.hover-bar-and-right-click-menu). It stays inside the window,
 * focuses its first entry; arrows, Home and End move; Escape, Tab, a click elsewhere or a
 * resize close it, and the focus goes back to `from` (the message, the button).
 */
export function ContextMenu({
  at,
  from,
  entries,
  label,
  onClose,
  testId,
}: {
  /** The point (window coordinates) where the menu's top-left corner goes. */
  at: { x: number; y: number };
  /** Gets the focus back when the menu closes. */
  from?: HTMLElement | null;
  entries: MenuEntry[];
  /** The menu's name ("Message actions"). */
  label: string;
  onClose: () => void;
  testId?: string;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState({ left: at.x, top: at.y });

  useLayoutEffect(() => {
    const menu = box.current;
    if (!menu) return;
    // The layout size: the rectangle on screen is still growing (`enter-menu`).
    const { offsetWidth: width, offsetHeight: height } = menu;
    setPlace({
      left: Math.max(8, Math.min(at.x, window.innerWidth - width - 8)),
      top: Math.max(8, Math.min(at.y, window.innerHeight - height - 8)),
    });
    menu.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
  }, [at.x, at.y]);

  useEffect(() => {
    const close = (event: Event) => {
      if (box.current && event.target instanceof Node && box.current.contains(event.target)) return;
      onClose();
    };
    document.addEventListener('pointerdown', close);
    window.addEventListener('resize', onClose);
    return () => {
      document.removeEventListener('pointerdown', close);
      window.removeEventListener('resize', onClose);
    };
  }, [onClose]);

  function finish() {
    onClose();
    from?.focus();
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const items = [...(box.current?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
    const index = items.indexOf(document.activeElement as HTMLElement);
    const go = (next: number) => {
      event.preventDefault();
      items[(next + items.length) % items.length]?.focus();
    };
    if (event.key === 'Escape' || event.key === 'Tab') {
      event.preventDefault();
      finish();
    } else if (event.key === 'ArrowDown') go(index + 1);
    else if (event.key === 'ArrowUp') go(index - 1);
    else if (event.key === 'Home') go(0);
    else if (event.key === 'End') go(items.length - 1);
  }

  const itemClasses =
    'flex min-h-11 w-full items-center gap-3 px-4 text-left type-body-m font-semibold hover:bg-surface-2 focus:bg-surface-2 focus:outline-none';

  return createPortal(
    <div
      ref={box}
      role="menu"
      aria-label={label}
      data-testid={testId}
      onKeyDown={onKeyDown}
      style={{ left: place.left, top: place.top }}
      className="fixed z-50 flex min-w-56 origin-top-left enter-menu flex-col overflow-hidden rounded-ticket border border-outline-subtle bg-surface-3 py-1.5 shadow-2"
    >
      {entries.map((entry) => {
        if (entry.kind === 'separator') {
          return <hr key={entry.key} className="my-1.5 border-outline-subtle" />;
        }
        const icon = entry.icon && <Icon name={entry.icon} size={20} />;
        if (entry.kind === 'link') {
          return (
            <Link
              key={entry.label}
              role="menuitem"
              tabIndex={-1}
              to={entry.to}
              data-testid={entry.testId}
              onClick={onClose}
              className={cx(itemClasses, 'text-text-primary')}
            >
              {icon}
              <span className="flex-1">{entry.label}</span>
            </Link>
          );
        }
        return (
          <button
            key={entry.label}
            type="button"
            role="menuitem"
            tabIndex={-1}
            data-testid={entry.testId}
            onClick={() => {
              finish();
              entry.onSelect();
            }}
            className={cx(itemClasses, entry.danger ? 'text-danger-text' : 'text-text-primary')}
          >
            {icon}
            {entry.label}
          </button>
        );
      })}
    </div>,
    document.body,
  );
}
