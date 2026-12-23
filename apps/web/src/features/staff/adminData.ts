import type { Schemas } from '@solaris/api-types';
import { ApiError } from '../../api/errors.ts';

export type AdminUser = Schemas['AdminUser'];
export type UserRole = Schemas['UserRole'];
export type HistoryEntry = Schemas['HistoryEntry'];
export type Decider = Schemas['Decider'];
export type Application = Schemas['Application'];

export const ROLES: UserRole[] = ['user', 'moderator', 'admin'];
export const ROLE_LABELS: Record<UserRole, string> = {
  user: 'User',
  moderator: 'Moderator',
  admin: 'Admin',
};

export const PAGE_SIZES = [25, 50, 100] as const;

/** The user list's filters as the address holds them (W-ADMIN-02). Defaults are left out. */
export interface UserQuery {
  q: string;
  role: UserRole | null;
  verified: boolean | null;
  status: Schemas['UserStatus'] | null;
  sort: Schemas['RegisteredSort'];
  page: number;
  perPage: number;
}

/**
 * Reads the list's filters from the address, dropping any value the API would refuse (`422`):
 * a hand-edited or old link still shows a list.
 */
export function readQuery(params: URLSearchParams): UserQuery {
  const role = params.get('role');
  const verified = params.get('verified');
  const status = params.get('status');
  const page = Number(params.get('page'));
  const perPage = Number(params.get('per_page'));
  return {
    q: (params.get('q') ?? '').trim().slice(0, 254),
    role: ROLES.includes(role as UserRole) ? (role as UserRole) : null,
    verified: verified === 'true' ? true : verified === 'false' ? false : null,
    status: status === 'active' || status === 'suspended' ? status : null,
    sort: params.get('sort') === 'oldest' ? 'oldest' : 'newest',
    page: Number.isInteger(page) && page >= 1 && page <= 10_000 ? page : 1,
    perPage: (PAGE_SIZES as readonly number[]).includes(perPage) ? perPage : 25,
  };
}

/** The address of a query: only what differs from the defaults. */
export function queryParams(query: UserQuery): URLSearchParams {
  const params = new URLSearchParams();
  if (query.q) params.set('q', query.q);
  if (query.role) params.set('role', query.role);
  if (query.verified !== null) params.set('verified', String(query.verified));
  if (query.status) params.set('status', query.status);
  if (query.sort !== 'newest') params.set('sort', query.sort);
  if (query.page !== 1) params.set('page', String(query.page));
  if (query.perPage !== 25) params.set('per_page', String(query.perPage));
  return params;
}

export const paths = {
  statistics: '/api/admin/statistics',
  users(query: UserQuery) {
    const params = queryParams({ ...query, page: 1, perPage: 25 });
    params.append('page', String(query.page));
    params.append('per_page', String(query.perPage));
    return `/api/admin/users?${params}`;
  },
  user: (id: string) => `/api/admin/users/${encodeURIComponent(id)}`,
  history: (id: string, page: number) =>
    `/api/admin/users/${encodeURIComponent(id)}/history?page=${page}`,
  role: (id: string) => `/api/admin/users/${encodeURIComponent(id)}/role`,
  suspension: (id: string) => `/api/admin/users/${encodeURIComponent(id)}/suspension`,
  revokeVerification: (id: string) =>
    `/api/admin/users/${encodeURIComponent(id)}/revoke-verification`,
  /** A page of the pending applications; the API counts pages from 0. */
  pendingPage: (page: number) => `/api/admin/verification/applications?page=${page - 1}`,
  pendingApplications: '/api/admin/verification/applications?page=0',
  application: (id: string) => `/api/admin/verification/applications/${encodeURIComponent(id)}`,
  approve: (id: string) => `/api/admin/verification/applications/${encodeURIComponent(id)}/approve`,
  reject: (id: string) => `/api/admin/verification/applications/${encodeURIComponent(id)}/reject`,
};

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const two = (n: number) => String(n).padStart(2, '0');

