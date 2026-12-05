import { useEffect, useId, useRef, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router';
import { logOut, useCurrentUser, useSession } from '../../api/session.ts';
import { leaveForHome } from './leave.ts';
import { loginPath } from './next.ts';

const itemStyle =
  'block w-full rounded-lg px-3 py-2 text-left hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400';

/**
 * The account corner of the header (W-SYSTEM-05): "Log in" and "Create account" for guests
 * (section D, guest browsing), the user menu for a logged-in user (W-NOTIF-01 avatar menu:
 * My cinema, Settings, Log out; Admin for Admins, T-04). Nothing while the session is still unknown.
 */
export default function AccountMenu() {
  const session = useSession();
  const user = useCurrentUser();
  const location = useLocation();

  if (session.status === 'unknown') return null;
  if (session.status !== 'authenticated') {
    return (
      <div className="ml-auto flex items-center gap-4 text-sm font-semibold whitespace-nowrap">
        <Link
          to={loginPath(`${location.pathname}${location.search}`)}
          data-testid="W-SYSTEM-05.log-in"
          className="hover:text-neutral-300"
        >
          Log in
        </Link>
        <Link
          to="/register"
          data-testid="W-SYSTEM-05.create-account"
          className="rounded-lg bg-rose-700 px-3 py-1.5 text-white hover:bg-rose-600"
        >
          Create account
        </Link>
      </div>
    );
  }
  return <UserMenu username={user?.username ?? null} isAdmin={user?.role === 'admin'} />;
}

function UserMenu({ username, isAdmin }: { username: string | null; isAdmin: boolean }) {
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
    <div ref={box} className="relative ml-auto">
      <button
        ref={button}
        type="button"
        data-testid="W-SYSTEM-05.user-menu"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        onClick={() => setOpen((value) => !value)}
        className="rounded-lg px-3 py-1.5 text-sm font-semibold hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
      >
        {username ? `@${username}` : 'Account'}
      </button>
      {open && (
        <div
          id={menuId}
          className="absolute right-0 z-20 mt-2 w-56 rounded-xl bg-neutral-900 p-1 shadow-xl ring-1 ring-neutral-700"
        >
          <ul className="flex flex-col">
            {username && (
              <li>
                <Link
                  to={`/u/${encodeURIComponent(username)}`}
                  data-testid="W-SYSTEM-05.my-cinema"
                  className={itemStyle}
                >
                  My cinema
                </Link>
              </li>
            )}
            {isAdmin && (
              <li>
                {/* The admin panel (T-04); desktop only, W-SYSTEM-04 answers on phones. */}
                <Link to="/admin" data-testid="W-SYSTEM-05.admin" className={itemStyle}>
                  Admin
                </Link>
              </li>
            )}
            <li>
              <Link to="/settings/account" data-testid="W-SYSTEM-05.settings" className={itemStyle}>
                Settings
              </Link>
            </li>
            <li>
              <button
                type="button"
                data-testid="W-SYSTEM-05.log-out"
                onClick={() => void leave()}
                className={`${itemStyle} text-orange-300`}
              >
                Log out
              </button>
            </li>
          </ul>
        </div>
      )}
    </div>
  );
}
