/** TMDB poster in the size of a card tile; `null` without a stored poster. */
export function posterUrl(path: string | null | undefined): string | null {
  return path ? `https://image.tmdb.org/t/p/w185${path}` : null;
}
