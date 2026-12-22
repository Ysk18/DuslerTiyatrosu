import type { Schemas } from '@solaris/api-types';
import { createContext, useContext, useState, type Dispatch, type SetStateAction } from 'react';
import { api } from '../../api/client.ts';
import { useCurrentUser } from '../../api/session.ts';
import { type Load, messageOf } from './load.ts';
import { paths, when } from './moderationData.ts';

export type ModerationSettings = Schemas['ModerationSettings'];

interface SettingsState {
  /** Flag-only mode as the server last answered it (W-MOD-08). */
  settings: Load<ModerationSettings>;
  /** The mode as the page shows it: the last change an Admin made here, else `settings`. */
  shown: ModerationSettings | null;
  /** The mode after an Admin changed it, so every part of the page shows the new one. */
  changed: Dispatch<SetStateAction<ModerationSettings | null>>;
  reload: (quiet?: boolean) => void;
}

export const SettingsContext = createContext<SettingsState | null>(null);

/** Flag-only mode for the staff pages, loaded once by `StaffLayout`. */
export function useModerationSettings(): SettingsState {
  const state = useContext(SettingsContext);
  if (!state) throw new Error('useModerationSettings outside StaffLayout');
  return state;
}

/**
 * Turns flag-only mode on or off for an Admin (FR-15.2, `PUT /api/moderation/settings`). The new
 * mode reaches the whole page through `StaffLayout`. `admin` is only for showing controls:
 * the server checks the role.
 */
export function useFlagOnly() {
  const { changed } = useModerationSettings();
  const admin = useCurrentUser()?.role === 'admin';
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  async function set(flagOnly: boolean): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      changed(
        await api<ModerationSettings>(paths.settings, {
          method: 'PUT',
          body: { flag_only: flagOnly },
        }),
      );
      return true;
    } catch (failure) {
      setError(messageOf(failure));
      return false;
    } finally {
      setBusy(false);
    }
  }
  return { admin, busy, error, set };
}

/** "Turned on by burak · 14 Nov 2026, 10:20", or nothing before anyone changed the mode. */
export function changedBy(settings: ModerationSettings, verb: string): string | null {
  if (!settings.changed_by_name || !settings.changed_at) return null;
  return `${verb} by ${settings.changed_by_name} · ${when(settings.changed_at)}`;
}
