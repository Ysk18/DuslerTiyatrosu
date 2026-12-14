import { act, renderHook } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { useGoogleSignIn } from './googleSignIn.ts';
import { fakeApi, user } from './testing.ts';

afterEach(() => signOutLocally());

test('a credential that arrives when the session is already logged in leaves it ready again', async () => {
  // Another tab logged in meanwhile: nothing is sent, and the button is not left busy.
  const server = fakeApi({});
  signIn('access-token', user());
  const { result } = renderHook(() => useGoogleSignIn());

  await act(() => result.current.signIn('google-id-token'));

  expect(result.current.busy).toBe(false);
  expect(server.count('POST /api/auth/google')).toBe(0);
});
