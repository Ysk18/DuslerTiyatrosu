import { Link, NavLink } from 'react-router';
import Icon from '../design/Icon.tsx';
import { badge, sectionName, sectionsOf } from './sections.ts';

const row =
  'flex items-center gap-3.5 rounded-m px-3 font-semibold hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-accent-text max-xl:justify-center';

/**
 * The sidebar from 1024 px (C-WEB-SHELL): icons only up to 1279 px, with the names as tooltips. The
 * staff pages are for staff only and open in a new tab. The logo above it belongs to the header.
 */
export default function SideNav({
  username,
  role,
  unread,
}: {
  username: string;
  role: string;
  unread: number;
}) {
  return (
    <nav
      aria-label="Main"
      data-testid="W-SYSTEM-05.sidebar"
      className="sticky top-0 flex h-screen w-[72px] shrink-0 flex-col gap-1 overflow-y-auto border-r border-surface-3 bg-[#110D0D] px-3 pt-[76px] pb-4 max-lg:hidden xl:w-[232px]"
    >
      {sectionsOf(username).map(({ to, label, icon, testId }) => (
        <NavLink
          key={testId}
          to={to}
          end={to === '/'}
          title={label}
          aria-label={sectionName(label, unread)}
          data-testid={`W-SYSTEM-05.side-${testId}`}
          className={`${row} relative h-12 text-[15px] text-secondary aria-[current=page]:bg-surface-3 aria-[current=page]:text-primary`}
        >
          {({ isActive }) => (
            <>
              <Icon name={isActive ? `${icon}-fill` : icon} />
              <span className="flex-1 max-xl:sr-only">{label}</span>
              {label === 'Rooms' && unread > 0 && (
                <span className="h-5 min-w-5 rounded-full bg-accent-fill px-1.5 text-center font-mono text-[11px] leading-5 font-semibold text-accent-on-fill max-xl:absolute max-xl:top-1 max-xl:right-1 max-xl:h-4 max-xl:min-w-4 max-xl:px-1 max-xl:text-[10px] max-xl:leading-4">
                  {badge(unread)}
                </span>
              )}
            </>
          )}
        </NavLink>
      ))}
      {(role === 'admin' || role === 'moderator') && (
        <>
          <hr className="mx-1 my-3 border-surface-3" />
          <p
            aria-hidden="true"
            className="px-3 pb-1 font-mono text-[10px] font-medium tracking-widest text-tertiary max-xl:hidden"
          >
            STAFF
          </p>
          {role === 'admin' && <StaffLink to="/admin" label="Admin" icon="admin_panel_settings" />}
          <StaffLink to="/moderation" label="Moderation" icon="shield" />
        </>
      )}
      <p
        aria-hidden="true"
        className="mt-auto px-3 pt-4 font-mono text-[10px] font-medium text-outline-strong max-xl:hidden"
      >
        / SEARCH · ESC CLOSE
      </p>
    </nav>
  );
}

function StaffLink({
  to,
  label,
  icon,
}: {
  to: string;
  label: string;
  icon: 'admin_panel_settings' | 'shield';
}) {
  return (
    <Link
      to={to}
      target="_blank"
      title={label}
      data-testid={`W-SYSTEM-05.${label.toLowerCase()}`}
      className={`${row} h-11 text-sm text-secondary`}
    >
      <Icon name={icon} className="size-[22px]" />
      <span className="flex-1 max-xl:sr-only">{label}</span>
      <Icon name="open_in_new" className="size-4 text-tertiary max-xl:hidden" />
    </Link>
  );
}
