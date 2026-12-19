/**
 * The countries "Where to watch" supports: `SUPPORTED_COUNTRIES` in
 * `crates/identity/src/domain.rs` (#86). Turkey first, as the default; then by name. Names are
 * written here, not taken from `Intl`, which now says "Türkiye" where the design says "Turkey".
 */
export const COUNTRIES: [code: string, name: string][] = [
  ['TR', 'Turkey'],
  ['FR', 'France'],
  ['DE', 'Germany'],
  ['IT', 'Italy'],
  ['NL', 'Netherlands'],
  ['ES', 'Spain'],
  ['GB', 'United Kingdom'],
  ['US', 'United States'],
];

/** The country of guests and of every new account (FR-05.10). */
export const DEFAULT_COUNTRY = 'TR';

/** The name of a country code, or the code itself when a newer server sends an unknown one. */
export function countryName(code: string): string {
  return COUNTRIES.find(([known]) => known === code)?.[1] ?? code;
}