/** "12 Mar 2025", in the Admin's time zone. */
export function formatDay(iso: string): string {
  const date = new Date(iso);
  return `${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

/** "21 Nov" this year, "21 Nov 2027" another year (the list's status column). */
export function formatShortDay(iso: string, now = new Date()): string {
  const date = new Date(iso);
  const day = `${date.getDate()} ${MONTHS[date.getMonth()]}`;
  return date.getFullYear() === now.getFullYear() ? day : `${day} ${date.getFullYear()}`;
}

/** "Sat 21 Nov 2026". */
export function formatLongDay(iso: string): string {
  const date = new Date(iso);
  return `${DAYS[date.getDay()]} ${formatDay(iso)}`;
}

/** "Sat 21 Nov 2026, 10:12". */
export function formatLongDateTime(iso: string): string {
  const date = new Date(iso);
  return `${formatLongDay(iso)}, ${two(date.getHours())}:${two(date.getMinutes())}`;
}

/** "14 Nov 2026 10:12" (the history's dates). */
export function formatDateTime(iso: string): string {
  const date = new Date(iso);
  return `${formatDay(iso)} ${two(date.getHours())}:${two(date.getMinutes())}`;
}

/** "12,486". */
export const formatCount = (n: number) => n.toLocaleString('en-US');

/** The list's status text: "Active", "Suspended until 21 Nov", "Suspended indefinitely". */
export function statusLabel(user: AdminUser): string {
  if (!user.suspension) return 'Active';
  return user.suspension.ends_at
    ? `Suspended until ${formatShortDay(user.suspension.ends_at)}`
    : 'Suspended indefinitely';
}

/** A decider's name; the API writes "(deleted)" itself for a gone account (ADR 0020). */
export const deciderName = (by: Decider) =>
  by.deleted && !by.name.endsWith('(deleted)') ? `${by.name} (deleted)` : by.name;

/** "by Deniz · Moderator · from the moderation queue"; a gone decider reads "(deleted)". */
export function deciderLine(
  by: Decider | null | undefined,
  origin?: Schemas['SuspensionOrigin'] | null,
): string {
  if (!by) return '';
  const parts = [`by ${deciderName(by)}`];
  if (by.role) parts.push(ROLE_LABELS[by.role]);
  if (origin === 'moderation_queue') parts.push('from the moderation queue');
  return parts.join(' · ');
}

/**
 * How many applications are pending (BG-STAFF-01): the server's `total` of every page, or the
 * loaded page while the total is unknown (0 next to rows: the contract placeholder). `more`:
 * there may be more than counted (an unknown total next to a full page).
 */
export function pendingCount(page: Schemas['PendingApplications']): {
  count: number;
  more: boolean;
} {
  const loaded = page.applications.length;
  const total = page.total ?? 0;
  if (total >= loaded && (total > 0 || loaded === 0)) return { count: total, more: false };
  return { count: loaded, more: loaded >= page.page_size };
}

/** A count for a badge: "4", "50+" while more may follow, "99+" above 99. */
export const badgeCount = (count: number, more = false) =>
  more ? `${count}+` : count > 99 ? '99+' : String(count);

/**
 * A user's profile photo (`GET /api/profiles/{username}/photo?v=…`), or `null` without a photo
 * version: none, or the profile is hidden from this staff viewer (BG-STAFF-02, decision 7).
 */
export function photoOf(username: string, version: string | null | undefined): string | null {
  if (!version) return null;
  return `/api/profiles/${encodeURIComponent(username)}/photo?v=${encodeURIComponent(version)}`;
}

/** Two letters for an avatar from a username. */
export const initials = (username: string) => username.slice(0, 2).toUpperCase();

export type Action = 'role' | 'suspend' | 'lift';

const FAILED: Record<Action, string> = {
  role: "The role wasn't changed. Nothing has changed. Try again.",
  suspend: "The suspension wasn't saved. Nothing has changed. Try again.",
  lift: "The suspension wasn't lifted. Nothing has changed. Try again.",
};

/**
 * What a failed staff action says (W-ADMIN-04…06): `409` and `429` in words, a gone account or
 * a lost role plainly, anything else the design's "Nothing has changed. Try again.".
 */
export function actionError(error: unknown, action: Action, username: string): string {
  if (!(error instanceof ApiError)) return FAILED[action];
  switch (error.status) {
    case 409:
      return {
        role: `@${username} is suspended. Lift the suspension before making them staff.`,
        suspend: `@${username} is already suspended. Nothing has changed.`,
        lift: `@${username} is no longer suspended. Nothing has changed.`,
      }[action];
    case 429:
      return error.retryAfterSeconds === undefined
        ? 'Too many changes in the last hour. Try again later.'
        : `Too many changes in the last hour. Try again in ${Math.max(
            1,
            Math.ceil(error.retryAfterSeconds / 60),
          )} min.`;
    case 403:
      return "You can't do this. Reload the page to see what changed.";
    case 404:
      return 'This account no longer exists.';
    case 422:
      return action === 'suspend'
        ? 'Check the reason and the end date, then try again.'
        : action === 'lift'
          ? 'Check the reason, then try again.'
          : FAILED.role;
    default:
      return FAILED[action];
  }
}

/**
 * Whether a failed action means the page is out of date (another staff member acted first, the
 * account is gone, or the caller is no longer an Admin): the page then reads the user again.
 */
export function isStale(error: unknown): boolean {
  return error instanceof ApiError && [403, 404, 409].includes(error.status);
}

/** "a Moderator", "an Admin". */
export const withArticle = (role: UserRole) =>
  `${role === 'admin' ? 'an' : 'a'} ${ROLE_LABELS[role]}`;

/** Today as `YYYY-MM-DD` in the local time zone (a date input's `min`). */
export function localDay(time: number): string {
  const date = new Date(time);
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

/** The longest reason the API takes (the suspend and the lift reason alike). */
export const REASON_MAX = 1000;

export type AccountType = Schemas['AccountType'];

/** The blue tick's account types as the staff pages name them. */
export const ACCOUNT_TYPES: Record<AccountType, { label: string; icon: string }> = {
  film_club: { label: 'Film club', icon: 'groups' },
  independent_cinema: { label: 'Independent cinema', icon: 'theaters' },
  festival: { label: 'Festival', icon: 'festival' },
  critic: { label: 'Critic', icon: 'edit_note' },
};

/** "@mertkaya is now a Moderator. It applies from their next request." */
export const roleChangedText = (username: string, role: UserRole) =>
  `@${username} is now ${withArticle(role)}. It applies from their next request.`;
