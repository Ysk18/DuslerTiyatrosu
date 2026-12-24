import { describe, expect, test } from 'vitest';
import { withNext, loginPath, safeNext } from './next.ts';

describe('safeNext: where to go after logging in', () => {
  test.each([
    ['/rooms', '/rooms'],
    ['/film/12?country=DE', '/film/12?country=DE'],
    ['/u/ada?tab=stats#top', '/u/ada?tab=stats#top'],
    ['/stats', '/stats'],
  ])('a same-site path is kept: %s', (raw, expected) => {
    expect(safeNext(raw)).toBe(expected);
  });

  test.each([
    [null],
    [''],
    ['rooms'],
    ['//evil.example/x'],
    ['/\\evil.example'],
    ['/\\/evil.example'],
    ['https://evil.example/'],
    ['javascript:alert(1)'],
    ['/%0d%0aSet-Cookie:x'.replace('%0d%0a', '\r\n')],
    ['\t/rooms'],
    // Dot segments that normalise to another host's path ("//host").
    ['/..//evil.example'],
    ['/%2e%2e//evil.example'],
    ['/a/..//evil.example/x'],
  ])('anything else goes home: %j', (raw) => {
    expect(safeNext(raw)).toBe('/');
  });

  test.each([['/login'], ['/login?next=/rooms'], ['/register'], ['/verify-email']])(
    'an entry page goes home, so login never loops: %s',
    (raw) => {
      expect(safeNext(raw)).toBe('/');
    },
  );
});

describe('loginPath', () => {
  test('carries the page to come back to', () => {
    expect(loginPath('/rooms?tab=mine')).toBe('/login?next=%2Frooms%3Ftab%3Dmine');
  });

  test('home and unsafe pages need no next', () => {
    expect(loginPath('/')).toBe('/login');
    expect(loginPath('//evil.example')).toBe('/login');
  });
});

test('Create account and Forgot password carry the way back too (WID-005)', () => {
  expect(withNext('/register', '/film/27205')).toBe('/register?next=%2Ffilm%2F27205');
  expect(withNext('/forgot-password', '//evil.example')).toBe('/forgot-password');
  expect(withNext('/register', '/')).toBe('/register');
});
