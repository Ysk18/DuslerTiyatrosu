import type { Schemas } from '@solaris/api-types';
import { paths as appPaths } from '../../app/paths.ts';

export type QueueItem = Schemas['QueueItem'];
export type ContentKind = Schemas['ContentKind'];
export type ReportReason = Schemas['ReportReason'];
export type FilterReason = Schemas['Reason'];
export type QueueSource = Schemas['QueueSource'];
export type Decision = Schemas['Decision'];
export type WordList = Schemas['WordList'];
export type WordAction = Schemas['WordAction'];
export type WordEntry = Schemas['WordEntry'];
export type BlockedDomain = Schemas['BlockedDomain'];

/** The word lists in the order of the tabs (W-MOD-06). */
export const WORD_LISTS: [WordList, string][] = [
  ['tr', 'Turkish'],
  ['en', 'English'],
];

export const listName = (list: WordList) => (list === 'tr' ? 'Turkish' : 'English');

export const actionLabel = (action: WordAction) => (action === 'block' ? 'Block' : 'Flag');

/**
 * The lower-case forms of a word as the server compares them (`lower_case_forms` in
 * crates/moderation): the Turkish one (I → ı, İ → i) and the default one. A lower-case ı and i
 * stay different.
 */
export function lowerForms(word: string): string[] {
  const text = word.trim();
  const usual = text.toLowerCase().replace(/\u0307/g, '');
  return [...new Set([usual, text.toLocaleLowerCase('tr')])];
}

/** Names of the content kinds as the queue shows them (W-MOD-01). */
export const KIND_LABELS: Record<ContentKind, string> = {
  message: 'Message',
  review: 'Review',
  user: 'User profile',
  list: 'List',
  room: 'Room',
  movie_night: 'Movie Night',
  film_event: 'Film Event',
};

/** The kind inside a sentence: "Remove this message?". */
export const KIND_NOUNS: Record<ContentKind, string> = {
  message: 'message',
  review: 'review',
  user: 'profile',
  list: 'list',
  room: 'room',
  movie_night: 'Movie Night',
  film_event: 'Film Event',
};

export const KINDS = Object.keys(KIND_LABELS) as ContentKind[];

export const REPORT_REASONS: [ReportReason, string][] = [
  ['spam', 'Spam'],
  ['harassment', 'Harassment'],
  ['hate_speech', 'Hate speech'],
  ['sexual_content', 'Sexual content'],
  ['spoiler', 'Spoiler'],
  ['other', 'Other'],
];

const REPORT_LABELS = Object.fromEntries(REPORT_REASONS) as Record<ReportReason, string>;

export const reportLabel = (reason: ReportReason) => REPORT_LABELS[reason];

const FILTER_LABELS: Record<FilterReason, string> = {
  blocked_word: 'Blocked word',
  flagged_word: 'Flagged word',
  insecure_link: 'Insecure link',
  blocked_domain: 'Blocked domain',
};

export const filterLabel = (reason: FilterReason) => FILTER_LABELS[reason];

export const FILTER_REASONS = Object.keys(FILTER_LABELS) as FilterReason[];

const isReportReason = (reason: string): reason is ReportReason => reason in REPORT_LABELS;
const isFilterReason = (reason: string): reason is FilterReason => reason in FILTER_LABELS;

/** The Source menu (W-MOD-01). */
export const SOURCES: [QueueSource, string][] = [
  ['reports', 'Reports'],
  ['filter', 'Content filter'],
  ['spoiler_marks', 'Spoiler marks'],
];

/** The queue's filters as the address holds them (`?kind=…&source=…&reason=…`). */
export interface QueueFilters {
  kind: ContentKind | null;
  source: QueueSource | null;
  /** A report reason or a filter reason (the two sets share no name). */
  reason: ReportReason | FilterReason | null;
}

export const NO_FILTERS: QueueFilters = { kind: null, source: null, reason: null };

/** Reads the filters from the address, dropping values the API would refuse (`422`). */
export function readFilters(params: URLSearchParams): QueueFilters {
  const kind = params.get('kind') ?? '';
  const source = params.get('source') ?? '';
  const reason = params.get('reason') ?? '';
  return {
    kind: kind in KIND_LABELS ? (kind as ContentKind) : null,
    source: SOURCES.some(([s]) => s === source) ? (source as QueueSource) : null,
    reason: isReportReason(reason) || isFilterReason(reason) ? reason : null,
  };
}

/** The address of the filters: only those set. */
export function filterParams(filters: QueueFilters): Record<string, string> {
  const params: Record<string, string> = {};
  if (filters.kind) params.kind = filters.kind;
  if (filters.source) params.source = filters.source;
  if (filters.reason) params.reason = filters.reason;
  return params;
}

/**
 * Whether `item` matches the filters. The server filters (BG-STAFF-03); the page checks again,
 * so a server that ignores a filter (the contract placeholder) still shows the right items.
 */
