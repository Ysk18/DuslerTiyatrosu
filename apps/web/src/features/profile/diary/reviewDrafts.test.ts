import { afterEach, describe, expect, test } from 'vitest';
import { markSuspended, signIn, signOutLocally } from '../../../api/session.ts';
import { user } from '../../../test/api.ts';
// The editor keeps the drafts; importing it is what a page load does.
import './ReviewEditor.tsx';

const ADA = user();
const DENIZ = user({ id: '0190e6c0-0000-7000-8000-0000000000d1', username: 'deniz' });
const draftsOf = (owner: string) => [
  `solaris.review-draft.${owner}.entry-1`,
  `solaris.review-draft.${owner}.entry-2`,
];

function writeDrafts(owner: string) {
  for (const key of draftsOf(owner))
    localStorage.setItem(
      key,
      JSON.stringify({ text: 'Half a review', spoiler: false, at: '21:04' }),
    );
  localStorage.setItem('unrelated', 'kept');
}

const stored = (keys: string[]) => keys.filter((key) => localStorage.getItem(key) !== null);

afterEach(() => {
  signOutLocally();
  localStorage.clear();
});

describe('W-DIARY-02 · review drafts on this device (#405)', () => {
  test('logging out forgets every review draft and nothing else', () => {
    signIn('access-1', ADA);
    writeDrafts(ADA.id);

    signOutLocally();

    expect(stored(draftsOf(ADA.id))).toEqual([]);
    expect(localStorage.getItem('unrelated')).toBe('kept');
  });

  test('a suspension forgets them too', () => {
    signIn('access-1', ADA);
    writeDrafts(ADA.id);

    markSuspended();

    expect(stored(draftsOf(ADA.id))).toEqual([]);
  });

  test('a refreshed session of the same account keeps them', () => {
    signIn('access-1', ADA);
    writeDrafts(ADA.id);

    signIn('access-2', ADA);

    expect(stored(draftsOf(ADA.id))).toEqual(draftsOf(ADA.id));
  });

  test("signing in as another account without a logout (a hand-off) forgets the first one's", () => {
    signIn('access-1', ADA);
    writeDrafts(ADA.id);
    writeDrafts(DENIZ.id);

    signIn('access-2', DENIZ);

    expect(stored(draftsOf(ADA.id))).toEqual([]);
    expect(stored(draftsOf(DENIZ.id))).toEqual(draftsOf(DENIZ.id));
    expect(localStorage.getItem('unrelated')).toBe('kept');
  });

  test('after a guest page load (the session ran out while closed) the next account decides', () => {
    writeDrafts(ADA.id);
    signOutLocally();
    expect(stored(draftsOf(ADA.id))).toEqual(draftsOf(ADA.id));

    signIn('access-1', ADA);
    expect(stored(draftsOf(ADA.id))).toEqual(draftsOf(ADA.id));

    signOutLocally();
    writeDrafts(ADA.id);
    signOutLocally();
    signIn('access-2', DENIZ);
    expect(stored(draftsOf(ADA.id))).toEqual([]);
  });

  test('a draft without an owner, from before drafts had one, is forgotten at the next sign-in', () => {
    localStorage.setItem('solaris.review-draft.entry-1', '{"text":"old","spoiler":false}');

    signIn('access-1', ADA);

    expect(localStorage.getItem('solaris.review-draft.entry-1')).toBeNull();
  });
});
