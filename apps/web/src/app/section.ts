/** The main navigation's four entries. */
export type Section = 'home' | 'search' | 'rooms' | 'profile';

const SECTIONS: [path: RegExp, section: Section][] = [
  // W-SYSTEM-05.film-page, W-PERSON-01: films and people are under Search.
  [/^\/(film|person)\//, 'search'],
  // W-SYSTEM-05.movie-night-voting-on-desktop: plans are made in rooms.
  [/^\/(movie-nights|film-events)\//, 'rooms'],
  // W-SOON-01.wall-desktop.
  [/^\/coming-soon$/, 'home'],
  // Settings sits under Profile (RR-032); only the owner makes or edits a list. Whose a list
  // is, only its page knows (`ShellOptions.section`).
  [/^\/(settings|lists\/new|lists\/[^/]+\/edit)(\/|$)/, 'profile'],
];

/**
 * The entry a page belongs to when its address does not start with the entry's own (WID-032,
 * WPR-055), or `null`: then the link's own address decides. `ownCinema`: `/u/<my name>`.
 */
export function sectionOf(pathname: string, ownCinema: string | null): Section | null {
  if (ownCinema && (pathname === ownCinema || pathname.startsWith(`${ownCinema}/`))) {
    return 'profile';
  }
  return SECTIONS.find(([path]) => path.test(pathname))?.[1] ?? null;
}