export function matches(item: QueueItem, filters: QueueFilters): boolean {
  const { source, reason } = filters;
  if (source === 'reports' && item.report_count === 0) return false;
  if (source === 'filter' && item.filter_reasons.length === 0 && item.flag_count === 0) {
    return false;
  }
  if (source === 'spoiler_marks' && item.spoiler_mark_count === 0) return false;
  if (reason === null) return true;
  return isReportReason(reason)
    ? item.report_reasons.includes(reason)
    : item.filter_reasons.includes(reason);
}

/**
 * The open-item count of a queue page (BG-STAFF-03), or `null` while the server's total is
 * unknown (0 next to items: the contract placeholder).
 */
export function knownTotal(page: Schemas['QueuePage']): number | null {
  const total = page.total ?? 0;
  return total >= page.items.length && (total > 0 || page.items.length === 0) ? total : null;
}

/** The open items of an unfiltered queue page; `more` while the server's total is unknown. */
export function openItems(page: Schemas['QueuePage']): { count: number; more: boolean } {
  const total = knownTotal(page);
  return total === null
    ? { count: page.items.length, more: page.next != null }
    : { count: total, more: false };
}

/** Reasons whose text is hard to read all day or spoils a film: veiled until revealed. */
const SENSITIVE_REPORTS: ReportReason[] = [
  'harassment',
  'hate_speech',
  'sexual_content',
  'spoiler',
];
const SENSITIVE_FILTER: FilterReason[] = ['blocked_word', 'flagged_word'];

/** Why `item`'s text is veiled ("harassment"), or `null` when it is shown as it is. */
export function veilReason(item: Pick<QueueItem, 'report_reasons' | 'filter_reasons'>) {
  const report = item.report_reasons.find((reason) => SENSITIVE_REPORTS.includes(reason));
  if (report) return reportLabel(report).toLowerCase();
  const filter = item.filter_reasons.find((reason) => SENSITIVE_FILTER.includes(reason));
  return filter ? filterLabel(filter).toLowerCase() : null;
}

const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? '' : 's'}`;

/** "2 reports · 1 flag · 3 spoiler marks". */
export function counts(
  item: Pick<QueueItem, 'report_count' | 'flag_count' | 'spoiler_mark_count'>,
): string {
  const parts = [];
  if (item.report_count > 0) parts.push(plural(item.report_count, 'report'));
  if (item.flag_count > 0) parts.push(plural(item.flag_count, 'flag'));
  if (item.spoiler_mark_count > 0) parts.push(plural(item.spoiler_mark_count, 'spoiler mark'));
  return parts.join(' · ');
}

/** How long ago `iso` was: "40 min ago", "3 h ago", "2 d ago". */
export function age(iso: string, now: number): string {
  const minutes = Math.floor((now - new Date(iso).getTime()) / 60_000);
  if (minutes < 1) return 'just now';
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} h ago`;
  return `${Math.floor(hours / 24)} d ago`;
}

/** A date and time in the viewer's time zone: "1 Dec 2026, 14:00". */
export function when(iso: string): string {
  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  }).format(new Date(iso));
}

/** Who decided; a deleted staff account keeps its name (ADR 0020). */
export const decidedBy = (decision: Decision) =>
  decision.decided_by === null ? `${decision.decided_by_name} (deleted)` : decision.decided_by_name;

/** "Spam · Ticket spam." for a decision with a reason. */
export function decisionReason(decision: Decision): string | null {
  if (!decision.reason) return null;
  return [reportLabel(decision.reason), decision.details].filter(Boolean).join(' · ');
}

export const paths = {
  queue(filters: QueueFilters, after: string | null) {
    const query = new URLSearchParams();
    if (filters.kind) query.set('kind', filters.kind);
    if (filters.source) query.set('source', filters.source);
    if (filters.reason) {
      query.set(isReportReason(filters.reason) ? 'report_reason' : 'filter_reason', filters.reason);
    }
    if (after) query.set('after', after);
    const text = query.toString();
    return text ? `/api/moderation/queue?${text}` : '/api/moderation/queue';
  },
  item: (id: string) => `/api/moderation/queue/${encodeURIComponent(id)}`,
  decision: (id: string) => `/api/moderation/queue/${encodeURIComponent(id)}/decision`,
  restore: (decisionId: string) =>
    `/api/moderation/decisions/${encodeURIComponent(decisionId)}/restore`,
  contentHistory: (kind: string, id: string) =>
    `/api/moderation/content/${encodeURIComponent(kind)}/${encodeURIComponent(id)}/history`,
  words: (list: WordList) => `/api/moderation/words?list=${list}`,
  wordsBase: '/api/moderation/words',
  word: (id: string) => `/api/moderation/words/${encodeURIComponent(id)}`,
  domains: '/api/moderation/domains',
  domain: (domain: string) => `/api/moderation/domains/${encodeURIComponent(domain)}`,
  settings: '/api/moderation/settings',
  userHistory(user: string, before: string | null) {
    const base = `/api/moderation/users/${encodeURIComponent(user)}/decisions`;
    return before ? `${base}?before=${encodeURIComponent(before)}` : base;
  },
};

/** A date in the viewer's time zone: "14 Nov 2026". */
export function day(iso: string): string {
  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }).format(new Date(iso));
}

