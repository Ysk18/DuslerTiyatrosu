import { vi } from 'vitest';

/** The Google client id of the web tests (`VITE_GOOGLE_CLIENT_ID`). */
export const TEST_GOOGLE_CLIENT_ID = 'test-web.apps.googleusercontent.com';

const GIS_TEXTS: Record<string, string> = {
  signin_with: 'Sign in with Google',
  signup_with: 'Sign up with Google',
  continue_with: 'Continue with Google',
};

/**
 * A fake Google Identity Services (`window.google.accounts.id`) with the client id configured:
 * the button it renders hands `credential` (an ID token) to the page when clicked. Change
 * `credential` to give the next click another token.
 */
export function fakeGoogle(credential = 'google-id-token') {
  let callback: ((response: { credential: string }) => void) | undefined;
  const id = {
    initialize: vi.fn((config: { callback: (response: { credential: string }) => void }) => {
      callback = config.callback;
    }),
    renderButton: vi.fn((parent: HTMLElement, options: { text?: string }) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = GIS_TEXTS[options.text ?? 'signin_with'];
      button.addEventListener('click', () => callback?.({ credential: fake.credential }));
      parent.replaceChildren(button);
    }),
    cancel: vi.fn(),
    disableAutoSelect: vi.fn(),
  };
  const fake = { id, credential };
  vi.stubGlobal('google', { accounts: { id } });
  vi.stubEnv('VITE_GOOGLE_CLIENT_ID', TEST_GOOGLE_CLIENT_ID);
  return fake;
}
