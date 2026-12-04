import type { NavigateFunction } from 'react-router';

/**
 * Goes to `/` before the session ends (log out, log out of all devices, deletion).
 *
 * Order matters: ending the session re-renders at once, and a protected page still on screen
 * would send the user to Log in. The router normally renders a navigation in a transition, so
 * `flushSync` makes `/` the page on screen before the session changes.
 */
export async function leaveForHome(navigate: NavigateFunction, state?: unknown): Promise<void> {
  await navigate('/', { replace: true, flushSync: true, state });
}