/** Who added a list entry; a deleted staff account keeps its name (ADR 0020). */
export const addedBy = (entry: { added_by?: string | null; added_by_name: string }) =>
  entry.added_by == null ? `${entry.added_by_name} (deleted)` : entry.added_by_name;

export const KIND_ICONS: Record<ContentKind, string> = {
  message: 'chat',
  review: 'rate_review',
  user: 'person',
  list: 'list',
  room: 'forum',
  movie_night: 'live_tv',
  film_event: 'confirmation_number',
};

/** The author's current username for links; the kept name after the account was deleted. */
export const authorUsername = (item: Pick<QueueItem, 'author_name' | 'author_username'>) =>
  item.author_username ?? item.author_name;

/**
 * Where a queue item's content lives in Solaris, or `null` when staff cannot open it there
 * (BG-STAFF-06): a message opens its room when the room is public; private rooms and
 * conversations open only in the panel (staff cannot browse them), and a message without its
 * room (the contract placeholder) has no link. A Movie Night or Film Event opens only for members
 * of its room, and the item does not say which room, so it has no link. A review opens its diary entry, or the author's
 * diary while the entry is unknown.
 */
export function targetPath(
  item: Pick<QueueItem, 'target' | 'author_name' | 'author_username' | 'room' | 'diary_entry_id'>,
): string | null {
  const { kind, id } = item.target;
  const username = authorUsername(item);
  switch (kind) {
    case 'user':
      return appPaths.cinema(username);
    case 'review':
      return item.diary_entry_id
        ? appPaths.diaryEntry(username, item.diary_entry_id)
        : appPaths.diary(username);
    case 'list':
      return appPaths.list(id);
    case 'room':
      return item.room && item.room.kind !== 'public' ? null : appPaths.room(id);
    case 'movie_night':
    case 'film_event':
      return null;
    case 'message':
      return item.room?.kind === 'public' ? appPaths.room(item.room.id) : null;
  }
}

/** Where the content is, as far as the row knows it: "Horror Thursdays · room" (W-MOD-01). */
export function placeOf(item: Pick<QueueItem, 'target' | 'room'>): string | null {
  switch (item.target.kind) {
    case 'message':
      if (!item.room) return null;
      return item.room.name ? `${item.room.name} · room` : 'Private conversation';
    case 'room':
      return item.room?.name ?? null;
    case 'user':
      return 'Bio and links';
    default:
      return null;
  }
}

const NONE = '(none)';

/**
 * The parts of a reported profile. The server stores it as one text
 * ("Display name: …\nBio: …\nPhoto: …", `ProfileText` in crates/profile); `null` for another text.
 */
export function profileParts(
  item: Pick<QueueItem, 'target' | 'text'>,
): { name: string | null; bio: string | null; photo: boolean } | null {
  if (item.target.kind !== 'user') return null;
  const parts = /^Display name: (.*)\nBio: ([\s\S]*)\nPhoto: (.*)$/.exec(item.text);
  if (!parts) return null;
  const [, name, bio, photo] = parts;
  return {
    name: name === NONE ? null : name,
    bio: bio === NONE ? null : bio,
    photo: photo !== NONE,
  };
}

/** One line for the list: a profile's bio (or its name), any other content's own text. */
export function listText(item: Pick<QueueItem, 'target' | 'text'>): string {
  const profile = profileParts(item);
  if (!profile) return item.text;
  return profile.bio ?? profile.name ?? (profile.photo ? 'Profile photo' : 'Empty profile');
}

const monthYear = new Intl.DateTimeFormat('en-GB', { month: 'short', year: 'numeric' });

/**
 * "Member since Jun 2025 · 1 earlier removal · 1 earlier suspension" (W-MOD-01, `earlier`: the
 * item itself is not counted) or "Member since Jun 2025 · 2 removals · suspended now" (W-MOD-04).
 */
export function userFacts(user: Schemas['ModeratedUser'], earlier: boolean): string {
  const parts = [`Member since ${monthYear.format(new Date(user.joined_at))}`];
  const word = earlier ? 'earlier ' : '';
  if (user.removals > 0) parts.push(plural(user.removals, `${word}removal`));
  if (user.suspensions > 0) parts.push(plural(user.suspensions, `${word}suspension`));
  if (earlier && user.removals === 0 && user.suspensions === 0) {
    parts.push('no earlier decisions');
  }
  if (user.suspended_now) parts.push('suspended now');
  return parts.join(' · ');
}

/** The panel's heading with the context: "Message in Horror Thursdays", "Review of Past Lives". */
export function contextTitle(
  item: QueueItem,
  context: Schemas['ItemContext'] | null,
): string | null {
  if (item.target.kind === 'message' && context?.room?.name) {
    return `Message in ${context.room.name}`;
  }
  if (item.target.kind === 'review' && context?.review)
    return `Review of ${context.review.film_title}`;
  if ((item.target.kind === 'movie_night' || item.target.kind === 'film_event') && context?.room) {
    return `${KIND_LABELS[item.target.kind]} in ${context.room.name ?? 'a private conversation'}`;
  }
  return null;
}
