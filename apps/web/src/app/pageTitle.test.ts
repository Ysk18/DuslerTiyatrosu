import { afterEach, describe, expect, test } from 'vitest';
import { setPageTitle, setRouteTitle, setUnreadCount } from './pageTitle.ts';

// RR-026: the bell's unread count prefixes the page's own title instead of replacing it.
describe('the document title', () => {
  afterEach(() => {
    setUnreadCount(0);
    setRouteTitle(null);
  });

  test('a page names itself; the unread count is a prefix of that name', () => {
    const leave = setPageTitle('Privacy');
    expect(document.title).toBe('Privacy · Solaris');
    setUnreadCount(3);
    expect(document.title).toBe('(3) Privacy · Solaris');
    leave();
    expect(document.title).toBe('(3) Solaris');
  });

  // WID-015: a page that draws a <title> lost its name when the bell set its count.
  test('the count keeps the name of a page that draws its own <title>', () => {
    const drawn = document.createElement('title');
    drawn.textContent = 'Inception · Solaris';
    document.head.prepend(drawn);
    setUnreadCount(2);
    expect(document.title).toBe('(2) Inception · Solaris');
    setUnreadCount(0);
    expect(document.title).toBe('Inception · Solaris');

    drawn.remove();
    setRouteTitle('Rooms');
    expect(document.title).toBe('Rooms · Solaris');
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
