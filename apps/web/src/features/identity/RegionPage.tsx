import type { Schemas } from '@solaris/api-types';
import { useCallback, useState } from 'react';
import { api } from '../../api/client.ts';
import { setUser, useCurrentUser } from '../../api/session.ts';
import { copy } from './rules.ts';
import Toast from './Toast.tsx';

/**
 * The countries "Where to watch" supports: `SUPPORTED_COUNTRIES` in
 * `crates/identity/src/domain.rs` (#86). Turkey first, as the default; then by name. Names are
 * written here, not taken from `Intl`, which now says "Türkiye" where the design says "Turkey".
 */
const COUNTRIES: [code: string, name: string][] = [
  ['TR', 'Turkey'],
  ['FR', 'France'],
  ['DE', 'Germany'],
  ['IT', 'Italy'],
  ['NL', 'Netherlands'],
  ['ES', 'Spain'],
  ['GB', 'United Kingdom'],
  ['US', 'United States'],
];
const DEFAULT_COUNTRY = 'TR';

/**
 * W-SETTINGS-01 · Region: the country of "Where to watch" (FR-05.10), saved as soon as it is
 * chosen (`PATCH /api/users/me/country`).
 */
export default function RegionPage() {
  const me = useCurrentUser();
  const [choice, setChoice] = useState(me?.country ?? DEFAULT_COUNTRY);
  const [failed, setFailed] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const clearSaved = useCallback(() => setSaved(false), []);

  async function save(country: string) {
    setFailed(false);
    setSaving(true);
    try {
      setUser(
        await api<Schemas['Me']>('/api/users/me/country', { method: 'PATCH', body: { country } }),
      );
      setSaved(true);
    } catch {
      setFailed(true);
    } finally {
      setSaving(false);
    }
  }

  // An unknown code from a newer server is still shown, not silently replaced.
  const options = COUNTRIES.some(([code]) => code === choice)
    ? COUNTRIES
    : [...COUNTRIES, [choice, choice] as [string, string]];

  return (
    <section data-testid="W-SETTINGS-01" className="flex flex-col gap-6">
      <h1 className="text-4xl font-extrabold uppercase">Region</h1>
      <p className="text-neutral-300">
        Your country decides what "Where to watch" shows on every film page.
      </p>
      <div className="flex max-w-sm flex-col gap-1.5">
        <label htmlFor="region-country" className="text-sm font-semibold text-neutral-200">
          Country
        </label>
        <select
          id="region-country"
          data-testid="W-SETTINGS-01.country"
          value={choice}
          disabled={saving}
          onChange={(event) => {
            setChoice(event.target.value);
            void save(event.target.value);
          }}
          className="h-12 rounded-xl border border-neutral-600 bg-neutral-900 px-3 text-neutral-100 focus:border-rose-400 focus:outline-none focus:ring-2 focus:ring-rose-400/30"
        >
          {options.map(([code, name]) => (
            <option key={code} value={code}>
              {code === DEFAULT_COUNTRY ? `${name} (default)` : name}
            </option>
          ))}
        </select>
      </div>
      {failed && (
        <div role="alert" className="flex flex-wrap items-center gap-3 text-sm text-orange-300">
          {copy.saveFailed}
          <button
            type="button"
            data-testid="W-SETTINGS-01.try-again"
            onClick={() => void save(choice)}
            className="font-semibold underline underline-offset-4"
          >
            Try again
          </button>
        </div>
      )}
      {saved && <Toast testId="W-SETTINGS-01.toast" message="Saved." onDone={clearSaved} />}
    </section>
  );
}
