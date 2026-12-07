import { useState } from 'react';
import { NavLink, Outlet } from 'react-router';
import { useLoad, type Load } from './data.ts';
import { SettingsContext, type ModerationSettings } from './settings.ts';

const LINKS: [string, string, boolean][] = [
  ['/moderation', 'Queue', true],
  ['/moderation/words', 'Word lists', false],
  ['/moderation/domains', 'Blocked domains', false],
  ['/moderation/settings', 'Settings', false],
];

/**
 * The moderation pages (WBS-15.2) with their staff navigation: Queue, Word lists, Blocked
 * domains, Settings. The navigation shows only once the server answered the mode, which only
 * staff can read, so it never tells anyone else these pages exist.
 */
export default function ModerationLayout() {
  const [loaded, reload] = useLoad<ModerationSettings>('/api/moderation/settings');
  const [changed, setChanged] = useState<ModerationSettings | null>(null);
  const settings: Load<ModerationSettings> =
    loaded.kind === 'ready' && changed ? { kind: 'ready', data: changed } : loaded;
  const staff = settings.kind === 'ready';
  return (
    <SettingsContext.Provider
      value={{
        settings,
        changed: setChanged,
        reload: () => {
          setChanged(null);
          reload();
        },
      }}
    >
      {staff && (
        <nav aria-label="Moderation" className="border-b border-neutral-800 pt-4">
          <ul className="flex flex-wrap gap-1">
            {LINKS.map(([to, label, end]) => (
              <li key={to}>
                <NavLink
                  to={to}
                  end={end}
                  className="block rounded-t px-3 py-2 text-sm text-neutral-300 hover:bg-neutral-800 aria-[current=page]:bg-neutral-800 aria-[current=page]:font-semibold aria-[current=page]:text-neutral-100 aria-[current=page]:shadow-[inset_0_-2px_0_var(--color-rose-600)]"
                >
                  {label}
                </NavLink>
              </li>
            ))}
          </ul>
        </nav>
      )}
      <Outlet />
    </SettingsContext.Provider>
  );
}
