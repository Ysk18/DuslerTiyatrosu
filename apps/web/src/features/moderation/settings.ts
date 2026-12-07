import type { Schemas } from '@solaris/api-types';
import { createContext, useContext, type Dispatch, type SetStateAction } from 'react';
import type { Load } from './data.ts';

export type ModerationSettings = Schemas['ModerationSettings'];

interface SettingsState {
  /** Flag-only mode as the server last answered it (W-MOD-08). */
  settings: Load<ModerationSettings>;
  /** The mode after an Admin changed it, so every part of the page shows the new one. */
  changed: Dispatch<SetStateAction<ModerationSettings | null>>;
  reload: () => void;
}

export const SettingsContext = createContext<SettingsState | null>(null);

/** Flag-only mode for the moderation pages, loaded once by `ModerationLayout`. */
export function useModerationSettings(): SettingsState {
  const state = useContext(SettingsContext);
  if (!state) throw new Error('useModerationSettings outside ModerationLayout');
  return state;
}
