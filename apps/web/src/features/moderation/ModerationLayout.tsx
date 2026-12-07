import { useState } from 'react';
import { NavLink, Outlet } from 'react-router';
import { buttonStyles, useLoad, type Load } from './data.ts';
import { changedBy, SettingsContext, useFlagOnly, type ModerationSettings } from './settings.ts';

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
      {settings.kind === 'ready' && settings.data.flag_only && (
        <FlagOnlyBanner settings={settings.data} />
      )}
      <Outlet />
    </SettingsContext.Provider>
  );
}

/**
 * C-BANNER (flag-only mode, W-MOD-01.flag-only-mode-on, W-MOD-08.on-banner): across every
 * moderation page while the mode is on. Admins get Turn off.
 */
function FlagOnlyBanner({ settings }: { settings: ModerationSettings }) {
  const { admin, busy, error, set } = useFlagOnly();
  const by = changedBy(settings, 'Turned on');
  return (
    <div
      role="status"
      data-testid="C-BANNER.flag-only"
      className="mt-4 flex flex-wrap items-center gap-3 rounded-lg border border-amber-800 bg-amber-950 px-4 py-3 text-sm"
    >
      <p className="flex-1">
        <b>Flag-only mode is on.</b> Nothing is refused: content with blocked words, blocked domains
        or insecure links is published and flagged to this queue.
        {by && <span className="text-amber-200"> {by}</span>}
      </p>
      {admin && (
        <button
          type="button"
          data-testid="C-BANNER.flag-only.turn-off"
          className={buttonStyles.secondary}
          disabled={busy}
          onClick={() => set(false)}
        >
          Turn off
        </button>
      )}
      {error && (
        <p role="alert" className="w-full text-orange-300">
          {error}
        </p>
      )}
    </div>
  );
}
