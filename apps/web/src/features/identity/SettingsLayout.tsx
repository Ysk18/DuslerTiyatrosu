import { NavLink, Outlet } from 'react-router';

const SECTIONS = [
  { to: '/settings/account', label: 'Account' },
  { to: '/settings/privacy', label: 'Privacy' },
  { to: '/settings/blocked', label: 'Blocked users' },
  { to: '/settings/verified', label: 'Verified account' },
  { to: '/settings/region', label: 'Region' },
];

/**
 * Settings: the sections on the left on wide screens, above the section on phones (the design's
 * list → detail on phone is a later refinement). Only the sections built so far are listed.
 */
export default function SettingsLayout() {
  return (
    <div className="flex flex-1 flex-col gap-6 py-8 md:flex-row">
      <nav aria-label="Settings" className="flex shrink-0 flex-col gap-1 md:w-60">
        <p className="mb-2 text-2xl font-extrabold uppercase">Settings</p>
        <ul className="flex gap-1 overflow-x-auto md:flex-col">
          {SECTIONS.map((section) => (
            <li key={section.to}>
              <NavLink
                to={section.to}
                className={({ isActive }) =>
                  `block rounded-lg whitespace-nowrap px-3 py-2 font-medium hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400 ${
                    isActive ? 'bg-neutral-800 text-neutral-100' : 'text-neutral-300'
                  }`
                }
              >
                {section.label}
              </NavLink>
            </li>
          ))}
        </ul>
      </nav>
      <div className="max-w-3xl flex-1">
        <Outlet />
      </div>
    </div>
  );
}
