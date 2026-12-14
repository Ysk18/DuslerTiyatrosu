import { useState } from 'react';
import { Link, NavLink, Outlet } from 'react-router';
import { useCurrentUser } from '../../api/session.ts';
import { CrumbsContext } from './crumbs.ts';

const linkStyle = ({ isActive }: { isActive: boolean }) =>
  `flex h-10 items-center rounded-lg px-3 text-sm focus-visible:outline-2 focus-visible:outline-rose-400 ${
    isActive
      ? 'bg-neutral-800 font-semibold text-neutral-100 shadow-[inset_3px_0_0_#B3202B]'
      : 'text-neutral-300 hover:bg-neutral-900'
  }`;

/**
 * The staff area around every admin page (design "Projection booth", W-ADMIN-01…08): the staff
 * navigation (Admin: Statistics, Users, Verification requests; Moderation next to it, #141), the breadcrumb, the
 * "actions are logged" note and Back to Solaris. No motion, no velvet: a work room.
 */
export default function AdminLayout() {
  const me = useCurrentUser();
  const [crumbs, setCrumbs] = useState<string[]>([]);
  const trail = ['Admin', ...crumbs];

  return (
    <CrumbsContext value={setCrumbs}>
      <div className="flex flex-1 gap-6 py-6">
        <nav aria-label="Staff" className="flex w-56 flex-none flex-col gap-1">
          <span className="px-3 pb-1 font-mono text-[10px] tracking-widest text-neutral-400">
            STAFF
          </span>
          <span className="px-3 py-2 text-sm font-semibold">Admin</span>
          <div className="flex flex-col gap-0.5 pl-4">
            <NavLink to="/admin" end className={linkStyle}>
              Statistics
            </NavLink>
            <NavLink to="/admin/users" className={linkStyle}>
              Users
            </NavLink>
            <NavLink to="/admin/verification" className={linkStyle}>
              Verification requests
            </NavLink>
          </div>
          <Link
            to="/moderation"
            className="mt-1 flex h-10 items-center rounded-lg px-3 text-sm font-semibold hover:bg-neutral-900 focus-visible:outline-2 focus-visible:outline-rose-400"
          >
            Moderation
          </Link>
          {me && (
            <div className="mt-6 flex flex-col rounded-lg bg-neutral-900 px-3 py-2">
              <span className="text-sm font-semibold">@{me.username}</span>
              <span className="font-mono text-[10px] text-neutral-300">ADMIN</span>
            </div>
          )}
        </nav>
        <div className="flex min-w-0 flex-1 flex-col gap-4">
          <div className="flex h-12 items-center gap-3 border-b border-neutral-800">
            <nav aria-label="Breadcrumb" className="text-sm text-neutral-300">
              <ol className="flex items-center gap-2">
                {trail.map((crumb, index) => (
                  <li key={`${index}-${crumb}`} className="flex items-center gap-2">
                    {index > 0 && <span aria-hidden="true">›</span>}
                    <span
                      aria-current={index === trail.length - 1 ? 'page' : undefined}
                      className={
                        index === trail.length - 1 ? 'font-semibold text-neutral-100' : undefined
                      }
                    >
                      {crumb}
                    </span>
                  </li>
                ))}
              </ol>
            </nav>
            <span className="flex-1" />
            <span className="rounded-md border border-neutral-700 px-2 py-1 font-mono text-[11px] text-neutral-300">
              Staff area · actions are logged
            </span>
            <Link to="/" className="text-sm font-semibold text-neutral-300 hover:text-neutral-100">
              Back to Solaris
            </Link>
          </div>
          <Outlet />
        </div>
      </div>
    </CrumbsContext>
  );
}
