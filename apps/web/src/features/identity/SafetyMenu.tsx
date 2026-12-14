import { type KeyboardEvent, type ReactNode, useEffect, useId, useRef, useState } from 'react';
import BlockDialog from './BlockDialog.tsx';
import ReportDialog, { type ReportDialogProps } from './ReportDialog.tsx';

/** One of the page's own entries, before Report and Block ("Share cinema"). */
export interface SafetyMenuItem {
  /** The last part of the entry's test id: `<id>.<name>`. */
  name: string;
  label: string;
  icon: 'share';
  onSelect: () => void;
}

/**
 * C-SAFETY-MENU · the ⋯ menu where Report and Block live on the web (FR-02.11; design
 * W-PROFILE-01.profile-menu, the web twin of the app's `SafetyMenuButton`): the page's own
 * [items] first, then "Report …" (W-SAFETY-03), then "Block @name" (W-SAFETY-02) in the danger
 * colour when `blockable` is given. Show it only to a signed-in user and never on their own
 * content. `onBlocked(username)` runs once the user is blocked, here or through "Also block"
 * after a report: show `blockedToast(username)` and leave or reload, since their content is now
 * hidden.
 *
 * Test ids: the button is `id` (`W-PROFILE-01.more`), the entries `<id>.<name>`, `<id>.report`
 * and `<id>.block`.
 */
export default function SafetyMenu({
  id,
  report,
  reportLabel,
  blockable,
  items = [],
  onBlocked,
}: {
  id: string;
  /** What "Report …" opens: the report dialog's target, title and context. */
  report: Pick<ReportDialogProps, 'target' | 'username' | 'context' | 'quote'>;
  /** The entry's text, the report dialog's title ("Report @deniz"). */
  reportLabel: string;
  /** The author: offers "Block @name" here and "Also block" after a report. */
  blockable?: { id: string; username: string };
  items?: SafetyMenuItem[];
  onBlocked: (username: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [dialog, setDialog] = useState<'report' | 'block' | null>(null);
  const buttonId = useId();
  const menuId = useId();
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    menu.current?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
    function onPointer(event: PointerEvent) {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    }
    document.addEventListener('pointerdown', onPointer);
    return () => document.removeEventListener('pointerdown', onPointer);
  }, [open]);

  /** Closes the menu with the focus on ⋯, so a dialog opened next gives it back there. */
  function choose(action: () => void) {
    button.current?.focus();
    setOpen(false);
    action();
  }

  function onMenuKey(event: KeyboardEvent<HTMLDivElement>) {
    const entries = Array.from(
      menu.current?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [],
    );
    const at = entries.indexOf(document.activeElement as HTMLElement);
    const go = (index: number) => {
      event.preventDefault();
      entries[(index + entries.length) % entries.length]?.focus();
    };
    if (event.key === 'ArrowDown') go(at + 1);
    else if (event.key === 'ArrowUp') go(at - 1);
    else if (event.key === 'Home') go(0);
    else if (event.key === 'End') go(entries.length - 1);
    else if (event.key === 'Escape') {
      event.preventDefault();
      setOpen(false);
      button.current?.focus();
    } else if (event.key === 'Tab') setOpen(false);
  }

  function blocked(username: string) {
    setDialog(null);
    onBlocked(username);
  }

  return (
    <div ref={box} className="relative">
      <button
        ref={button}
        id={buttonId}
        type="button"
        data-testid={id}
        aria-label="More options"
        title="More options"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        onClick={() => setOpen((value) => !value)}
        className={`grid size-11 place-items-center rounded-full bg-neutral-800 text-neutral-100 hover:bg-neutral-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-rose-400 ${
          open ? 'outline-2 outline-offset-2 outline-rose-400' : ''
        }`}
      >
        <Icon>
          <circle cx="5" cy="12" r="2" />
          <circle cx="12" cy="12" r="2" />
          <circle cx="19" cy="12" r="2" />
        </Icon>
      </button>
      {open && (
        <div
          ref={menu}
          id={menuId}
          role="menu"
          aria-labelledby={buttonId}
          onKeyDown={onMenuKey}
          className="absolute right-0 z-20 mt-2 w-60 rounded-xl bg-neutral-900 py-1.5 shadow-xl ring-1 ring-neutral-700"
        >
          {items.map((item) => (
            <Entry
              key={item.name}
              testId={`${id}.${item.name}`}
              icon={ICONS[item.icon]}
              onSelect={() => choose(item.onSelect)}
            >
              {item.label}
            </Entry>
          ))}
          <Entry
            testId={`${id}.report`}
            icon={<FlagIcon />}
            onSelect={() => choose(() => setDialog('report'))}
          >
            {reportLabel}
          </Entry>
          {blockable && (
            <Entry
              testId={`${id}.block`}
              icon={<BlockIcon />}
              danger
              onSelect={() => choose(() => setDialog('block'))}
            >
              {`Block @${blockable.username}`}
            </Entry>
          )}
        </div>
      )}
      {dialog === 'report' && (
        <ReportDialog
          {...report}
          blockable={blockable}
          onClose={() => setDialog(null)}
          onBlocked={blocked}
        />
      )}
      {dialog === 'block' && blockable && (
        <BlockDialog user={blockable} onClose={() => setDialog(null)} onBlocked={blocked} />
      )}
    </div>
  );
}

const ICONS: Record<SafetyMenuItem['icon'], ReactNode> = { share: <ShareIcon /> };

function Entry({
  testId,
  icon,
  danger = false,
  onSelect,
  children,
}: {
  testId: string;
  icon: ReactNode;
  danger?: boolean;
  onSelect: () => void;
  children: string;
}) {
  return (
    <button
      type="button"
      role="menuitem"
      tabIndex={-1}
      data-testid={testId}
      onClick={onSelect}
      className={`flex min-h-11 w-full items-center gap-3 px-4 text-left text-sm hover:bg-neutral-800 focus-visible:bg-neutral-800 focus-visible:outline-none ${
        danger ? 'font-semibold text-orange-300' : 'text-neutral-100'
      }`}
    >
      {icon}
      {children}
    </button>
  );
}

function Icon({ children }: { children: ReactNode }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      className="size-5 shrink-0"
      fill="currentColor"
      stroke="none"
    >
      {children}
    </svg>
  );
}

function ShareIcon() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      className="size-5 shrink-0"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M12 3v12M7 8l5-5 5 5M5 13v6a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-6" />
    </svg>
  );
}

function FlagIcon() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      className="size-5 shrink-0"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M5 21V4M5 4h11l-2 4 2 4H5" />
    </svg>
  );
}

function BlockIcon() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      className="size-5 shrink-0"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
    >
      <circle cx="12" cy="12" r="9" />
      <path d="m5.6 5.6 12.8 12.8" />
    </svg>
  );
}
