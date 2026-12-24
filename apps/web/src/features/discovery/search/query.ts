import type { Schemas } from '@solaris/api-types';
import { api } from '../../../api/client.ts';
import { getSession, onSessionChange } from '../../../api/session.ts';
import { paths } from '../../../app/paths.ts';

/** What the results page shows, read from its address (`/search?q=…&genre=18,878&…`). */
export interface SearchQuery {
  q: string;
  genres: number[];
  yearFrom: number | null;
  yearTo: number | null;
  director: number | null;
  actor: number | null;
  /** The order of the films (BG-CAT-03); `relevance` is the default and stays out of the address. */
  sort: Sort;
  view: 'grid' | 'list';
}

export type Sort = 'relevance' | 'newest' | 'rating';

export const SORTS: { value: Sort; label: string }[] = [
  { value: 'relevance', label: 'Relevance' },
  { value: 'newest', label: 'Newest' },
  { value: 'rating', label: 'Highest rated' },
];

const id = (raw: string | null) => (raw && /^\d{1,10}$/.test(raw) ? Number(raw) : null);
const year = (raw: string | null) => (raw && /^\d{4}$/.test(raw) ? Number(raw) : null);

export function readQuery(params: URLSearchParams): SearchQuery {
  const genres = (params.get('genre') ?? '')
    .split(',')
    .map((part) => id(part))
    .filter((genre): genre is number => genre !== null);
  return {
    q: (params.get('q') ?? '').trim().slice(0, 200),
    genres: [...new Set(genres)].slice(0, 10),
    yearFrom: year(params.get('year_from')),
    yearTo: year(params.get('year_to')),
    director: id(params.get('director')),
    actor: id(params.get('actor')),
    sort:
      params.get('sort') === 'newest' || params.get('sort') === 'rating'
        ? (params.get('sort') as Sort)
        : 'relevance',
    view: params.get('view') === 'list' ? 'list' : 'grid',
  };
}

/** The address of a query, its parts always in the same order. */
export function writeQuery(query: SearchQuery): string {
  const params = filterParams(query);
  if (query.view === 'list') params.set('view', 'list');
  const search = encode(params);
  return search ? `${paths.search()}?${search}` : paths.search();
}

/** The genre list keeps its commas readable (`genre=18,878`). */
const encode = (params: URLSearchParams) => params.toString().replace(/%2C/g, ',');

function filterParams(query: SearchQuery): URLSearchParams {
  const params = new URLSearchParams();
  if (query.q) params.set('q', query.q);
  if (query.genres.length) params.set('genre', query.genres.join(','));
  if (query.yearFrom !== null) params.set('year_from', String(query.yearFrom));
  if (query.yearTo !== null) params.set('year_to', String(query.yearTo));
  if (query.director !== null) params.set('director', String(query.director));
  if (query.actor !== null) params.set('actor', String(query.actor));
  if (query.sort !== 'relevance') params.set('sort', query.sort);
  return params;
}

/** How many filters narrow the films (the words are not a filter). */
export function filterCount(query: SearchQuery): number {
  return (
    query.genres.length +
    (query.yearFrom !== null || query.yearTo !== null ? 1 : 0) +
    (query.director !== null ? 1 : 0) +
    (query.actor !== null ? 1 : 0)
  );
}

export const withoutFilters = (query: SearchQuery): SearchQuery => ({
  ...query,
  genres: [],
  yearFrom: null,
  yearTo: null,
  director: null,
  actor: null,
});

/** `GET /api/films?…&page=n`: the films of a query. */
export function filmsPath(query: SearchQuery, page: number): string {
  const params = filterParams(query);
  // Several genre chips mean "any of them" (BG-CAT-04, UI-117); one genre is the same either way.
  if (query.genres.length > 1) params.set('genre_match', 'any');
  params.set('page', String(page));
  return `/api/films?${encode(params)}`;
}

export type FilmCards = Schemas['FilmCardsDto'];

/** `GET /api/films?q=` page 1, for the dropdown. */
export function searchFilms(text: string, signal: AbortSignal) {
  return api<FilmCards>(`/api/films?q=${encodeURIComponent(text)}`, { signal });
}

/** The oldest year a film can have, and the last one the catalogue can know. */
export const FIRST_YEAR = 1874;
export const lastYear = () => new Date().getFullYear() + 5;

/** What is wrong with a year range, or `null`. */
export function yearProblem(from: number | null, to: number | null): string | null {
  const max = lastYear();
  for (const value of [from, to]) {
    if (value !== null && (value < FIRST_YEAR || value > max)) {
      return `Use a year between ${FIRST_YEAR} and ${max}.`;
    }
  }
  if (from !== null && to !== null && from > to)
    return 'The first year must not be after the last.';
  return null;
}

/** `2000–2010`, `From 2000`, `Until 2010` or `2010` for one year. */
export function yearLabel(from: number | null, to: number | null): string | null {
  if (from !== null && to !== null) return from === to ? String(from) : `${from}–${to}`;
  if (from !== null) return `From ${from}`;
  if (to !== null) return `Until ${to}`;
  return null;
}

const RECENT_KEY = 'solaris.search.recent';
const RECENT_MAX = 5;

/** The last searches on this device, newest first (only the words, never results). */
export function recentSearches(): string[] {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(RECENT_KEY) ?? '[]');
    return Array.isArray(stored)
      ? stored.filter((item): item is string => typeof item === 'string').slice(0, RECENT_MAX)
      : [];
  } catch {
    return [];
  }
}

export function rememberSearch(text: string): string[] {
  const words = text.trim().slice(0, 200);
  if (!words) return recentSearches();
  const next = [words, ...recentSearches().filter((item) => item !== words)].slice(0, RECENT_MAX);
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    // Storage full or blocked: the search still works without the history.
  }
  return next;
}

export function forgetSearch(text: string): string[] {
  const next = recentSearches().filter((item) => item !== text);
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    // As above.
  }
  return next;
}

// The searches belong to whoever made them, under one key on this device: leaving the account
// (logout here or in another tab, suspension) forgets them, so the next user does not see them.
// A refreshed session or a guest's page load keeps them.
let signedIn = getSession().status === 'authenticated';
onSessionChange(() => {
  const now = getSession().status === 'authenticated';
  if (signedIn && !now) {
    try {
      localStorage.removeItem(RECENT_KEY);
    } catch {
      // Storage blocked: there is nothing stored to forget.
    }
  }
  signedIn = now;
});

/** `/search?q=…` for some words. */
export const searchFor = (words: string) =>
  `${paths.search()}?${new URLSearchParams({ q: words.trim() })}`;

/** The genres shown as suggestions, in this order when the catalogue has them. */
export const SUGGESTED_GENRES = ['Drama', 'Comedy', 'Thriller', 'Animation', 'Documentary'];

export type Genre = Schemas['GenreDto'];
