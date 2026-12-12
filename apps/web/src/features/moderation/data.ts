import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';

export type QueueItem = Schemas['QueueItem'];
export type ContentKind = Schemas['ContentKind'];
export type ReportReason = Schemas['ReportReason'];
export type FilterReason = Schemas['Reason'];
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
  queue(kind: ContentKind | '', after: string | null) {
    const query = new URLSearchParams();
    if (kind) query.set('kind', kind);
    if (after) query.set('after', after);
    const text = query.toString();
    return text ? `/api/moderation/queue?${text}` : '/api/moderation/queue';
  },
  item: (id: string) => `/api/moderation/queue/${encodeURIComponent(id)}`,
  decision: (id: string) => `/api/moderation/queue/${encodeURIComponent(id)}/decision`,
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

export const pages = {
  contentHistory: (target: Schemas['ContentRef']) =>
    `/moderation/content/${target.kind}/${encodeURIComponent(target.id)}`,
  userHistory: (user: string) => `/moderation/users/${encodeURIComponent(user)}`,
};

/** What a page shows while it loads. `refused` is `401` or `403`: not signed in as staff. */
export type Load<T> =
  | { kind: 'loading' }
  | { kind: 'ready'; data: T }
  | { kind: 'refused'; signedIn: boolean }
  | { kind: 'missing' }
  | { kind: 'failed'; message: string };

/** The `Load` state for a failed call. */
export function failedLoad(error: unknown): Load<never> {
  if (error instanceof ApiError) {
    if (error.status === 401) return { kind: 'refused', signedIn: false };
    if (error.status === 403) return { kind: 'refused', signedIn: true };
    if (error.status === 404 || error.status === 422) return { kind: 'missing' };
  }
  return { kind: 'failed', message: messageOf(error) };
}

/** Loads `path` and reloads it on request. */
export function useLoad<T>(path: string) {
  const [state, setState] = useState<Load<T>>({ kind: 'loading' });
  const [version, setVersion] = useState(0);
  useEffect(() => {
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ kind: 'ready', data }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setState(failedLoad(error));
      });
    return () => controller.abort();
  }, [path, version]);
  const reload = useCallback(() => {
    setState({ kind: 'loading' });
    setVersion((v) => v + 1);
  }, []);
  return [state, reload] as const;
}

/** The message to show for a failed call: the server's own sentence, or a general one. */
export function messageOf(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.code === 'rate_limited') return 'Too many requests. Try again in a minute.';
    return error.message;
  }
  return 'Something went wrong. Try again.';
}

/** The current time, refreshed every minute, for "2 h ago". */
export function useNow(everyMs = 60_000): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), everyMs);
    return () => clearInterval(timer);
  }, [everyMs]);
  return now;
}

/** Tailwind classes shared by the moderation screens, until the design tokens are generated. */
const button =
  'inline-flex items-center justify-center gap-1 rounded px-3 py-1.5 text-sm disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-rose-400';

export const buttonStyles = {
  primary: `${button} bg-rose-600 font-semibold text-white hover:bg-rose-500`,
  secondary: `${button} border border-neutral-600 hover:bg-neutral-800`,
  danger: `${button} bg-red-700 font-semibold text-white hover:bg-red-600`,
};

export const fieldStyle =
  'w-full rounded border border-neutral-700 bg-neutral-950 px-2 py-1.5 text-neutral-100 focus-visible:outline-2 focus-visible:outline-rose-400';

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
