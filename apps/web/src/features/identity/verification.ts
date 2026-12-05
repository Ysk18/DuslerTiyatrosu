import type { Schemas } from '@solaris/api-types';

type AccountType = Schemas['AccountType'];

/** The four kinds of account (FR-03.1), with the design's texts. */
export const ACCOUNT_TYPES: { value: AccountType; label: string; description: string }[] = [
  {
    value: 'film_club',
    label: 'Film club',
    description: 'Student and community clubs that screen and discuss films.',
  },
  {
    value: 'independent_cinema',
    label: 'Independent cinema',
    description: 'Cinemas and screening venues with their own programme.',
  },
  {
    value: 'festival',
    label: 'Festival',
    description: 'Film festivals and their programming teams.',
  },
  {
    value: 'critic',
    label: 'Critic',
    description: 'Critics who publish reviews in print, online or on air.',
  },
];

export const accountTypeLabel = (type: AccountType) =>
  ACCOUNT_TYPES.find((entry) => entry.value === type)?.label ?? type;

/** "13 Nov 2026", in UTC so a date never shifts by a day across time zones. */
export const shortDate = (iso: string) =>
  new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    timeZone: 'UTC',
  }).format(new Date(iso));
