/** TMDB image sizes the app asks for (the only image host in the CSP besides 'self'). */
export type TmdbSize =
  'w92' | 'w154' | 'w185' | 'w342' | 'w500' | 'w780' | 'w1280' | 'h632' | 'original';

/** The address of a TMDB poster, still or profile photo, or `null` without a path. */
export function tmdbImage(path: string | null | undefined, size: TmdbSize): string | null {
  if (!path) return null;
  return `https://image.tmdb.org/t/p/${size}${path.startsWith('/') ? path : `/${path}`}`;
}
