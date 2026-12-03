import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';
import { user } from '../identity/testing.ts';

export { empty, failure, fakeApi, FakeChannel, json, tokenResponse } from '../identity/testing.ts';

/** Burak, the signed-in Admin of the admin tests. */
export const ADMIN_ID = '0190e6c0-0000-7000-8000-0000000000b0';
export const admin = () =>
  user({ id: ADMIN_ID, username: 'bkoc', email: 'burak.koc@solaris.app', role: 'admin' });

/** A listed user (`AdminUser`); Mert, an active User, unless overridden. */
export function adminUser(overrides: Partial<Schemas['AdminUser']> = {}): Schemas['AdminUser'] {
  return {
    id: '0190e6c0-0000-7000-8000-0000000000c1',
    username: 'mertkaya',
    email: 'mert.kaya@outlook.com',
    role: 'user',
    verified: false,
    registered_at: '2025-06-04T21:17:00Z',
    suspension: null,
    ...overrides,
  };
}

/** One page of the user list with `users`, `total` defaulting to their count. */
export function userPage(
  users: Schemas['AdminUser'][],
  overrides: Partial<Schemas['UserPage']> = {},
): Schemas['UserPage'] {
  return { users, page: 1, per_page: 25, total: users.length, ...overrides };
}

/** Pretends to be a screen: a phone or tablet (coarse pointer), or a window `width` px wide. */
export function screenIs(kind: { touch?: boolean; width?: number }) {
  const width = kind.width ?? 1440;
  vi.stubGlobal('matchMedia', (query: string) => {
    const minWidth = /min-width:\s*(\d+)px/.exec(query);
    const matches = query.includes('pointer: coarse')
      ? Boolean(kind.touch)
      : minWidth
        ? width >= Number(minWidth[1])
        : false;
    return {
      matches,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    };
  });
}
