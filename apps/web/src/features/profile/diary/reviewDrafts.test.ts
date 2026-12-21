import { afterEach, describe, expect, test } from 'vitest';
import { markSuspended, signIn, signOutLocally } from '../../../api/session.ts';
import { user } from '../../../test/api.ts';
// The editor keeps the drafts; importing it is what a page load does.
import './ReviewEditor.tsx';

const DRAFTS = ['solaris.review-draft.entry-1', 'solaris.review-draft.entry-2'];

function writeDrafts() {
  for (const key of DRAFTS)
    localStorage.setItem(
      key,
      JSON.stringify({ text: 'Half a review', spoiler: false, at: '21:04' }),
    );
  localStorage.setItem('unrelated', 'kept');
}

afterEach(() => {
  signOutLocally();
  localStorage.clear();
});

describe('W-DIARY-02 · review drafts on this device (#405)', () => {
  test('logging out forgets every review draft and nothing else', () => {
    signIn('access-1', user());
    writeDrafts();

    signOutLocally();

    for (const key of DRAFTS) expect(localStorage.getItem(key)).toBeNull();
    expect(localStorage.getItem('unrelated')).toBe('kept');
  });

  test('a suspension forgets them too', () => {
    signIn('access-1', user());
    writeDrafts();

    markSuspended();

    for (const key of DRAFTS) expect(localStorage.getItem(key)).toBeNull();
  });

  test('a guest page load keeps them, for the account that wrote them to come back to', () => {
    writeDrafts();

    signOutLocally();

    for (const key of DRAFTS) expect(localStorage.getItem(key)).not.toBeNull();
  });
});
