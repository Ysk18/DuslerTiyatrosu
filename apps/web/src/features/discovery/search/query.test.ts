import { afterEach, describe, expect, test } from 'vitest';
import { markSuspended, signIn, signOutLocally } from '../../../api/session.ts';
import { recentSearches, rememberSearch } from './query.ts';

afterEach(() => {
  signOutLocally();
  localStorage.clear();
});

describe('recent searches belong to whoever made them', () => {
  test('logging out forgets them, so the next user of the browser does not see them', () => {
    signIn('token');
    rememberSearch('incep');
    expect(recentSearches()).toEqual(['incep']);

    signOutLocally();
    expect(recentSearches()).toEqual([]);
  });

  test('a suspended account forgets them too', () => {
    signIn('token');
    rememberSearch('incep');

    markSuspended();
    expect(recentSearches()).toEqual([]);
  });

  test('a refreshed session keeps them', () => {
    signIn('token');
    rememberSearch('incep');

    signIn('newer token');
    expect(recentSearches()).toEqual(['incep']);
  });

  test('a guest keeps them while no one signs in or out', () => {
    signOutLocally();
    rememberSearch('incep');

    signOutLocally();
    expect(recentSearches()).toEqual(['incep']);
  });
});
