import { createContext, type ReactNode, useContext, useEffect } from 'react';
import type { Section } from './section.ts';

/**
 * What a page may change in the shell (C-WEB-SHELL) while it is open:
 * - `sidebar: 'collapsed'`: the 72 px sidebar even on wide screens (settings, chat);
 * - `topBar: false`: no top bar on any width, the phone and tablet app bar included (settings
 *   from 1024 px, the film and person pages draw their own header; under 1024 px settings keeps
 *   the app bar, RR-032); guests keep the guest top bar (Log in).
 *   From 1024 px the bell and the account menu move to the sidebar's foot;
 * - `bleed: true`: content to the edges, no padding (film backdrop); `bleed: 'full'` also lifts
 *   the 1440 px cap, so the page fills any width (the rooms page's panes at 1600);
 * - `staffNav`: the admin or moderation sub-navigation, shown in the sidebar under Staff;
 * - `bare: true`: no shell at all, only the page (the admin desktop gate, W-SYSTEM-04);
 * - `appBar`: the phone and tablet app bar of a pushed page: its `title` instead of the
 *   wordmark, Back to `backTo` (history back without it) and its own `actions` before the bell;
 * - `topBarAction`: a button in the desktop top bar, before the bell ("Log a film", W-DIARY-03);
 * - `fit: true`: the page fills exactly the window's height left under the shell's bars and
 *   banners (offline, reconnecting) and scrolls inside itself (the rooms page, RR-013).
 * - `section`: the main navigation entry the page belongs to, when its address does not say
 *   (`'profile'` on the owner's own list, W-LISTS-03).
 */
export interface ShellOptions {
  sidebar?: 'auto' | 'collapsed';
  topBar?: boolean;
  bleed?: boolean | 'full';
  staffNav?: ReactNode;
  bare?: boolean;
  appBar?: { title?: string; backTo?: string; actions?: ReactNode };
  topBarAction?: ReactNode;
  fit?: boolean;
  section?: Section;
}

export const ShellOptionsContext = createContext<(options: ShellOptions | null) => void>(() => {});

/**
 * Sets the shell's options while the calling page is mounted (pass a stable object:
 * define it outside the component or memoise it).
 */
export function useShellOptions(options: ShellOptions) {
  const set = useContext(ShellOptionsContext);
  useEffect(() => {
    set(options);
    return () => set(null);
  }, [set, options]);
}
