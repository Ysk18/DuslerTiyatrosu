/** The pick turns among this many films at the head of the list. */
const PICKED_FROM = 10;

/**
 * The film of the day from For you: another one every day of the viewer's calendar, the same
 * all day while the list stays the same. The app counts alike (`pickOfDay` in `home_pick.dart`).
 */
export function pickOfDay<T>(films: T[], now: Date): T | undefined {
  const day = Math.round(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) / 86_400_000);
  return films[day % Math.min(films.length, PICKED_FROM)];
}
