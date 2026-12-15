import type { IconName } from '../design/iconPaths.ts';

export interface Section {
  to: string;
  label: string;
  /** Also the name of the filled icon, `<icon>-fill`, for the open section. */
  icon: Extract<IconName, 'home' | 'search' | 'forum' | 'person'>;
  testId: string;
}

/** The four top-level pages of a member, in the sidebar and the bottom bar (W-SYSTEM-05). */
export function sectionsOf(username: string): Section[] {
  return [
    { to: '/', label: 'Home', icon: 'home', testId: 'home' },
    { to: '/search', label: 'Search', icon: 'search', testId: 'search' },
    { to: '/rooms', label: 'Rooms', icon: 'forum', testId: 'rooms' },
    { to: cinemaPath(username), label: 'Profile', icon: 'person', testId: 'profile' },
  ];
}

export const cinemaPath = (username: string) => `/u/${encodeURIComponent(username)}`;

/** The accessible name of a section; Rooms says how many messages are unread. */
export const sectionName = (label: string, unread: number) =>
  label === 'Rooms' && unread > 0 ? `Rooms, ${unread} unread` : undefined;

export const badge = (unread: number) => (unread > 99 ? '99+' : unread);
