import type { Schemas } from '@solaris/api-types';

type AccountType = Schemas['AccountType'];

/** The four kinds of account (FR-03.1), with the design's texts. */
export const ACCOUNT_TYPES: {
  value: AccountType;
  label: string;
  description: string;
  icon: string;
  testId: string;
}[] = [
  {
    value: 'film_club',
    label: 'Film club',
    description: 'Student and community clubs that screen and discuss films.',
    icon: 'groups',
    testId: 'film-club',
  },
  {
    value: 'independent_cinema',
    label: 'Independent cinema',
    description: 'Cinemas and screening venues with their own programme.',
    icon: 'theaters',
    testId: 'independent-cinema',
  },
  {
    value: 'festival',
    label: 'Festival',
    description: 'Film festivals and their programming teams.',
    icon: 'festival',
    testId: 'festival',
  },
  {
    value: 'critic',
    label: 'Critic',
    description: 'Critics who publish reviews in print, online or on air.',
    icon: 'edit_note',
    testId: 'critic',
  },
];

export const accountTypeLabel = (type: AccountType) =>
  ACCOUNT_TYPES.find((entry) => entry.value === type)?.label ?? type;

/**
 * The description's length, in characters after trimming, as the contract's `ApplicationForm`
 * says (BG-SOC-06: 20–500 on both apps and the server; W-VERIFIED-02 counts "82 / 500").
 */
export const DESCRIPTION_MIN = 20;
export const DESCRIPTION_LIMIT = 500;

/** The form's errors (copy.md, VERIFIED). */
export const DESCRIPTION_MISSING = 'Tell us a little about the account. This field is required.';
export const DESCRIPTION_SHORT = `Tell us a little about the account, in at least ${DESCRIPTION_MIN} characters.`;
export const LINK_INVALID = 'Enter a full web address, like https://example.com';
export const LINK_INSECURE = 'Use a secure https:// link';

/** The contract's limit of the link, in characters. */
const LINK_LIMIT = 500;

/** Whether the link is longer than the contract allows. */
export const linkTooLong = (link: string) => [...link].length > LINK_LIMIT;

/** Whether the description is shorter than the contract allows (characters, after trimming). */
export const descriptionTooShort = (description: string) =>
  [...description.trim()].length < DESCRIPTION_MIN;

/** Whether the description is longer than the contract allows (characters, not UTF-16 units). */
export const descriptionTooLong = (description: string) =>
  [...description.trim()].length > DESCRIPTION_LIMIT;

/**
 * The link as it is sent: `https://` in front when no scheme was typed (UI-151), or `null`
 * when it is not a web address with a host that has a dot.
 */
export function normalisedLink(text: string): string | null {
  const trimmed = text.trim();
  if (!trimmed || /\s/.test(trimmed)) return null;
  const withScheme = /^[a-z][a-z0-9+.-]*:\/\//i.test(trimmed) ? trimmed : `https://${trimmed}`;
  try {
    const url = new URL(withScheme);
    if (url.protocol !== 'https:' && url.protocol !== 'http:') return null;
    if (!url.hostname.includes('.')) return null;
    return withScheme;
  } catch {
    return null;
  }
}

/**
 * The server's refusal of the form with `link` (422) in the page's words, under the field it is about: its
 * own sentences are for developers (WDI-012). `null` for a refusal the page has no words for.
 */
export function refusalOf(
  message: string,
  link: string,
): { description?: string; link?: string } | null {
  if (/blocked/i.test(message)) return { link: 'This site is blocked' };
  // One sentence for a wrong address and for one that is too long, which has no words here yet.
  if (/^link\b/i.test(message) && linkTooLong(link)) return null;
  if (/address/i.test(message)) return { link: LINK_INVALID };
  if (/link|url|https/i.test(message)) return { link: LINK_INSECURE };
  // Only the length: "must not contain control characters" is about something else.
  if (/^description\b.*\d.*characters/i.test(message)) return { description: DESCRIPTION_SHORT };
  return null;
}

/** "kadikoyfilmclub.org" for "https://kadikoyfilmclub.org/": the link as it is shown. */
export const shownLink = (link: string) => link.replace(/^https?:\/\//, '').replace(/\/$/, '');
