import { Link, NavLink, Outlet, useMatch, useNavigate } from 'react-router';
import { logOut, useCurrentUser } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../app/shellOptions.ts';
import { leaveForHome } from '../../auth/leave.ts';
import RequireLogin from '../../auth/RequireLogin.tsx';
import { cx, Icon, useLayout } from '../../design/index.ts';
import { useDocumentTitle } from './authState.ts';

/** The sections of Settings, in the order of the frames (About has no page yet). */
const SECTIONS = [
  { section: 'account', label: 'Account', icon: 'manage_accounts' },
  { section: 'privacy', label: 'Privacy', icon: 'lock' },
  { section: 'blocked', label: 'Blocked users', icon: 'block' },
  { section: 'verified', label: 'Verified account', icon: 'verified_user' },
  { section: 'region', label: 'Region', icon: 'public' },
] as const;

/** From 1024 px Settings has its own header column: the 72 px sidebar, no top bar. */
const SHELL: ShellOptions = { sidebar: 'collapsed', topBar: false, bleed: true };
/** Below 1024 px the app bar stays, with the bell and the account menu (RR-032). */
const SMALL_SHELL: ShellOptions = { bleed: true };

/**
 * The settings section around `/settings/*` (W-ACCOUNT-01, W-PRIVACY-01, W-SAFETY-01 frames):
 * from 768 px the SETTINGS column with the sections and Log out beside the open section; on
 * phones the list (W-SAFETY-01.settings-phone-list) at `/settings`, and each section on its own
 * with a way back to the list. Logged in only.
 */
export default function SettingsLayout() {
  return (
    <RequireLogin>
      <Settings />
    </RequireLogin>
  );
}

function Settings() {
  const layout = useLayout();
  useShellOptions(layout === 'phone' || layout === 'tablet' ? SMALL_SHELL : SHELL);
  const phone = layout === 'phone';
  const atList = useMatch({ path: '/settings', end: true }) !== null;

  // One tree for every width: the open section, with what is typed in it, stays mounted when the
  // window crosses a layout width (a turned phone; WID-012, WDI-006).
  return (
    <div className={cx('flex', !phone && 'min-h-full flex-1')}>
      {!phone && <SectionsColumn />}
      <div
        className={cx(
          'min-w-0 flex-1',
          phone ? 'flex flex-col p-4' : 'px-6 py-8 laptop-compact:px-10',
        )}
      >
        {phone && atList ? <SettingsList /> : <Outlet />}
      </div>
    </div>
  );
}

/** From 768 px: the sections and Log out in a column beside the open section. */
function SectionsColumn() {
  return (
    <>
      {/* The column's border runs the page's full height; the list stays in view. */}
      <div className="w-60 shrink-0 self-stretch laptop-compact:w-72 laptop-compact:border-r laptop-compact:border-surface-2">
        <nav
          aria-label="Settings"
          data-testid="W-SETTINGS-NAV"
          className="flex flex-col gap-1 px-3 py-8 laptop-compact:sticky laptop-compact:top-0 laptop-compact:h-dvh laptop-compact:px-4"
        >
          <p className="mb-4 px-3 type-display-m text-text-primary uppercase">Settings</p>
          {SECTIONS.map((item) => (
            <NavLink
              key={item.section}
              to={paths.settings(item.section)}
              data-testid={`W-SETTINGS-NAV.${item.section}`}
              className={({ isActive }) =>
                cx(
                  'flex min-h-12 items-center gap-3 rounded-m px-3 type-label-l transition-colors duration-fast',
                  isActive
                    ? 'bg-surface-2 text-text-primary'
                    : 'text-text-secondary hover:bg-surface-1 hover:text-text-primary',
                )
              }
            >
              <Icon name={item.icon} size={22} />
              {item.label}
            </NavLink>
          ))}
          <LogOutButton className="mt-6 laptop-compact:mt-auto" />
        </nav>
      </div>
    </>
  );
}

/** W-SAFETY-01.settings-phone-list: the sections as rows, Log out on its own card. */
function SettingsList() {
  useDocumentTitle('Settings');
  const me = useCurrentUser();
  return (
    <section data-testid="W-SETTINGS-NAV" className="flex flex-col gap-6">
      {/* "← SETTINGS": back to the cinema, where Settings sits (RR-032). */}
      <div className="flex items-center gap-1">
        <Link
          to={me ? paths.cinema(me.username) : '/'}
          aria-label="Back"
          data-testid="W-SETTINGS-NAV.back"
          className="-ml-3 grid size-11 shrink-0 place-items-center rounded-full text-text-primary hover:bg-surface-2"
        >
          <Icon name="arrow_back" size={24} />
        </Link>
        <h1 className="type-display-m text-text-primary uppercase">Settings</h1>
      </div>
      <ul className="flex flex-col divide-y divide-surface-0 overflow-hidden rounded-l bg-surface-1">
        {SECTIONS.map((item) => (
          <li key={item.section}>
            <Link
              to={paths.settings(item.section)}
              data-testid={`W-SETTINGS-NAV.${item.section}`}
              className="flex min-h-16 items-center gap-4 px-4 type-title-m text-text-primary hover:bg-surface-2"
            >
              <Icon name={item.icon} size={22} className="text-text-secondary" />
              <span className="flex-1">{item.label}</span>
              <Icon name="chevron_right" size={22} className="text-text-secondary" />
            </Link>
          </li>
        ))}
      </ul>
      <div className="overflow-hidden rounded-l bg-surface-1">
        <LogOutButton className="min-h-16 w-full rounded-none px-4" />
      </div>
    </section>
  );
}

function LogOutButton({ className }: { className?: string }) {
  const navigate = useNavigate();
  return (
    <button
      type="button"
      data-testid="W-SETTINGS-NAV.log-out"
      onClick={() => {
        void leaveForHome(navigate).then(logOut);
      }}
      className={cx(
        'flex min-h-12 items-center gap-3 rounded-m px-3 type-label-l text-danger-text hover:bg-surface-2',
        className,
      )}
    >
      <Icon name="logout" size={22} />
      Log out
    </button>
  );
}
