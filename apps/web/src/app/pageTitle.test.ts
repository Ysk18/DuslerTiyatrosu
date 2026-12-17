import { afterEach, describe, expect, test } from 'vitest';
import { setPageTitle, setUnreadCount } from './pageTitle.ts';

// RR-026: the bell's unread count prefixes the page's own title instead of replacing it.
describe('the document title', () => {
  afterEach(() => setUnreadCount(0));

  test('a page names itself; the unread count is a prefix of that name', () => {
    const leave = setPageTitle('Privacy');
    expect(document.title).toBe('Privacy · Solaris');
    setUnreadCount(3);
    expect(document.title).toBe('(3) Privacy · Solaris');
    leave();
    expect(document.title).toBe('(3) Solaris');
  });

  test('leaving an inner page gives the outer page its title back', () => {
    const outer = setPageTitle('Settings');
    const inner = setPageTitle('Blocked users');
    expect(document.title).toBe('Blocked users · Solaris');
    inner();
    expect(document.title).toBe('Settings · Solaris');
    outer();
    expect(document.title).toBe('Solaris');
  });
});
