import { NavLink } from 'react-router';
import Icon from '../design/Icon.tsx';
import { badge, sectionName, sectionsOf } from './sections.ts';

/** The sections at the bottom of the screen below 1024 px, as in the app (C-BOTTOM-NAV). */
export default function BottomNav({ username, unread }: { username: string; unread: number }) {
  return (
    <nav
      aria-label="Sections"
      data-testid="C-BOTTOM-NAV"
      className="fixed inset-x-0 bottom-0 z-10 flex justify-center border-t border-outline-subtle bg-surface-1 pb-[env(safe-area-inset-bottom)] lg:hidden"
    >
      <div className="flex h-[71px] max-w-[560px] flex-1">
        {sectionsOf(username).map(({ to, label, icon, testId }) => (
          <NavLink
            key={testId}
            to={to}
            end={to === '/'}
            aria-label={sectionName(label, unread)}
            data-testid={`C-BOTTOM-NAV.${testId}`}
            className="group relative flex flex-1 flex-col items-center justify-center gap-0.5 text-xs font-semibold text-tertiary focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent-text aria-[current=page]:text-primary"
          >
            {({ isActive }) => (
              <>
                <span
                  aria-hidden="true"
                  className="absolute top-0 hidden h-[3px] w-7 rounded-b-[3px] bg-accent-fill group-aria-[current=page]:block"
                />
                <Icon name={isActive ? `${icon}-fill` : icon} />
                {label === 'Rooms' && unread > 0 && (
                  <span className="absolute top-2 left-1/2 ml-1 h-4 min-w-4 rounded-full bg-accent-fill px-1 text-center font-mono text-[10px] leading-4 font-semibold text-accent-on-fill">
                    {badge(unread)}
                  </span>
                )}
                {label}
              </>
            )}
          </NavLink>
        ))}
      </div>
    </nav>
  );
}
