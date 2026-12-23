import type { Schemas } from '@solaris/api-types';
import type { PosterFilm } from './PosterCard.tsx';

/** "Notifications, 3 unread", or "Notifications" with nothing new. */
export function bellLabel(count: number | null | undefined) {
  return count ? `Notifications, ${count} unread` : 'Notifications';
}

/** "2 days 4 hours", "3 hours 12 minutes", "12 minutes", "42 seconds": the full words. */
export function countdownWords(ms: number): string {
  if (ms <= 0) return 'now';
  const minute = 60_000;
  const hour = 60 * minute;
  const day = 24 * hour;
  const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`;
  if (ms >= day)
    return [
      plural(Math.floor(ms / day), 'day'),
      plural(Math.floor((ms % day) / hour), 'hour'),
    ].join(' ');
  if (ms >= hour)
    return [
      plural(Math.floor(ms / hour), 'hour'),
      plural(Math.floor((ms % hour) / minute), 'minute'),
    ].join(' ');
  if (ms >= minute) return plural(Math.ceil(ms / minute), 'minute');
  return plural(Math.ceil(ms / 1000), 'second');
}

/** "Past Lives, 2023, watched, rated 4.5": what a poster is read as. */
export function posterLabel(
  film: PosterFilm,
  watched?: boolean,
  myRating?: number | null,
  predicted?: number | null,
) {
  return [
    film.title,
    film.year ?? null,
    watched ? 'watched' : null,
    myRating ? `rated ${myRating}` : null,
    predicted ? `predicted ${predicted.toFixed(1)} stars for you` : null,
  ]
    .filter((part) => part !== null)
    .join(', ');
}

/** The first letters of a name, for an avatar without a photo ("ada" → "A"). */
export function initials(name: string): string {
  return (name.replace(/[^\p{L}\p{N}]/gu, '').slice(0, 1) || '?').toUpperCase();
}

/**
 * A person's own avatar colour (W-CHAT-07, WSO-014), at the lightness and strength of the design's
 * avatars (`oklch(0.52 0.1 h)`): the hue comes from the username, so it is the same on every page
 * and in the app (`apps/mobile/lib/design/user_chip.dart` uses the same sum).
 */
export function avatarColour(name: string): string {
  let hue = 7;
  for (let i = 0; i < name.length; i++) hue = (hue * 31 + name.charCodeAt(i)) & 0xffff;
  return `oklch(0.52 0.1 ${hue % 360})`;
}

type AccountType = Schemas['AccountType'];

/** An account type as a header or tooltip names it ("Film club"). */
export const ACCOUNT_TYPE_NAMES: Record<AccountType, string> = {
  film_club: 'Film club',
  independent_cinema: 'Independent cinema',
  festival: 'Festival',
  critic: 'Critic',
};

/**
 * The tick's tooltip (W-VERIFIED-04): "Verified film club. This account was verified by the
 * Solaris team.", or "Verified account. …" when the answer carries no account type.
 */
export function tickTooltip(accountType?: AccountType | null): string {
  const what = accountType ? ACCOUNT_TYPE_NAMES[accountType].toLowerCase() : 'account';
  return `Verified ${what}. This account was verified by the Solaris team.`;
}
