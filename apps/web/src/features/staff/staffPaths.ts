import type { Schemas } from '@solaris/api-types';

/**
 * The addresses of the staff pages. `src/app/paths.ts` has only the two entry points
 * (`paths.admin()`, `paths.moderation()`); the pages inside the areas are the staff area's own.
 */
export const staffPaths = {
  statistics: () => '/admin',
  users: (search = '') => (search ? `/admin/users?${search}` : '/admin/users'),
  user: (id: string) => `/admin/users/${encodeURIComponent(id)}`,
  verification: (id?: string) =>
    id ? `/admin/verification/${encodeURIComponent(id)}` : '/admin/verification',
  queue: () => '/moderation',
  userHistory: (id: string) => `/moderation/users/${encodeURIComponent(id)}`,
  contentHistory: (target: Schemas['ContentRef']) =>
    `/moderation/content/${target.kind}/${encodeURIComponent(target.id)}`,
  words: (list: Schemas['WordList'] = 'tr') =>
    list === 'tr' ? '/moderation/words' : `/moderation/words/${list}`,
  domains: () => '/moderation/domains',
  settings: () => '/moderation/settings',
};
