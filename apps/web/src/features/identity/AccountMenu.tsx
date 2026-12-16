import { useEffect, useId, useRef, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router';
import { logOut, useCurrentUser, useSession } from '../../api/session.ts';
import Icon from '../../design/Icon.tsx';
import type { IconName } from '../../design/iconPaths.ts';
import { buttonClass, iconButtonClass } from '../../design/styles.ts';
import { leaveForHome } from './leave.ts';
import { loginPath } from './next.ts';

const itemStyle =
  'flex h-11 w-full cursor-pointer items-center gap-3 px-4 text-left text-sm hover:bg-outline-subtle focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent-text';

/**
 * The account corner of the header (W-SYSTEM-05): "Log in" and "Create account" for guests
 * (section D, guest browsing), the avatar menu for a logged-in user (W-NOTIF-01). Film twins and
 * Coming soon are in it until Home has their sections (W-HOME-01). Nothing while the session is
 * still unknown.
 *
 * Below 1024 px the design has no avatar: the menu is the gear of My cinema (C-APP-BAR), so
 * `onPhones` is false on the other pages. There it also has the staff pages, which the sidebar has
 * from 1024 px; the admin panel itself answers a narrow screen with its desktop gate (W-SYSTEM-04).
 */
export default function AccountMenu({ onPhones }: { onPhones: boolean }) {
  const session = useSession();
  const user = useCurrentUser();
  const location = useLocation();

  if (session.status === 'unknown') return null;
  if (session.status !== 'authenticated') {
    return (
      <div className="flex items-center gap-2">
        <Link
          to={loginPath(`${location.pathname}${location.search}`)}
          data-testid="W-SYSTEM-05.log-in"
          className={`${buttonClass('secondary', 'small')} max-lg:border-transparent max-lg:bg-accent-fill max-lg:text-accent-on-fill lg:bg-transparent`}
        >
          Log in
        </Link>
        <Link
          to="/register"
          data-testid="W-SYSTEM-05.create-account"
          className={`${buttonClass('primary', 'small')} max-lg:hidden`}
        >
          Create account
        </Link>
      </div>
    );
  }
  return (
    <UserMenu username={user?.username ?? null} role={user?.role ?? 'user'} onPhones={onPhones} />
  );
}

function UserMenu({
  username,
  role,
  onPhones,
}: {
  username: string | null;
  role: string;
  onPhones: boolean;
}) {
  const [open, setOpen] = useState(false);
  const menuId = useId();
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const navigate = useNavigate();
  const location = useLocation();

  // A page change closes the menu.
  const [shownAt, setShownAt] = useState(location.key);
  if (shownAt !== location.key) {
    setShownAt(location.key);
    setOpen(false);
  }

  useEffect(() => {
    if (!open) return;
    function onKey(event: KeyboardEvent) {
      if (event.key === 'Escape') {
        setOpen(false);
        button.current?.focus();
      }
    }
    function onPointer(event: PointerEvent) {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    }
    document.addEventListener('keydown', onKey);
    document.addEventListener('pointerdown', onPointer);
    return () => {
      document.removeEventListener('keydown', onKey);
      document.removeEventListener('pointerdown', onPointer);
    };
  }, [open]);

  async function leave() {
    setOpen(false);
    await leaveForHome(navigate);
    await logOut();
  }

  return (
    <div ref={box} className={`relative ${onPhones ? '' : 'max-lg:hidden'}`}>
      <button
        ref={button}
        type="button"
        data-testid="W-SYSTEM-05.user-menu"
        aria-label={username ? `Account menu, @${username}` : 'Account menu'}
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        onClick={() => setOpen((value) => !value)}
        className={`${iconButtonClass} aria-expanded:bg-surface-3 lg:flex lg:w-auto lg:items-center lg:gap-1.5 lg:pr-1.5 lg:pl-1`}
      >
        <Icon name="settings" className="size-6 lg:hidden" />
        <span
          aria-hidden="true"
          className="grid size-[34px] place-items-center rounded-full bg-[oklch(0.52_0.1_20)] text-[13px] font-bold uppercase max-lg:hidden"
        >
          {username?.slice(0, 2)}
        </span>
        <Icon name="expand_more" className="size-5 text-secondary max-lg:hidden" />
      </button>
      {open && (
        <div
          id={menuId}
          data-testid="W-SYSTEM-05.menu"
          className="absolute right-0 z-20 mt-2 w-[220px] rounded-m bg-surface-3 py-1.5 shadow-[0_16px_40px_rgb(0_0_0/60%)]"
        >
          <ul className="flex flex-col">
            {username && (
              <Item
                to={`/u/${encodeURIComponent(username)}`}
                testId="my-cinema"
                icon="person"
                label="My cinema"
              />
            )}
            <Item to="/twins" testId="menu-film-twins" icon="group" label="Film twins" />
            <Item to="/coming-soon" testId="menu-coming-soon" icon="upcoming" label="Coming soon" />
            {role === 'admin' && (
              <Item
                to="/admin"
                testId="menu-admin"
                icon="admin_panel_settings"
                label="Admin"
                className="lg:hidden"
              />
            )}
            {(role === 'admin' || role === 'moderator') && (
              <Item
                to="/moderation"
                testId="menu-moderation"
                icon="shield"
                label="Moderation"
                className="lg:hidden"
              />
            )}
            <Item to="/settings/account" testId="settings" icon="settings" label="Settings" />
            <li>
              <button
                type="button"
                data-testid="W-SYSTEM-05.log-out"
                onClick={() => void leave()}
                className={`${itemStyle} text-danger-text`}
              >
                <Icon name="logout" className="size-5" />
                Log out
              </button>
            </li>
          </ul>
        </div>
      )}
    </div>
  );
}

function Item({
  to,
  testId,
  icon,
  label,
  className,
}: {
  to: string;
  testId: string;
  icon: IconName;
  label: string;
  className?: string;
}) {
  return (
    <li className={className}>
      <Link to={to} data-testid={`W-SYSTEM-05.${testId}`} className={itemStyle}>
        <Icon name={icon} className="size-5" />
        {label}
      </Link>
    </li>
  );
}
